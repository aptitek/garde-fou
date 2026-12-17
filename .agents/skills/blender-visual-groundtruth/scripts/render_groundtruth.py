#!/usr/bin/env python3
"""
Deterministic Blender Ground-Truth Renderer, Validator & Unity FBX Exporter.

Usage (CLI):
  blender -b asset.blend -P render_groundtruth.py -- --out-dir ./Build/GroundTruth --export-fbx --asset-name MyAsset

Can also be imported or executed directly inside blender-mcp via execute_blender_code.
"""

import argparse
import json
import math
import os
import sys
from pathlib import Path

import bpy
from mathutils import Vector


def compute_scene_bounds(mesh_objects):
    min_v = Vector((float("inf"), float("inf"), float("inf")))
    max_v = Vector((float("-inf"), float("-inf"), float("-inf")))

    for obj in mesh_objects:
        for corner in obj.bound_box:
            world_corner = obj.matrix_world @ Vector(corner)
            min_v.x = min(min_v.x, world_corner.x)
            min_v.y = min(min_v.y, world_corner.y)
            min_v.z = min(min_v.z, world_corner.z)
            max_v.x = max(max_v.x, world_corner.x)
            max_v.y = max(max_v.y, world_corner.y)
            max_v.z = max(max_v.z, world_corner.z)

    if min_v.x == float("inf"):
        min_v = Vector((-0.5, -0.5, 0.0))
        max_v = Vector((0.5, 0.5, 1.5))

    size = max_v - min_v
    center = (min_v + max_v) * 0.5
    return min_v, max_v, center, size


def audit_objects(mesh_objects, armatures):
    warnings = []
    for obj in list(mesh_objects) + list(armatures):
        sx, sy, sz = obj.scale
        if any(s < 0 for s in (sx, sy, sz)):
            warnings.append(f"NEGATIVE_SCALE on '{obj.name}': ({sx:.4f}, {sy:.4f}, {sz:.4f}) -> causes inverted normals in Unity.")
        elif any(abs(s - 1.0) > 1e-4 for s in (sx, sy, sz)):
            warnings.append(f"UNAPPLIED_SCALE on '{obj.name}': ({sx:.4f}, {sy:.4f}, {sz:.4f}) -> apply scale before Unity export.")
        rx, ry, rz = obj.rotation_euler
        if any(abs(r) > 1e-4 for r in (rx, ry, rz)):
            warnings.append(f"UNAPPLIED_ROTATION on '{obj.name}': ({rx:.4f}, {ry:.4f}, {rz:.4f}).")

    for obj in mesh_objects:
        if not obj.data.uv_layers:
            warnings.append(f"MISSING_UV_MAP on mesh '{obj.name}'.")
        for mod in obj.modifiers:
            if mod.type in {"MIRROR", "SUBSURF", "SOLIDIFY", "BOOLEAN"} and obj.data.shape_keys:
                warnings.append(
                    f"UNAPPLIED_MODIFIER_WITH_SHAPEKEYS on '{obj.name}' ({mod.type}): "
                    "FBX export with active modifiers and shape keys can fail or drop blendshapes."
                )
    return warnings


def look_at(cam_obj, target):
    direction = target - cam_obj.location
    rot_quat = direction.to_track_quat("-Z", "Y")
    cam_obj.rotation_euler = rot_quat.to_euler()


def setup_temp_studio(center, size, focal_mm=50.0, sensor_width_mm=36.0):
    temp_collection = bpy.data.collections.new("__AgentGroundTruthTemp__")
    bpy.context.scene.collection.children.link(temp_collection)

    radius = max(size.x, size.y, size.z, 0.25)
    fov_rad = 2.0 * math.atan((sensor_width_mm * 0.5) / focal_mm)
    dist = (radius * 0.65) / math.tan(fov_rad * 0.5) * 1.35

    # Neutral 3-point lighting (deterministic intensities)
    lights_spec = [
        ("GT_KeyLight", (center.x - dist * 0.8, center.y - dist * 1.0, center.z + radius * 0.9), 3.0),
        ("GT_FillLight", (center.x + dist * 1.0, center.y - dist * 0.7, center.z + radius * 0.3), 1.4),
        ("GT_RimLight", (center.x, center.y + dist * 1.1, center.z + radius * 0.8), 2.0),
    ]
    created_objects = []
    for name, loc, energy in lights_spec:
        light_data = bpy.data.lights.new(name=name, type="SUN")
        light_data.energy = energy
        light_obj = bpy.data.objects.new(name=name, object_data=light_data)
        temp_collection.objects.link(light_obj)
        light_obj.location = Vector(loc)
        look_at(light_obj, center)
        created_objects.append(light_obj)

    # Top detail target (head / upper quarter for avatars, center-top for props)
    head_target = Vector((center.x, center.y, min(center.z + size.z * 0.32, center.z + size.z * 0.45)))

    # Blender standard character orientation assumes character faces -Y, Z is Up
    cam_specs = {
        "front": {
            "location": Vector((center.x, center.y - dist, center.z)),
            "target": center,
        },
        "three_quarter": {
            "location": Vector((center.x + dist * 0.7071, center.y - dist * 0.7071, center.z + radius * 0.15)),
            "target": center,
        },
        "side": {
            "location": Vector((center.x + dist, center.y, center.z)),
            "target": center,
        },
        "detail": {
            "location": Vector((head_target.x + dist * 0.18, head_target.y - dist * 0.48, head_target.z + radius * 0.05)),
            "target": head_target,
        },
    }

    cameras = {}
    for view_name, spec in cam_specs.items():
        cam_data = bpy.data.cameras.new(name=f"GT_Cam_{view_name}")
        cam_data.lens = focal_mm
        cam_data.sensor_width = sensor_width_mm
        cam_data.sensor_fit = "HORIZONTAL"
        cam_data.clip_start = 0.01
        cam_data.clip_end = max(500.0, dist * 20.0)

        cam_obj = bpy.data.objects.new(name=f"GT_Cam_{view_name}", object_data=cam_data)
        temp_collection.objects.link(cam_obj)
        cam_obj.location = spec["location"]
        look_at(cam_obj, spec["target"])
        cameras[view_name] = (cam_obj, spec["target"])
        created_objects.append(cam_obj)

    return temp_collection, created_objects, cameras


def stitch_2x2_sheet(image_paths, output_path, tile_res):
    """Stitches 4 PNGs (front, three_quarter, side, detail) into a 2x2 contact sheet using bpy.data.images."""
    sheet_name = "__GT_ContactSheet__"
    if sheet_name in bpy.data.images:
        bpy.data.images.remove(bpy.data.images[sheet_name])

    sheet = bpy.data.images.new(sheet_name, width=tile_res * 2, height=tile_res * 2, alpha=True)
    sheet_pixels = [0.08, 0.09, 0.11, 1.0] * (tile_res * 2 * tile_res * 2)

    # Blender image pixels start bottom-left:
    # Top-left: front (0, tile_res), Top-right: three_quarter (tile_res, tile_res)
    # Bottom-left: side (0, 0), Bottom-right: detail (tile_res, 0)
    offsets = [
        ("front", 0, tile_res),
        ("three_quarter", tile_res, tile_res),
        ("side", 0, 0),
        ("detail", tile_res, 0),
    ]

    stride_sheet = tile_res * 2 * 4
    stride_tile = tile_res * 4

    for key, ox, oy in offsets:
        img_path = image_paths.get(key)
        if not img_path or not os.path.exists(img_path):
            continue
        tile_img = bpy.data.images.load(str(img_path), check_existing=False)
        tile_px = list(tile_img.pixels)
        for row in range(tile_res):
            src_start = row * stride_tile
            dst_start = ((oy + row) * (tile_res * 2) + ox) * 4
            sheet_pixels[dst_start : dst_start + stride_tile] = tile_px[src_start : src_start + stride_tile]
        bpy.data.images.remove(tile_img)

    sheet.pixels = sheet_pixels
    sheet.filepath_raw = str(output_path)
    sheet.file_format = "PNG"
    sheet.save()
    bpy.data.images.remove(sheet)


def blender_to_unity_pos(v):
    """Converts Blender (-Y forward, +X right, +Z up) to Unity (+Z forward, -X/+X handedness aligned for FBX -Z forward Y up)."""
    # When exporting FBX with -Z Forward, Y Up from a -Y facing Blender character:
    # Blender (x, y, z) maps in world visuals to Unity (-x, z, -y)
    return [-round(v.x, 6), round(v.z, 6), -round(v.y, 6)]


def run_groundtruth(out_dir, asset_name="Asset", resolution=1024, focal_mm=50.0, export_fbx=True):
    out_path = Path(out_dir).resolve()
    out_path.mkdir(parents=True, exist_ok=True)

    scene = bpy.context.scene
    mesh_objects = [o for o in scene.objects if o.type == "MESH" and o.visible_get()]
    armatures = [o for o in scene.objects if o.type == "ARMATURE" and o.visible_get()]

    min_v, max_v, center, size = compute_scene_bounds(mesh_objects)
    warnings = audit_objects(mesh_objects, armatures)

    # Save previous render settings
    prev_engine = scene.render.engine
    prev_res_x = scene.render.resolution_x
    prev_res_y = scene.render.resolution_y
    prev_film_transparent = scene.render.film_transparent
    prev_cam = scene.camera
    prev_view_transform = scene.view_settings.view_transform

    # Prefer EEVEE for fast deterministic toon/PBR parity renders in headless/live mode
    available_engines = {e.identifier for e in bpy.types.RenderSettings.bl_rna.properties["engine"].enum_items}
    if "BLENDER_EEVEE_NEXT" in available_engines:
        scene.render.engine = "BLENDER_EEVEE_NEXT"
    elif "BLENDER_EEVEE" in available_engines:
        scene.render.engine = "BLENDER_EEVEE"

    scene.render.resolution_x = resolution
    scene.render.resolution_y = resolution
    scene.render.resolution_percentage = 100
    scene.render.film_transparent = True
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.view_settings.view_transform = "Standard"

    temp_col, created_objs, cameras = setup_temp_studio(center, size, focal_mm=focal_mm)

    rendered_views = {}
    camera_manifest = {}

    try:
        for view_name, (cam_obj, target_v) in cameras.items():
            scene.camera = cam_obj
            view_file = out_path / f"{view_name}.png"
            scene.render.filepath = str(view_file)
            bpy.ops.render.render(write_still=True)
            rendered_views[view_name] = str(view_file)

            camera_manifest[view_name] = {
                "blenderPosition": [round(cam_obj.location.x, 6), round(cam_obj.location.y, 6), round(cam_obj.location.z, 6)],
                "blenderTarget": [round(target_v.x, 6), round(target_v.y, 6), round(target_v.z, 6)],
                "unityPosition": blender_to_unity_pos(cam_obj.location),
                "unityTarget": blender_to_unity_pos(target_v),
                "focalLengthMm": focal_mm,
                "sensorWidthMm": 36.0,
                "sensorHeightMm": 36.0,
                "resolution": resolution,
                "imageFile": f"{view_name}.png",
            }

        sheet_path = out_path / "reference_sheet.png"
        stitch_2x2_sheet(rendered_views, sheet_path, resolution)
    finally:
        # Clean up temporary studio lights & cameras before FBX export
        scene.camera = prev_cam
        scene.render.engine = prev_engine
        scene.render.resolution_x = prev_res_x
        scene.render.resolution_y = prev_res_y
        scene.render.film_transparent = prev_film_transparent
        scene.view_settings.view_transform = prev_view_transform

        for obj in created_objs:
            data = obj.data
            bpy.data.objects.remove(obj, do_unlink=True)
            if data:
                if isinstance(data, bpy.types.Camera):
                    bpy.data.cameras.remove(data)
                elif isinstance(data, bpy.types.Light):
                    bpy.data.lights.remove(data)
        bpy.data.collections.remove(temp_col)

    fbx_filename = None
    if export_fbx:
        fbx_filename = f"{asset_name}.fbx"
        fbx_path = out_path / fbx_filename
        bpy.ops.object.select_all(action="DESELECT")
        for obj in mesh_objects + armatures:
            obj.select_set(True)

        bpy.ops.export_scene.fbx(
            filepath=str(fbx_path),
            use_selection=True,
            global_scale=1.0,
            apply_unit_scale=True,
            apply_scale_options="FBX_SCALE_ALL",
            axis_forward="-Z",
            axis_up="Y",
            object_types={"ARMATURE", "MESH"},
            use_mesh_modifiers=True,
            mesh_smooth_type="FACE",
            add_leaf_bones=False,
            bake_anim=False,
            path_mode="COPY",
            embed_textures=False,
        )

    # Collect mesh, shape key, bone, and material metadata for Unity parity probe
    meshes_meta = []
    total_tris = 0
    materials_set = set()
    for obj in mesh_objects:
        eval_mesh = obj.data
        tri_count = sum(max(0, len(p.vertices) - 2) for p in eval_mesh.polygons)
        total_tris += tri_count
        shape_keys = []
        if eval_mesh.shape_keys and eval_mesh.shape_keys.key_blocks:
            shape_keys = [kb.name for kb in eval_mesh.shape_keys.key_blocks if kb.name != "Basis"]
        mat_slots = [slot.material.name for slot in obj.material_slots if slot.material]
        materials_set.update(mat_slots)
        meshes_meta.append(
            {
                "name": obj.name,
                "vertexCount": len(eval_mesh.vertices),
                "triangleCount": tri_count,
                "shapeKeys": shape_keys,
                "materials": mat_slots,
                "uvMaps": [uv.name for uv in eval_mesh.uv_layers],
            }
        )

    bones_meta = []
    for arm in armatures:
        for bone in arm.data.bones:
            bones_meta.append(
                {
                    "armature": arm.name,
                    "name": bone.name,
                    "parent": bone.parent.name if bone.parent else "",
                }
            )

    manifest = {
        "schemaVersion": "1.0",
        "assetName": asset_name,
        "fbxFile": fbx_filename or "",
        "referenceSheet": "reference_sheet.png",
        "bounds": {
            "blenderMin": [round(min_v.x, 6), round(min_v.y, 6), round(min_v.z, 6)],
            "blenderMax": [round(max_v.x, 6), round(max_v.y, 6), round(max_v.z, 6)],
            "unitySizeMeters": [round(size.x, 6), round(size.z, 6), round(size.y, 6)],
            "unityCenter": blender_to_unity_pos(center),
        },
        "totals": {
            "meshCount": len(mesh_objects),
            "triangleCount": total_tris,
            "boneCount": len(bones_meta),
            "materialCount": len(materials_set),
        },
        "meshes": meshes_meta,
        "bones": bones_meta,
        "materials": sorted(materials_set),
        "cameras": camera_manifest,
        "warnings": warnings,
    }

    manifest_path = out_path / "visual_manifest.json"
    manifest_path.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    print(f"[GroundTruth] Wrote manifest to {manifest_path}")
    if warnings:
        print(f"[GroundTruth] WARNINGS ({len(warnings)}):")
        for w in warnings:
            print(f"  - {w}")
    return manifest


def parse_cli_args():
    argv = sys.argv
    if "--" in argv:
        argv = argv[argv.index("--") + 1 :]
    else:
        argv = []
    parser = argparse.ArgumentParser(description="Render Blender ground truth & export Unity FBX + manifest.")
    parser.add_argument("--out-dir", default="./Build/GroundTruth", help="Output directory for renders, FBX & manifest")
    parser.add_argument("--asset-name", default="", help="Exported asset base name (defaults to .blend filename)")
    parser.add_argument("--resolution", type=int, default=1024, help="Per-view square resolution in pixels")
    parser.add_argument("--focal-mm", type=float, default=50.0, help="Camera focal length in mm")
    parser.add_argument("--export-fbx", action="store_true", help="Export Unity-ready FBX next to manifest")
    return parser.parse_args(argv)


if __name__ == "__main__":
    args = parse_cli_args()
    blend_stem = Path(bpy.data.filepath).stem if bpy.data.filepath else "UntitleAsset"
    name = args.asset_name or blend_stem
    run_groundtruth(
        out_dir=args.out_dir,
        asset_name=name,
        resolution=args.resolution,
        focal_mm=args.focal_mm,
        export_fbx=args.export_fbx,
    )

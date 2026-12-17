# Blender 3D Ground Truth & FBX Pipeline (`blender`, `GF064`/`GF080`)

## Non-Destructive Topology, Color Spaces & Visual Manifest

- Lock visual quality in Blender first with calibrated multi-angle renders (`reference_sheet.png`) and a machine-readable `visual_manifest.json` (`PARITY-INVALID-VISUAL-MANIFEST`).
- Preserve base body topology and visemes (`vrc.v_*`) when fitting outfits or accessories; drive `Shrink_*` / `Fit_*` shape keys non-destructively instead of shrinking `Basis`.
- Keep all Armatures and Meshes at `(0, 0, 0)` location, `(0, 0, 0)` rotation, `(1, 1, 1)` scale, with `Add Leaf Bones: False` and OpenGL `+Y` normal maps (`Non-Color`).

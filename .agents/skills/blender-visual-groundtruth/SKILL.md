---
name: blender-visual-groundtruth
description: Establishes visual ground truth in Blender from reference images, existing furry avatars, props, or VRChat worlds before Unity import. Drives Blender via MCP (blender-mcp) or headless bpy scripts to model, texture, bake, render calibrated multi-angle reference sheets, export clean Unity-ready FBX files, and emit visual_manifest.json contracts. Do NOT use for VPM/ALCOM package.json management, Unity C# Editor scripting, VRCFury component wiring, or EasyQuestSwitch setup.
---

# Blender Visual Ground Truth Skill

## Core Philosophy

Visual quality is locked in **Blender first** against explicit references (concept art, existing avatar bases, or world screenshots) before moving to Unity. Never export an unverified mesh blindly: every iteration must be rendered, visually inspected, and exported alongside a machine-readable `visual_manifest.json` so Unity can reproduce the exact same camera framing and verify geometric/material parity.

## Tooling & Execution Priority

1. **Live MCP Session (`blender-mcp`)**: Prefer MCP tools (`get_scene_info`, `get_object_info`, `execute_blender_code`, `get_viewport_screenshot`) when an interactive Blender session is connected.
2. **Headless CLI Fallback**: Run deterministic `bpy` batch scripts when no live MCP server is attached or when generating clean reproducible exports:
   ```bash
   blender -b <file.blend> -P .agents/skills/blender-visual-groundtruth/scripts/render_groundtruth.py -- --out-dir ./Build/GroundTruth --export-fbx
   ```

## Deterministic Iterative Loop

### Step 1: Inspect Reference & Baseline Scene
- Gather all reference images, existing `.blend`/`.fbx` bases, or target world assets.
- Query existing armature bones, shape keys (`Key.key_blocks`), UV layers, materials, and world-space bounding boxes via MCP or `bpy` before altering geometry.
- Never guess bone names or blendshape names on furry bases—dump them programmatically first.

### Step 2: Model, Texture & Iterate Visually
- **Non-Destructive Furry Base Adaptation**:
  - When fitting outfits, harnesses, or accessories onto an existing furry base, **never delete base body faces prematurely** and **never shrink the base body mesh permanently** to hide clipping.
  - Create or reuse dedicated `Shrink_*` / `Fit_*` Shape Keys on the base or fit the garment tightly over the base with clean weight transfer (`Data Transfer` modifier from body to garment) so VRCFury `BlendshapeLink` / `ArmatureLink` can toggle them non-destructively in Unity.
- **Furry Anatomy & Rigging Standards**:
  - Preserve symmetrical bone naming (`.L` / `.R`) for ears, cheek fluff, whiskers, digitigrade legs, wings, and tail chains (`Tail.001`, `Tail.002`, ...).
  - Keep standard VRChat visemes (`vrc.v_aa`, `vrc.v_ch`, `vrc.v_dd`, `vrc.v_e`, `vrc.v_ff`, `vrc.v_ih`, `vrc.v_kk`, `vrc.v_nn`, `vrc.v_oh`, `vrc.v_ou`, `vrc.v_pp`, `vrc.v_rr`, `vrc.v_sil`, `vrc.v_ss`, `vrc.v_th`) and facial tracking blendshapes intact when modifying head topology.
- **Materials & Baking**:
  - Bake procedural Blender node graphs down to explicit PBR / Toon texture maps (`BaseColor` sRGB, `Normal` Non-Color OpenGL, `Roughness`/`Metallic`/`MatCapMask` Non-Color, `Emission` sRGB) because complex Cycles/EEVEE shader nodes do not transfer through FBX to Unity shaders (lilToon / Mobile Toon Lit).

### Step 3: Render Calibrated Ground Truth & Inspect
- Run `scripts/render_groundtruth.py` (via CLI or MCP `execute_blender_code`) to generate:
  - `front.png`, `three_quarter.png`, `side.png`, `detail.png`
  - `reference_sheet.png` (2x2 composite contact sheet under neutral studio lighting)
- **Visual Verification Gate**: Inspect `reference_sheet.png` directly against the user's reference:
  - Check silhouette proportions (muzzle profile, ear tilt, tail volume, digitigrade stance).
  - Check UV seams, normal map shading artifacts, inverted normals (backface culling check), and texture crispness.
  - Iterate inside Blender until the render matches the target look. Do **not** proceed to Unity with broken UVs, unapplied scale, or muddy textures.

### Step 4: Export Unity-Ready FBX + `visual_manifest.json`
- Consult `references/furry-topology-and-fbx-checklist.md` before final export.
- Ensure all Armatures and Meshes have:
  - Location `(0, 0, 0)`, Rotation `(0, 0, 0)`, Scale `(1, 1, 1)` (apply transforms safely without destroying Shape Keys).
  - Explicit normal orientation (recalculate outside; verify zero negative-scale mirrored objects).
- Export `.fbx` using Unity axis conventions (`-Z Forward`, `Y Up`, `Apply Scalings: FBX All`, `Add Leaf Bones: False`, `Bake Animation: False` for static/avatar base exports unless shipping baked clips).
- Emit `visual_manifest.json` next to the exported `.fbx` and `reference_sheet.png`. This manifest is required by `unity-instrumented-parity` to align Unity's test cameras and validate bounds, bones, shape keys, and material slots.

## Supporting Files in This Skill
- `scripts/render_groundtruth.py`: Calibrated 4-view studio renderer, mesh/rig validator, FBX exporter, and `visual_manifest.json` generator.
- `references/furry-topology-and-fbx-checklist.md`: Solutions for applying modifiers on meshes with Shape Keys, furry bone conventions, texture color-space rules, and Blender-to-Unity axis math.

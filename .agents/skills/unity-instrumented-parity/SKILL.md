---
name: unity-instrumented-parity
description: Instruments Unity via MCP (unity-mcp / Unity Agent Plugin) and C# Editor probes to verify compilation, render calibrated multi-angle Unity screenshots aligned with Blender's visual_manifest.json, compare visual parity against Blender and reference images, and inspect post-bake scene/avatar state without guessing. Do NOT use for initial Blender mesh modeling or standalone VPM repository indexing.
---

# Unity Instrumented Parity Skill ("Instrument, Never Guess")

## Iron Rules of Unity Live Coding

1. **NEVER Guess Scene, Prefab, or Animator State**: Do not hand-edit complex `.unity`, `.prefab`, or `.controller` YAML GUID wiring by guesswork, and never assume an FBX imported with the right scale, normals, or texture sRGB flags. Always execute an instrumentation probe and read the resulting JSON diagnostic report.
2. **NEVER Trust Static Pre-Bake Inspection Alone**: Non-destructive frameworks (**VRCFury**, **EasyQuestSwitch**, **VRCQuestTools**) mutate hierarchy, blendshapes, materials, and Animator controllers at Play/Build/Bake time. Inspect both the raw setup **and** the post-bake/PlayMode state.
3. **Visual Parity Gate is Mandatory**: A sub-project or master project is **not** done when C# compiles. You must render the asset inside Unity using the exact camera framing from Blender's `visual_manifest.json` and visually compare:
   **`[Target Reference]` ↔ `[Blender Ground Truth Render]` ↔ `[Unity PC Render]` ↔ `[Unity Android/Quest Render (if cross-platform)]`**.

## Tooling & Execution Priority

1. **Unity MCP / Unity Official Agent Plugin** (Preferred when Unity Editor is open):
   - Trigger asset refresh, check live console logs, invoke static C# probe menu items (`Tools/Agent Diagnostics/Run Visual Parity Probe`, `Tools/Agent Diagnostics/Run Scene & Bake Probe`), and inspect structured diagnostics.
2. **Compilation Verification Check**:
   - Do not rely solely on the tail of `Editor.log` (which can contain stale errors from prior reloads). Check Unity MCP console errors **and** verify updated `mtime` on `Library/ScriptAssemblies/*.dll` after code edits.
3. **Headless / Batch CLI Fallback** (Only when no live Editor session is open; note `-batchmode` without `-nographics` is required when capturing `RenderTexture` GPU renders on Linux/X11/Wayland):
   ```bash
   unity-editor -batchmode -projectPath . -executeMethod Custom.AgentDiagnostics.Editor.AgentVisualParityProbe.RunFromCli -quit
   ```

## Step-by-Step Instrumentation & Visual Diff Protocol

### Step 1: Install or Verify Diagnostic Probes
- Copy or include `scripts/AgentVisualParityProbe.cs` and `scripts/AgentBakeAndSceneProbe.cs` inside an `Editor/` folder (e.g., `Packages/com.custom.agent-probes/Editor/` or the active module's `Editor/Probes/`).
- Wait for domain reload and confirm zero C# compiler errors.

### Step 2: Configure Materials & Import Settings Explicitly via Editor API
- Verify `ModelImporter` settings on the imported `.fbx`:
  - `globalScale = 1.0`, `useFileScale = true`, `importBlendShapes = true`, `importNormals = ModelImporterNormals.Import`, `isReadable = true` (required by VRCFury / Quest tools mesh processing).
- Verify `TextureImporter` settings:
  - Normal maps: `textureType = TextureImporterType.NormalMap`.
  - Masks / Roughness / MatCap masks / AO: `sRGBTexture = false`.
  - BaseColor / Emission / MatCap color: `sRGBTexture = true`.
- Configure target shader (e.g., `lilToon` on PC; `VRChat/Mobile/Toon Lit` or `VRChat/Mobile/MatCap Lit` on Quest) via scripted `Material` setup so parameters are reproducible.

### Step 3: Run `AgentVisualParityProbe` & Compare Visually
- Point the probe at the instantiated Prefab/Root GameObject and Blender's `visual_manifest.json`.
- The probe outputs to `Temp/AgentDiagnostics/`:
  - `unity_front.png`, `unity_three_quarter.png`, `unity_side.png`, `unity_detail.png`, and `unity_reference_sheet.png`.
  - `parity_report.json` containing exact bounding-box deltas vs Blender, triangle/bone/blendshape diffs, missing material assignments, and non-sRGB texture mismatches.
- **Inspect both `parity_report.json` AND `unity_reference_sheet.png` vs Blender's `reference_sheet.png`**:
  - **Washed-out or overly dark colors?** Check Linear color space (`PlayerSettings.colorSpace == ColorSpace.Linear`) and `sRGBTexture` flags, or lilToon shadow/unlit threshold settings.
  - **Harsh black shading / seams?** Normal map missing `TextureImporterType.NormalMap` or DirectX/OpenGL green-channel flip, or split tangents.
  - **Scale / Framing mismatch?** Check `parity_report.json` `boundsDeltaMeters`—must be within `<= 0.005m` of Blender's manifest.
  - **Clipping visible in raw Scene View?** Do **not** edit the mesh before running Step 4 (VRCFury `BlendshapeLink` / `ArmatureLink` applies during bake/PlayMode!).

### Step 4: Run `AgentBakeAndSceneProbe`
- Execute `AgentBakeAndSceneProbe` to audit:
  - Missing `MonoBehaviour` scripts (instant blocker for VRChat Quest uploads).
  - VRChat Descriptor validity (`VRCAvatarDescriptor` visemes/eyelids/viewPosition or `VRCSceneDescriptor` spawn/respawn height).
  - VRCFury / Animator `Write Defaults` consistency across FX layers.
  - Active PhysBone components, affected transform counts, PhysBone colliders, and total uncompressed/VRAM texture footprint against PC and Quest budgets.

## Supporting Files in This Skill
- `scripts/AgentVisualParityProbe.cs`: C# Editor probe aligning Unity cameras to Blender's `visual_manifest.json`, capturing Linear->sRGB `RenderTexture` contact sheets, and generating `parity_report.json`.
- `scripts/AgentBakeAndSceneProbe.cs`: C# Editor probe auditing missing scripts, PhysBone/Quest limits, Animator Write Defaults consistency, VRAM footprint, and post-bake hierarchy state.
- `references/unity-mcp-and-parity-protocol.md`: Diagnostic rubric for diagnosing Blender-vs-Unity visual mismatches and VRCFury post-bake verification.

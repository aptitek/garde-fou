# Unity MCP & Visual Parity Verification Protocol

## 1. The Four-Way Visual Comparison Loop
Whenever creating or modifying a visual asset (furry avatar, outfit, prop, shader preset, or world module), evaluate these 4 artifacts side by side:
1. **Target Reference**: Concept art, reference photo, or original world/avatar screenshot.
2. **Blender Ground Truth (`reference_sheet.png`)**: Produced by `blender-visual-groundtruth`.
3. **Unity PC Render (`unity_reference_sheet.png`)**: Produced by `AgentVisualParityProbe` on `StandaloneWindows64` / `StandaloneLinux64` target with PC shaders (`lilToon`, Standard, custom).
4. **Unity Android/Quest Render**: Produced by `AgentVisualParityProbe` after running `EasyQuestSwitch` (Worlds) or `VRCQuestTools` preview (Avatars) using mobile shaders (`VRChat/Mobile/Toon Lit`, `VRChat/Mobile/MatCap Lit`, or mobile lightmapped shaders).

## 2. Diagnosing Common Blender <-> Unity Divergences

| Symptom in `unity_reference_sheet.png` | Probable Root Cause | Deterministic Fix |
| :--- | :--- | :--- |
| Washed-out, milky, or chalky colors | `PlayerSettings.colorSpace` is `Gamma` or mask texture marked `sRGB=true` | Enforce `ColorSpace.Linear`; set mask textures `sRGBTexture = false` |
| Pitch-black shading creases or inverted light direction | Normal map imported as `Default` texture or DirectX `-Y` normal map | Set `TextureImporterType.NormalMap`; flip Green channel if baked in DirectX format |
| Flat silhouette / missing fur outline compared to reference | `lilToon` Outline pass not enabled or `_OutlineWidthMask` unassigned | Enable lilToon Outline preset via Editor material script and assign linear mask |
| Mesh appears 100x too big or rotated 90 degrees | Blender FBX exported without `FBX_SCALE_ALL` or unapplied Armature rotation | Re-run `render_groundtruth.py --export-fbx` after `Apply Rotation & Scale` in Blender |
| Clothing clips through furry chest/hips in static Scene View | VRCFury `BlendshapeLink` / `ArmatureLink` hasn't baked yet | Enter PlayMode with Gesture Manager or trigger VRCFury test build **before** touching vertices |

## 3. Verifying Compilation Reliably on Live Unity Projects
- After editing any `.cs` file inside `Packages/com.custom.*/`:
  1. Trigger `AssetDatabase.Refresh()` via Unity MCP (`refresh_assets` / menu execution).
  2. Query live Unity MCP console errors (`error` level).
  3. Confirm the assembly `.dll` inside `Library/ScriptAssemblies/com.custom.*.editor.dll` updated its modification timestamp (`mtime`) and zero CSxxxx compiler errors remain before running any probe menu item.

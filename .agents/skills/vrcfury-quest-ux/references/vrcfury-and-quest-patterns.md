# VRCFury, EasyQuestSwitch & VRCQuestTools Reference Patterns

## 1. VRCFury Non-Destructive Furry Avatar Patterns

### Pattern A: Modular Clothing / Harness with Zero Base Mesh Modification
1. Parent the outfit prefab at the Avatar root `(0, 0, 0)` inside `com.custom.<outfit>`.
2. Add VRCFury **`Armature Link`**:
   - Link Root: `Hips` (or `Armature`), matching standard humanoid + furry tail/ear bones by name.
3. Add VRCFury **`Toggle`**:
   - Menu Path: `Outfits/<Name>`, Saved: `true`, Default On: as desired.
   - Include a **Blendshape action** inside the Toggle (or `BlendshapeLink`) driving the base body mesh's `Shrink_Chest = 100`, `Shrink_Fluff_Neck = 100`, etc., **only when the outfit is enabled**.
   - Result: Zero clipping when worn, untouched fluffy silhouette when toggled off, and zero destructive edits to `com.stock.<base>`.

### Pattern B: Interactive Props & Gimmicks
- Keep world-drop props (`ParentConstraint` / `VRCParentConstraint` or VRCFury `World Constraint` feature) inside the prefab hierarchy rather than asking the user to create external scene anchors.
- Use **VRChat Native Constraints** (`VRCConstraint` components introduced in SDK 3.7+) rather than legacy `UnityEngine.Animations.ParentConstraint` so constraints remain compatible with **Android/Quest**!

## 2. Cross-Platform Worlds with `EasyQuestSwitch` (`vrchat.jordo.easyquestswitch`)

`EasyQuestSwitch` eliminates maintaining two separate scenes (`World_PC.unity` vs `World_Quest.unity`).
- **GameObject Platform Toggling**:
  - Group PC-only visual polish under `Env_PC_Only` (Post-Processing Volume, Realtime Reflection Probes, GPU Particles, Mirrors HQ) and Quest mobile equivalents under `Env_Quest_Only` (Baked MatCap water, simplified static meshes, mobile LUT/fog settings).
  - Register both in `EasyQuestSwitch` so platform target switches toggle active states automatically before build.
- **Material & Shader Switching**:
  - Map heavy PC shaders (Standard Specular, custom glass/water shaders, AudioLink-heavy surface shaders) to mobile equivalents (`VRChat/Mobile/Lightmapped`, `VRChat/Mobile/MatCap Lit`, `VRChat/Mobile/Particles/Additive`) inside `EasyQuestSwitch` material swap lists.
- **Verification**:
  - Switch `EditorUserBuildSettings.activeBuildTarget` (or trigger `EasyQuestSwitch` preview apply) and run `AgentVisualParityProbe` to verify lighting, exposure, and material swaps visually before uploading!

## 3. Cross-Platform Avatars with `VRCQuestTools` (`com.kurotu.vrc-quest-tools`)

| Resource | Quest "Good / Medium" Target | Quest Hard "Very Poor" Ceiling / Rules |
| :--- | :--- | :--- |
| **Shaders** | `VRChat/Mobile/*` ONLY | Custom shaders are stripped/blocked on Quest avatars |
| **Triangles** | `<= 15,000` (Medium) | Keep `<= 20,000` where possible; decimate fur cards cleanly in Blender if needed |
| **Material Slots** | `<= 2–4` (Atlas in Blender!) | Minimize draw calls via texture atlasing |
| **PhysBone Components** | `<= 4–6` (Ears + Tail) | **Hard limit: 8** (excess PhysBones freeze on Quest!) |
| **PhysBone Affected Transforms** | `<= 32` | **Hard limit: 64** |
| **PhysBone Colliders** | `<= 4` (Hands + Head/Torso) | **Hard limit: 16** |
| **Compressed Texture Size** | `<= 10–18 MB` (ASTC 6x6) | Target `<= 40 MB` total VRAM |

### Preserving `lilToon` Visual Identity on Quest
- Raw `lilToon` relies on custom shadow borders, rim lights, emission masks, and MatCaps that vanish if naively assigned a raw Albedo texture on `VRChat/Mobile/Toon Lit`.
- **Best Practice**: Use `VRCQuestTools` texture baking (which composites lilToon main color tints, shadow overlays, and emission/matcap layers into a single mobile diffuse texture) OR bake the stylized diffuse texture directly in `blender-visual-groundtruth`, then verify side-by-side with `AgentVisualParityProbe`!

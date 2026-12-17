# Furry Topology, Shape Keys & Blender-to-Unity FBX Checklist

## 1. Applying Modifiers Without Destroying Shape Keys
Blender natively refuses `bpy.ops.object.modifier_apply()` on meshes that contain Shape Keys (Visemes, ARKit/Babble face tracking, or body `Shrink_*` keys).
- **Rule**: Never silently drop Shape Keys to apply a Mirror or Subdivision modifier.
- **Safe `bpy` Pattern**:
  1. Duplicate the Basis mesh per active Shape Key, apply the modifier on each duplicate, and rejoin via `join_shapes` **only** when vertex counts remain identical across all deformed states (safe for `Mirror` without dynamic clipping threshold drift and `Subdivision Surface`; **unsafe** for `Boolean` or `Weld` with variable merges).
  2. For modular outfits/props without visemes, apply `Mirror` + `Weighted Normal` **before** authoring `Fit_*` / `Shrink_*` blendshapes.

## 2. Furry Avatar Rigging & PhysBone Chain Readiness
- **Orientation**: Character faces **`-Y`** in Blender (`+Z` Up, `+X` Left, `-X` Right).
- **Humanoid + Furry Extra Bones**:
  - Ears: `Ear.001.L` -> `Ear.002.L` -> `Ear.003.L` (mirrored `.R`), parented to `Head`.
  - Cheek Fluff / Whiskers / Hair Tufts: Parented to `Head`, symmetrical `.L` / `.R`.
  - Muzzle / Jaw: If using a `Jaw` bone, verify Unity Humanoid Avatar mapping does **not** auto-assign `Jaw` to a cheek fluff or tongue bone (causes open-mouth distortion in VRChat). Prefer leaving Unity Humanoid `Jaw` unmapped when speech uses viseme blendshapes (`vrc.v_*`).
  - Tail: `Tail.001` -> `Tail.002` -> ... parented to `Hips` (not `Spine`), with clean roll alignment so PhysBone pitch/yaw axes behave symmetrically.
  - Digitigrade Legs: Keep `UpperLeg` -> `LowerLeg` -> `Foot` -> `Toes` compatible with Unity Humanoid IK; avoid >175-degree straight knee rest angles (keep slight forward knee bend so VRChat IK bends knees forward).

## 3. Non-Destructive Clothing & Prop Fitting
- **Anti-Pattern**: Shrinking the base body vertices in `Basis` to hide poke-through under a jacket or harness. When the outfit is toggled off in VRChat, the avatar body looks deformed, and shrinking further causes the outfit to appear floating.
- **Best Practice**:
  1. Keep base body `Basis` untouched.
  2. Check existing `Shrink_Torso`, `Shrink_Arms`, `Shrink_Legs`, `Flatten_Fluff_*` shape keys on the furry base.
  3. Transfer weights from the base body to the garment (`Data Transfer` -> Vertex Data -> Vertex Groups -> Nearest Face Interpolated) while the base is in its rest pose with target fit keys evaluated if needed.
  4. Record the required base shrink blendshapes in `visual_manifest.json` notes so VRCFury `BlendshapeLink` or Toggle activates them automatically in Unity.

## 4. Texture Baking & Color Space Contract
| Map Type | Color Space in Blender / Unity | File Format | Unity Importer Notes |
| :--- | :--- | :--- | :--- |
| `BaseColor` / `MainTex` | `sRGB` | PNG (8-bit RGBA) | `sRGB (Color Texture) = true` |
| `Normal` | `Non-Color` (**OpenGL +Y**) | PNG (8/16-bit RGB) | `Texture Type = Normal map` (if DirectX `-Y`, invert G channel first!) |
| `Roughness` / `Metallic` / `Mask` | `Non-Color` | PNG (Linear) | `sRGB (Color Texture) = false` |
| `MatCap` / `Emission` | `sRGB` | PNG | `sRGB (Color Texture) = true` |
| `OutlineMask` / `AO` | `Non-Color` | PNG | `sRGB (Color Texture) = false` |

## 5. Pre-Export Verification Gates
- [ ] Zero negative scale on any object or bone (`Ctrl+A -> All Transforms` on static props; `Apply Scale & Rotation` on Armature + child meshes).
- [ ] Face Orientation check passes (all exterior surfaces blue/outward; deliberate double-sided fur cards handled explicitly via shader cull mode, not accidental flipped shells).
- [ ] `Add Leaf Bones` is **OFF** in FBX exporter (avoids doubling PhysBone transforms on Quest).
- [ ] `visual_manifest.json` and `reference_sheet.png` exist in the output folder alongside the `.fbx`.

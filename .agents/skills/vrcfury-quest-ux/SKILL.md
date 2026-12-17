---
name: vrcfury-quest-ux
description: Builds non-destructive VRChat avatar setups with VRCFury, configures cross-platform PC and Android/Quest switching with EasyQuestSwitch (worlds/scenes) and VRCQuestTools (avatars), and creates foolproof 1-click Unity Editor UX windows and custom inspectors for end users. Do NOT use for initial Blender mesh sculpting or standalone VPM index administration.
---

# VRCFury, Cross-Platform Quest & Foolproof Unity UX Skill

## Core Philosophy

End-user work inside Unity must be **frictionless, non-destructive, and reversible**. The user (or future you importing a `com.custom.*` package into a master project) should never have to manually merge FX Animator layers, copy VRC Expression Parameters by hand, re-parent 25 furry ear/tail bones manually, or toggle dozens of GameObjects every time they switch between PC and Android/Quest builds.

## 1. Non-Destructive Avatar Architecture with VRCFury (`com.vrcfury.vrcfury`)

- **Zero Direct Mutation of `com.stock.*` Base Prefabs**:
  - Never overwrite the original FBX, FX controller, or Expression Parameters inside a `com.stock.*` base package.
  - Package every outfit, prop, emote pack, facial tracking bridge, or shader swap as a **self-contained VRCFury Prefab** inside `com.custom.<feature>/Runtime/Prefabs/`.
- **Standard VRCFury Building Blocks**:
  - **`ArmatureLink`**: Attach clothing, harnesses, or furry accessories cleanly onto humanoid or custom bones (`Hips`, `Chest`, `Head`, `Tail.001`, `Ear.001.L`) without breaking the base hierarchy.
  - **`BlendshapeLink` & Shrink Toggles**: Synchronize garment visemes/breathing blendshapes with the base mesh, and drive base body `Shrink_*` / `Fit_*` blendshapes automatically whenever an outfit toggle is active (eliminates clipping without shrinking the base body mesh!).
  - **`Toggle` & `FullController`**: Encapsulate menu icons, saved states, exclusive tags, parameter drivers, and custom animation layers directly on the modular prefab. Use consistent Write Defaults (`Match Avatar` / VRCFury auto-normalization).
- **Mandatory Bake Verification**:
  - Test every VRCFury prefab via **Gesture Manager** PlayMode or VRCFury's **Test Copy / Build** menu via Unity MCP + `AgentBakeAndSceneProbe` to confirm menu paths, bone merges, and shrink blendshapes evaluate properly.

## 2. Cross-Platform PC ↔ Android (Quest) Automation

Apply the right tool for the right VRChat domain—never conflate World switchers with Avatar converters:

### A. VRChat Worlds & Shared Scenes → `EasyQuestSwitch` (`vrchat.jordo.easyquestswitch`)
- Wire `EasyQuestSwitch` controller/components in the scene so switching Unity's Build Target (`StandaloneWindows64` ↔ `Android`) automatically:
  - Enables/disables PC-only GameObjects (planar reflections, heavy particle systems, post-processing volumes, high-poly detail props) vs Quest-optimized LOD replacements.
  - Swaps PC materials/shaders to mobile-friendly lightmapped shaders (`VRChat/Mobile/*` or baked mobile shaders).
  - Adjusts colliders, audio sources, or reflection probes per platform without maintaining two separate diverging `.unity` scene files!
- For **UdonSharp** scripts in cross-platform worlds:
  - Obey Udon constraints strictly (no C# generics on user methods, no `try/catch`, no unsupported LINQ, explicit `[UdonSynced]` + `RequestSerialization()`).

### B. VRChat Avatars → `VRCQuestTools` (`com.kurotu.vrc-quest-tools`) + VRCFury Platform Filters
- Use **VRCQuestTools** (`AvatarConverterSettings`) alongside VRCFury platform-conditional components so a single master avatar hierarchy builds cleanly for both PC and Quest:
  - Map `lilToon` PC materials to **`VRChat/Mobile/Toon Lit`** or **`VRChat/Mobile/MatCap Lit`** with baked diffuse/matcap textures (verify visual parity with `AgentVisualParityProbe` on the Android target!).
  - Keep active Quest PhysBones `<= 8` components, `<= 64` affected transforms, and `<= 16` PhysBone colliders (prioritize **Tail** and **Ears** on furry avatars; freeze secondary hair tufts/whiskers on Quest).
  - Strip PC-only lights, constraints, cloth, audio sources, and verify `missingScriptCount == 0` via `AgentBakeAndSceneProbe`.

## 3. Foolproof Unity Editor UX for the User

Every `com.custom.*` package must expose a clean, self-explanatory experience in Unity:

1. **Drop-In Prefab + 1-Click Installer Window**:
   - Adapt `templates/ModularInstallerWindow.cs.template` inside `Editor/`.
   - Expose a clear top-menu entry: `Tools/<Custom Module Name>/Setup & Diagnostics`.
2. **Required UX Features in Every Custom Editor / Window**:
   - **Auto-Detection**: Automatically detect the active `VRCAvatarDescriptor` (or `VRCSceneDescriptor` for worlds) in the scene or selection.
   - **Pre-Flight Status Badges**: Visual green/yellow/red indicators checking required VPM dependencies (`#if HAS_VRCFURY`, `#if HAS_EASY_QUEST_SWITCH`, `#if HAS_LILTOON`), target bone compatibility on the furry base, and PC/Quest readiness.
   - **1-Click Action Buttons**:
     - *"Install / Update Module on Avatar"* (instantiates prefab as child, aligns transforms, configures target bone/blendshape links).
     - *"Verify Visual & Quest Readiness"* (triggers diagnostic check and summarizes results in plain language).
     - *"Remove Module Cleanly"* (non-destructive uninstall).
   - **Strict Undo & Dirty Persistence**:
     - Always call `Undo.RegisterCreatedObjectUndo`, `Undo.RecordObject`, `EditorUtility.SetDirty`, and `PrefabUtility.RecordPrefabInstancePropertyModifications` so `Ctrl+Z` works reliably and changes persist when saving the scene!

## Supporting Files in This Skill
- `templates/ModularInstallerWindow.cs.template`: Ready-to-customize `EditorWindow` template with dependency guards, auto-avatar detection, 1-click non-destructive install/uninstall, and full `Undo` support.
- `references/vrcfury-and-quest-patterns.md`: Recipes for furry ear/tail/muzzle VRCFury setups, `EasyQuestSwitch` world profiles, `VRCQuestTools` lilToon-to-Mobile parity tips, and Quest performance budgets.

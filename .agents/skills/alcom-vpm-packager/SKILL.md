---
name: alcom-vpm-packager
description: Structures every VRChat avatar module, furry base wrapper, prop, shader tool, or world sub-project as a modular VPM package managed locally via ALCOM and vrc-get. Enforces com.stock.* (commercial/generic, strictly git-ignored and never committed) vs com.custom.* (custom modular code/assets) conventions, Runtime/Editor .asmdef isolation, local ALCOM registration, and sandbox test-project resolution. Do NOT use for Blender 3D modeling/rendering or visual render diffing.
---

# ALCOM & VPM Modular Packager Skill

## Core Architecture Principle

Every sub-project—whether wrapping a commercial furry avatar base, building a custom VRCFury prop/gimmick, or developing reusable world prefabs and Editor tools—must be packaged as a **standalone VPM package** registered locally in **ALCOM** (powered by the `vrc-get` backend) and consumed cleanly by master projects. Never dump loose unstructured scripts and assets directly into `Assets/` of a monolithic master project when they belong in a reusable module.

## Mandatory Namespace & Git Security Policy (`com.stock.*` vs `com.custom.*`)

### 1. `com.stock.<vendor-or-asset>` — Commercial & Generic Assets (NEVER COMMIT)
- **Scope**: Paid avatar bases, commercial clothing/props, purchased shaders/packs, or third-party generic assets converted into VPM packages for clean local reuse across projects in ALCOM.
- **Hard Security Guardrails**:
  - **NEVER** commit, stage (`git add`), or push `com.stock.*` packages or their binaries to any Git repository or online remote.
  - Before creating or linking any `com.stock.*` package inside a Git-tracked workspace, verify `.gitignore` explicitly excludes `**/com.stock.*/` and `Packages/com.stock.*`.
  - Keep `com.stock.*` packages stored in a dedicated local off-repo directory registered as a Local User Package or Local VPM Repository in ALCOM.

### 2. `com.custom.<module-name>` — Custom Modular Deliverables (Version-Controlled)
- **Scope**: All custom avatars extensions, furry props/gimmicks, custom shaders, world mechanics, VRCFury prefabs, EasyQuestSwitch setups, and Unity Editor UX tools authored in the project.
- **Standards**:
  - Semantic versioning (`0.1.0`, `1.0.0`, etc.) in `package.json`.
  - Explicit `vpmDependencies` declaring required VPM packages (`com.vrchat.avatars` or `com.vrchat.worlds`, `com.vrcfury.vrcfury`, `jp.lilxyzw.liltoon`, `vrchat.jordo.easyquestswitch`, `com.kurotu.vrc-quest-tools`, or local `com.stock.*` base dependencies).
  - Clean separation between `Runtime/`, `Editor/`, and `Samples~/` (or `Tests/`).

## Standard VPM Package Layout

```text
com.custom.<feature>/
├── package.json
├── CHANGELOG.md
├── Runtime/
│   ├── com.custom.<feature>.runtime.asmdef   # (Only if C# runtime/Udon scripts exist)
│   ├── Meshes/                               # FBX + visual_manifest.json from Blender
│   ├── Materials/
│   ├── Textures/
│   ├── Animations/
│   └── Prefabs/                              # Drop-in VRCFury / World prefabs
├── Editor/
│   ├── com.custom.<feature>.editor.asmdef    # includePlatforms: ["Editor"]
│   ├── InstallerWindow.cs                    # 1-click user UX
│   └── Probes/                               # Optional module-specific verification hooks
└── Samples~/
    └── SandboxDemo/                          # Isolated test scene for fast rendering & parity checks
```

## ALCOM & `vrc-get` CLI Workflow

ALCOM shares its configuration (`settings.json`), cache, and VPM resolution engine directly with **`vrc-get`**. Automate dependency management via CLI instead of asking the user to click manually through menus whenever possible:

1. **Scaffold & Validate Package**:
   - Start from `templates/package.custom.json` or `templates/package.stock.json`.
   - Use `templates/asmdef-templates.json` with `versionDefines` so Editor scripts compile cleanly even when optional packages are absent.
2. **Register Locally in ALCOM**:
   - Run `scripts/register_alcom_local.py` to validate the VPM manifest, enforce `.gitignore` rules for `com.stock.*`, register the folder in ALCOM's `userPackages` / local VPM `index.json`, and verify visibility:
     ```bash
     python3 .agents/skills/alcom-vpm-packager/scripts/register_alcom_local.py --package-dir /path/to/com.custom.my-prop --register-alcom
     ```
3. **Resolve Dependencies in Sandbox or Master Project**:
   - Use `vrc-get` inside the target Unity project root:
     ```bash
     vrc-get install com.vrcfury.vrcfury
     vrc-get resolve
     ```
   - Link local under-development packages into a small **Sandbox Host Project** first (either via `Packages/vpm-manifest.json` + local repo or symlink/embedded `Packages/com.custom.<feature>`) so Unity compiles and renders in seconds before loading into the heavy master avatar/world project.

## Supporting Files in This Skill
- `scripts/register_alcom_local.py`: Validator, `com.stock.*` Git leak blocker, local VPM `index.json` builder, and ALCOM `settings.json` local package registrar.
- `templates/package.custom.json` & `templates/package.stock.json`: VPM-compliant `package.json` templates.
- `templates/asmdef-templates.json`: Safe `Runtime` and `Editor` `.asmdef` patterns with `versionDefines`.
- `references/vpm-alcom-conventions.md`: VPM dependency IDs table (VRChat SDKs, VRCFury, lilToon, Poiyomi, EasyQuestSwitch, VRCQuestTools) and sandbox-to-master promotion checklist.

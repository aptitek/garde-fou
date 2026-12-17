# VPM & ALCOM Modular Conventions

## 1. Standard VPM Package Identifiers & Repositories
Use exact VPM package IDs inside `vpmDependencies`:

| Tool / SDK | VPM Package ID | Typical Version Constraint | VPM Repo Source |
| :--- | :--- | :--- | :--- |
| **VRChat Avatars SDK3** | `com.vrchat.avatars` | `>=3.7.0 <4.0.0` | Official VRChat Curated |
| **VRChat Worlds SDK3** | `com.vrchat.worlds` | `>=3.7.0 <4.0.0` | Official VRChat Curated |
| **VRCFury** | `com.vrcfury.vrcfury` | `>=1.1100.0` | `https://vcc.vrcfury.com` |
| **lilToon** | `jp.lilxyzw.liltoon` | `>=1.8.0` | `https://lilxyzw.github.io/vpm-repos/vpm.json` |
| **EasyQuestSwitch** | `vrchat.jordo.easyquestswitch` | `>=1.1.0` | VRChat Community / Jordo VPM |
| **VRCQuestTools** | `com.kurotu.vrc-quest-tools` | `>=2.8.0` | `https://kurotu.github.io/vpm-repos/vpm.json` |
| **Gesture Manager** | `vrchat.blackstartx.gesture-manager` | `>=3.9.0` | Official VRChat Curated |
| **AudioLink** | `com.llealloo.audiolink` | `>=2.0.0` | Official VRChat Curated |

## 2. `com.stock.*` vs `com.custom.*` Decision Matrix

| Asset Type | Prefix | Storage Location | Git Policy |
| :--- | :--- | :--- | :--- |
| Booth / Gumroad paid furry base (e.g. Novabeast, Nardo, Regulus, Fox base) | `com.stock.<base>` | Local ALCOM `userPackages` folder outside public git repos | **STRICTLY GIT-IGNORED** |
| Paid commercial outfit, hair, or shader pack | `com.stock.<asset>` | Local ALCOM `userPackages` folder | **STRICTLY GIT-IGNORED** |
| Custom prop, VRCFury gimmick, custom retexture/addon prefab | `com.custom.<prop>` | Own Git repo or `Packages/com.custom.<prop>` | **Tracked & Versioned** |
| Custom world mechanic, EasyQuestSwitch profile tool, Udon module | `com.custom.<world-mod>` | Own Git repo or `Packages/com.custom.<world-mod>` | **Tracked & Versioned** |

## 3. Sandbox-First Workflow Before Master Project Integration
1. **Create / Update Sub-Project Package** (`com.custom.<module>`).
2. **Mount in Lightweight Sandbox Host Project** via ALCOM / `vrc-get`:
   - Contains only the VRChat SDK, required dependencies (e.g., `com.vrcfury.vrcfury`, `jp.lilxyzw.liltoon`, and optional `com.stock.<base>`), and `com.custom.<module>`.
   - Domain reload takes ~2–4 seconds instead of 45+ seconds in a 20 GB master project.
3. **Run Visual & Bake Instrumentation** (`unity-instrumented-parity`) inside the Sandbox scene (`Samples~/SandboxDemo`).
4. **Promote to Master Project**:
   - Bump `version` in `package.json` if needed.
   - Refresh/resolve in ALCOM (`vrc-get resolve`) inside the master Avatar or World project.
   - Re-run parity & bake probe once inside the master project to confirm zero layer/material/bone collisions.

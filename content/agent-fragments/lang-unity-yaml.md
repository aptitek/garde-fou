# Unity YAML Assets (`unity-yaml`, `GF080`)

## Scenes, Prefabs & Animator Controllers

- Never hand-edit complex `.unity`, `.prefab`, or `.controller` GUID wiring by guesswork; use instrumented Unity Editor probes.
- Keep zero missing `MonoBehaviour` script references (`m_Script: {fileID: 0}`, `UNITY-YAML-MISSING-SCRIPT`) in prefabs and scenes, as missing scripts block VRChat Quest uploads.
- Keep `m_WriteDefaultValues` consistent (`0` or `1`) across all states inside an `.controller` AnimatorController (`VRCHAT-MIXED-WRITE-DEFAULTS`).

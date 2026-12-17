# Visual Parity & Instrumented Ground Truth (`visual-parity`, `GF080`)

## Four-Way Visual Verification Gate

- Pair exported `.fbx` assets with `visual_manifest.json` and `reference_sheet.png` from Blender before Unity import (`PARITY-INVALID-VISUAL-MANIFEST`).
- Verify `unity_reference_sheet.png` and `parity_report.json` via `AgentVisualParityProbe` against Blender's camera framing (`boundsDeltaMeters <= 0.005m`), Linear color space, and `sRGBTexture` flags.
- Ignore ephemeral `Temp/AgentDiagnostics/` outputs in `.gitignore` rather than committing diagnostic renders.

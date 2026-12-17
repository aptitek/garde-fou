# VRChat Quest Cross-Platform & VRCFury (`vrc-quest`, `GF064`/`GF081`)

## VPM Stock Isolation, VRCFury & Quest Budgets

- Keep commercial/generic `com.stock.*` VPM packages strictly out of Git (`**/com.stock.*/`, `Packages/com.stock.*`, `UNITY-STOCK-PKG-COMMITTED`); commit only modular `com.custom.*` packages.
- Use `VRCFury` (`ArmatureLink`, `BlendshapeLink`, `Toggle`, `FullController`) for non-destructive avatar setups, `EasyQuestSwitch` for cross-platform worlds, and `VRCQuestTools` for avatars.
- Respect Quest limits (`<= 8` PhysBone components, `<= 64` affected transforms, `<= 16` colliders, `VRChat/Mobile/*` shaders) and keep `allowUnsafeCode: false` in `.asmdef` files.

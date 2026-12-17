//! Pure `#![no_std]` `ShaderLab`/HLSL, 3D Asset, and Unity Inter-Project Dependency violations.

use serde::{Deserialize, Serialize};

/// `ShaderLab` & HLSL/CGINC VR shader violations.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum ShaderViolation {
    /// Unbalanced braces, `CGPROGRAM`/`ENDCG`, `HLSLPROGRAM`/`ENDHLSL`, or `#if`/`#endif`.
    UnbalancedBlock,
    /// Local or `Packages/com.*` `#include` target could not be resolved.
    BrokenInclude,
    /// VR vertex shader missing Single-Pass Instanced stereo macros.
    VrMissingSinglePassInstanced,
    /// Unnamed `GrabPass {}` or global `#pragma multi_compile` keyword bloat.
    UnnamedGrabPassOrKeywordBloat,
}

impl ShaderViolation {
    /// Canonical rule code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::UnbalancedBlock => "SHADER-UNBALANCED-BLOCK",
            Self::BrokenInclude => "SHADER-BROKEN-INCLUDE",
            Self::VrMissingSinglePassInstanced => "SHADER-VR-MISSING-SINGLE-PASS-INSTANCED",
            Self::UnnamedGrabPassOrKeywordBloat => "SHADER-UNNAMED-GRABPASS-OR-KEYWORD-BLOAT",
        }
    }

    /// Actionable root-cause remediation.
    #[must_use]
    pub const fn remediation(self) -> &'static str {
        match self {
            Self::UnbalancedBlock => {
                "Balance every `{`/`}`, `CGPROGRAM`/`ENDCG`, `HLSLPROGRAM`/`ENDHLSL`, and `#if`/`#endif` block."
            }
            Self::BrokenInclude => {
                "Fix the `#include` path so it resolves to an existing local file or linked `Packages/<pkg>/...` shader include."
            }
            Self::VrMissingSinglePassInstanced => {
                "Add `UNITY_VERTEX_INPUT_INSTANCE_ID`, `UNITY_VERTEX_OUTPUT_STEREO`, and `UNITY_INITIALIZE_VERTEX_OUTPUT_STEREO(o)` for Single-Pass Instanced VR rendering."
            }
            Self::UnnamedGrabPassOrKeywordBloat => {
                "Name every `GrabPass { \"_SharedGrabTex\" }` and prefer `#pragma shader_feature_local` over global `#pragma multi_compile`."
            }
        }
    }
}

/// 3D asset pipeline & Git LFS violations.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum Asset3dViolation {
    /// Blender backup (`*.blend1`), Substance autosave, or OS temp file committed.
    BackupOrTempCommitted,
    /// Heavy 3D/texture/audio binary present without matching Git LFS tracking in `.gitattributes`.
    MissingGitLfsTracking,
    /// Malformed or incomplete `visual_manifest.json` ground-truth contract.
    InvalidVisualManifest,
}

impl Asset3dViolation {
    /// Canonical rule code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::BackupOrTempCommitted => "ASSET3D-BACKUP-OR-TEMP-COMMITTED",
            Self::MissingGitLfsTracking => "ASSET3D-MISSING-GIT-LFS-TRACKING",
            Self::InvalidVisualManifest => "PARITY-INVALID-VISUAL-MANIFEST",
        }
    }

    /// Actionable root-cause remediation.
    #[must_use]
    pub const fn remediation(self) -> &'static str {
        match self {
            Self::BackupOrTempCommitted => {
                "Remove backup/autosave files (`*.blend1`, `*.blend2`, `*_autosave_*.spp`) and ignore them in `.gitignore`."
            }
            Self::MissingGitLfsTracking => {
                "Track 3D/texture/audio binaries in `.gitattributes` with `filter=lfs diff=lfs merge=lfs -text`."
            }
            Self::InvalidVisualManifest => {
                "Ensure `visual_manifest.json` is valid JSON emitted by `blender-visual-groundtruth` with non-empty `cameras` and `bounds`."
            }
        }
    }
}

/// Inter-project Unity UPM / `VRChat` VPM dependency graph violations.
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum UnityDepViolation {
    /// Local `file:../...` package path missing or package `"name"` mismatch.
    BrokenLocalPath,
    /// Dependency cycle between local packages, VPM `dependencies`/`locked` drift, or unpinned Git UPM URL.
    VersionDriftOrCycle,
    /// Duplicate `.meta` GUID shared between the workspace and a linked local UPM/VPM package.
    CrossPackageGuidCollision,
    /// Commercial/generic `com.stock.*` VPM package committed to Git instead of git-ignored.
    StockPackageCommitted,
}

impl UnityDepViolation {
    /// Canonical rule code.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::BrokenLocalPath => "UNITY-DEP-BROKEN-LOCAL-PATH",
            Self::VersionDriftOrCycle => "UNITY-DEP-VERSION-DRIFT-OR-CYCLE",
            Self::CrossPackageGuidCollision => "UNITY-DEP-CROSS-PACKAGE-GUID-COLLISION",
            Self::StockPackageCommitted => "UNITY-STOCK-PKG-COMMITTED",
        }
    }

    /// Actionable root-cause remediation.
    #[must_use]
    pub const fn remediation(self) -> &'static str {
        match self {
            Self::BrokenLocalPath => {
                "Fix the `file:` path in `Packages/manifest.json` so it points to a valid UPM/VPM directory with matching `package.json` `name`."
            }
            Self::VersionDriftOrCycle => {
                "Break local UPM/VPM dependency cycles, reconcile `vpm-manifest.json` `dependencies` with `locked`, and pin Git UPM URLs to a `#tag` or `#commit`."
            }
            Self::CrossPackageGuidCollision => {
                "Regenerate colliding `.meta` GUIDs so local assets do not shadow linked package assets."
            }
            Self::StockPackageCommitted => {
                "Remove `com.stock.*` commercial/stock VPM packages from Git and add `**/com.stock.*/` and `Packages/com.stock.*` to `.gitignore`."
            }
        }
    }
}

//! 3D asset pipeline hygiene (`ASSET3D-BACKUP-OR-TEMP-COMMITTED`) and `.gitattributes`
//! Git LFS extension parser (`ASSET3D-MISSING-GIT-LFS-TRACKING`).

use std::collections::BTreeSet;

use gf_core::diagnostic::Span;
use gf_core::path::RepoPath;
use gf_core::tool_ingest::LangRuleFinding;
use gf_core::unity_violations::Asset3dViolation;
use serde_json::Value;

#[rustfmt::skip]
const HEAVY_3D_EXTS: &[&str] = &[
    "blend", "fbx", "glb", "psd", "kra", "spp", "tga", "exr", "hdr", "tif", "tiff",
    "wav", "ogg", "mp4", "unitypackage",
];

/// Returns `true` when `ext` (lowercase without dot) is a heavy 3D/texture/audio binary.
#[must_use]
pub fn is_heavy_3d_binary_ext(ext: &str) -> bool {
    HEAVY_3D_EXTS.iter().any(|e| ext.eq_ignore_ascii_case(e))
}

fn is_backup_or_temp_filename(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".blend1")
        || lower.ends_with(".blend2")
        || lower.ends_with(".blend3")
        || lower.ends_with(".blend@")
        || lower.ends_with(".spp.bak")
        || (lower.contains("_autosave_") && lower.strip_suffix(".spp").is_some())
        || lower == "thumbs.db"
        || lower == ".ds_store"
}

/// Checks whether `path` is a committed 3D backup/autosave or OS temp file.
#[must_use]
pub fn check_3d_backup_path(path: &RepoPath) -> Option<LangRuleFinding> {
    let file_name = path.file_name();
    if !is_backup_or_temp_filename(file_name) {
        return None;
    }
    let span = Span::new(1, 1).ok()?;
    Some(LangRuleFinding {
        violation: Asset3dViolation::BackupOrTempCommitted.into(),
        span,
        message: format!("3D backup/autosave or OS temp file `{file_name}` must not be committed"),
    })
}

fn extract_lfs_ext(line: &str) -> Option<String> {
    let mut parts = line.split_whitespace();
    let pattern = parts.next()?;
    let ext = pattern.strip_prefix("*.")?;
    if !parts.any(|tok| tok == "filter=lfs") {
        return None;
    }
    let clean = ext.trim().to_ascii_lowercase();
    (!clean.is_empty() && !clean.contains('*') && !clean.contains('/')).then_some(clean)
}

/// Extracts lowercase extensions (without leading dot) tracked via `filter=lfs` in `.gitattributes`.
#[must_use]
pub fn parse_gitattributes_lfs(source: &str) -> BTreeSet<String> {
    source.lines().filter_map(extract_lfs_ext).collect()
}

/// Validates a `visual_manifest.json` ground-truth contract emitted by `blender-visual-groundtruth`.
#[must_use]
pub fn check_visual_manifest_json(path: &RepoPath, source: &str) -> Option<LangRuleFinding> {
    if !path
        .file_name()
        .eq_ignore_ascii_case("visual_manifest.json")
    {
        return None;
    }
    let span = Span::new(1, 1).ok()?;
    let Ok(val) = serde_json::from_str::<Value>(source) else {
        return Some(LangRuleFinding {
            violation: Asset3dViolation::InvalidVisualManifest.into(),
            span,
            message: String::from("`visual_manifest.json` is not valid JSON"),
        });
    };
    let Some(obj) = val.as_object() else {
        return Some(LangRuleFinding {
            violation: Asset3dViolation::InvalidVisualManifest.into(),
            span,
            message: String::from("`visual_manifest.json` root must be a JSON object"),
        });
    };
    let has_bounds = obj
        .get("bounds")
        .and_then(Value::as_object)
        .is_some_and(|b| b.contains_key("unitySizeMeters") && b.contains_key("unityCenter"));
    let has_cameras = obj
        .get("cameras")
        .and_then(Value::as_object)
        .is_some_and(|c| !c.is_empty());
    if !has_bounds || !has_cameras {
        return Some(LangRuleFinding {
            violation: Asset3dViolation::InvalidVisualManifest.into(),
            span,
            message: String::from(
                "`visual_manifest.json` is missing required `bounds` (`unitySizeMeters`/`unityCenter`) or non-empty `cameras`",
            ),
        });
    }
    None
}

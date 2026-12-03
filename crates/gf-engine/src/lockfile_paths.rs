//! Arbitrary `[integrity] locked_paths` `BLAKE3` hashing and verification for `garde.lock` (`GF070`).

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use gf_core::{LockStatus, glob_matches};

const SKIPPED_WALK_DIRS: &[&str] = &[
    ".git",
    ".garde-fou-cache",
    "node_modules",
    "target",
    "dist",
    "storybook-static",
    ".wireit",
    ".task",
];

fn hash_file_blake3_hex(path: &Path) -> Result<String, std::io::Error> {
    let raw_bytes = fs::read(path)?;
    let digest = match std::str::from_utf8(&raw_bytes) {
        Ok(text) if text.contains('\r') => {
            let lf = text.replace("\r\n", "\n").replace('\r', "\n");
            blake3::hash(lf.as_bytes())
        }
        _ => blake3::hash(&raw_bytes),
    };
    Ok(digest.to_hex().to_string())
}

fn is_glob_pattern(pat: &str) -> bool {
    pat.contains('*') || pat.contains('?') || pat.contains('[')
}

fn walk_matching_globs(
    root: &Path,
    dir: &Path,
    globs: &[&str],
    out: &mut BTreeMap<String, String>,
) -> Result<(), std::io::Error> {
    for entry_res in fs::read_dir(dir)? {
        let entry = entry_res?;
        let path = entry.path();
        if path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| SKIPPED_WALK_DIRS.contains(&n))
        {
            continue;
        }
        let meta = fs::symlink_metadata(&path)?;
        if meta.is_dir() {
            walk_matching_globs(root, &path, globs, out)?;
        } else if meta.is_file() {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if globs.iter().any(|g| glob_matches(g, &rel)) {
                out.insert(rel, hash_file_blake3_hex(&path)?);
            }
        }
    }
    Ok(())
}

/// Computes deterministic `BLAKE3` hex digests for all files matching `[integrity] locked_paths`.
///
/// # Errors
///
/// Returns [`std::io::Error`] if reading directory entries or locked files fails.
pub fn compute_locked_files_map(
    root: &Path,
    locked_paths: &[String],
) -> Result<BTreeMap<String, String>, std::io::Error> {
    let mut out = BTreeMap::new();
    if locked_paths.is_empty() {
        return Ok(out);
    }
    let mut globs = Vec::new();
    for raw in locked_paths {
        let norm = raw.trim().trim_start_matches("./").replace('\\', "/");
        if norm.is_empty() {
            continue;
        }
        if is_glob_pattern(&norm) {
            globs.push(norm);
        } else {
            let full = root.join(&norm);
            if full.is_file() {
                out.insert(norm, hash_file_blake3_hex(&full)?);
            }
        }
    }
    if !globs.is_empty() {
        let glob_refs: Vec<&str> = globs.iter().map(String::as_str).collect();
        walk_matching_globs(root, root, &glob_refs, &mut out)?;
    }
    Ok(out)
}

/// Renders the optional `[locked_files]` TOML table appended to `garde.lock`.
#[must_use]
pub fn render_locked_files_section(locked_files: &BTreeMap<String, String>) -> String {
    if locked_files.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n[locked_files]\n");
    for (rel, hex) in locked_files {
        let escaped_key = rel.replace('\\', "\\\\").replace('"', "\\\"");
        out.push('"');
        out.push_str(&escaped_key);
        out.push_str("\" = \"");
        out.push_str(hex);
        out.push_str("\"\n");
    }
    out
}

/// Compares expected `locked_files` from `garde.lock` against actual digests on disk.
#[must_use]
pub fn compare_locked_files(
    expected: &BTreeMap<String, String>,
    actual: &BTreeMap<String, String>,
) -> Option<LockStatus> {
    for (path, exp_hash) in expected {
        match actual.get(path) {
            Some(act_hash) if act_hash == exp_hash => {}
            Some(act_hash) => {
                return Some(LockStatus::Tampered {
                    expected: format!("locked:{path}:{exp_hash}"),
                    actual: format!("locked:{path}:{act_hash}"),
                });
            }
            None => {
                return Some(LockStatus::Tampered {
                    expected: format!("locked:{path}:{exp_hash}"),
                    actual: format!("locked:{path}:<missing>"),
                });
            }
        }
    }
    for (path, act_hash) in actual {
        if !expected.contains_key(path) {
            return Some(LockStatus::Tampered {
                expected: format!("locked:{path}:<unlocked>"),
                actual: format!("locked:{path}:{act_hash}"),
            });
        }
    }
    None
}

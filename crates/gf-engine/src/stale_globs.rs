//! Imperative shell walker verifying `[domains].forme_adapter_globs` and `[paths].ignore_paths`
//! against existing files on disk (`GF070`).

use std::path::Path;

use gf_core::{Config, Diagnostic, RepoPath, Validation};
use gf_rules::check_stale_config_globs;
use ignore::WalkBuilder;

use crate::types::EngineError;

fn should_enter(entry_path: &Path, root: &Path) -> bool {
    let Ok(rel) = entry_path.strip_prefix(root) else {
        return true;
    };
    !rel.components().any(|comp| {
        comp.as_os_str().to_str().is_some_and(|s| {
            matches!(
                s,
                ".git" | ".garde-fou-cache" | "target" | "node_modules" | ".venv" | "mutants.out"
            )
        })
    })
}

/// Checks configured `forme_adapter_globs` and `ignore_paths` against existing files under `root`.
///
/// # Errors
///
/// Returns [`EngineError`] if directory traversal fails.
pub fn audit_stale_config_globs(
    root: &Path,
    config: &Config,
) -> Result<Vec<Diagnostic>, EngineError> {
    if config.domains.forme_adapter_globs.is_empty() && config.ignore_paths.is_empty() {
        return Ok(Vec::new());
    }
    let root_owned = root.to_path_buf();
    let walker = WalkBuilder::new(root)
        .hidden(false)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(true)
        .filter_entry(move |e| should_enter(e.path(), &root_owned))
        .build();

    let mut existing = Vec::new();
    for item in walker {
        let entry = item.map_err(|err| EngineError::Io(std::io::Error::other(err.to_string())))?;
        if !entry.file_type().is_some_and(|ft| ft.is_file()) {
            continue;
        }
        if let Ok(rel) = entry.path().strip_prefix(root)
            && let Some(rel_str) = rel.to_str()
            && let Ok(repo_path) = RepoPath::new(rel_str)
        {
            existing.push(repo_path);
        }
    }
    Ok(match check_stale_config_globs(&existing, config) {
        Validation::Valid(()) => Vec::new(),
        Validation::Invalid(diags) => diags,
    })
}

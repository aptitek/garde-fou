//! Pure `#![no_std]` anti-literal-obfuscation (`GF070`) and stale-config-glob (`GF070`) evaluators.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use gf_core::{Config, Diagnostic, RepoPath, Span, UastDocument, Validation, glob_matches};

use crate::checks::{SourceLoc, rule_error};

/// Evaluates AST literal obfuscation findings (`GF070`, `anti-literal-obfuscation`).
pub fn check_literal_obfuscations(doc: &UastDocument) -> Validation<(), Diagnostic> {
    let diags: Vec<Diagnostic> = doc
        .literal_obfuscations
        .iter()
        .map(|finding| {
            rule_error(
                "GF070",
                format!(
                    "[anti-literal-obfuscation] obfuscated literal `{}` in `{}`: bypassing a `garde-fou` rule via literal obfuscation is strictly forbidden",
                    finding.pattern, doc.path
                ),
                "Never bypass a `garde-fou` rule by obfuscating extensions, paths, or string literals. Fix the underlying architecture or configure an explicit, justified exclusion in `garde-fou.toml`.",
                SourceLoc::new(&doc.path, finding.span),
            )
        })
        .collect();
    Validation::<(), Diagnostic>::from_errors(diags)
}

fn pattern_matches_any(pattern: &str, existing_paths: &[RepoPath]) -> bool {
    existing_paths.iter().any(|p| {
        glob_matches(pattern, p.as_str())
            || (!pattern.contains('/') && glob_matches(pattern, p.file_name()))
    })
}

fn push_stale_glob_diags(
    section: &str,
    patterns: &[String],
    existing_paths: &[RepoPath],
    out: &mut Vec<Diagnostic>,
) {
    let manifest = RepoPath::manifest();
    let loc = SourceLoc::new(&manifest, Span::FIRST);
    for pat in patterns {
        if !pattern_matches_any(pat, existing_paths) {
            out.push(rule_error(
                "GF070",
                format!(
                    "[stale-config-glob] `{section}` pattern `{pat}` matches no existing file on disk"
                ),
                "Remove obsolete architectural exception globs from `garde-fou.toml` or update them to match existing files, then re-seal with `garde lock`.",
                loc,
            ));
        }
    }
}

/// Reports stale `[domains].forme_adapter_globs` or `[paths].ignore_paths` patterns matching no file on disk (`GF070`).
#[must_use]
pub fn check_stale_config_globs(
    existing_paths: &[RepoPath],
    config: &Config,
) -> Validation<(), Diagnostic> {
    let mut diags = Vec::new();
    push_stale_glob_diags(
        "[domains].forme_adapter_globs",
        &config.domains.forme_adapter_globs,
        existing_paths,
        &mut diags,
    );
    push_stale_glob_diags(
        "[paths].ignore_paths",
        &config.ignore_paths,
        existing_paths,
        &mut diags,
    );
    Validation::<(), Diagnostic>::from_errors(diags)
}

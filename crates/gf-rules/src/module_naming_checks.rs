//! Pure `#![no_std]` module naming hygiene evaluator (`GF001` anti-saucissonnage).
//!
//! Blocks non-semantic catch-all filenames (`*_aux.*`, `*_helper.*`, `*_helpers.*`,
//! `*_util.*`, `*_utils.*`, `*_misc.*`, `*_tmp.*`, `*_temp.*`, `*_batch_[a-z0-9]*.*`)
//! inside `DomainKind::Code`, while exempting `tests/**` and `tests/common/mod.rs`.

use alloc::format;

use gf_core::{
    Config, Diagnostic, DomainKind, RepoPath, Span, UastDocument, Validation, classify_path,
    glob_matches,
};

use crate::checks::{SourceLoc, rule_error};

const FORBIDDEN_SUFFIXES: &[&str] = &[
    "_aux", "_helper", "_helpers", "_util", "_utils", "_misc", "_tmp", "_temp",
];

fn is_test_exempt_path(raw: &str) -> bool {
    raw == "tests/common/mod.rs"
        || glob_matches("tests/**", raw)
        || glob_matches("**/tests/**", raw)
}

fn effective_module_stem(path: &RepoPath) -> &str {
    let fname = path.file_name();
    let is_dir_entry = matches!(
        fname,
        "mod.rs" | "index.ts" | "index.tsx" | "index.js" | "index.jsx" | "__init__.py"
    );
    if is_dir_entry {
        let dir = path.as_str().rsplit_once('/').map_or("", |(d, _)| d);
        return dir.rsplit('/').next().unwrap_or("");
    }
    fname.rsplit_once('.').map_or(fname, |(stem, _)| stem)
}

fn has_batch_ticket_marker(lower_stem: &str) -> bool {
    let Some((prefix, rest)) = lower_stem.split_once("_batch_") else {
        return false;
    };
    !prefix.is_empty()
        && rest
            .bytes()
            .next()
            .is_some_and(|b| b.is_ascii_alphanumeric())
}

fn has_forbidden_catchall_name(stem: &str) -> bool {
    let lower = stem.to_ascii_lowercase();
    FORBIDDEN_SUFFIXES.iter().any(|suf| lower.ends_with(suf)) || has_batch_ticket_marker(&lower)
}

/// Evaluates module naming hygiene in `Code` to block catch-all split files (`GF001`).
pub fn check_module_naming_hygiene(
    doc: &UastDocument,
    config: &Config,
) -> Validation<(), Diagnostic> {
    if classify_path(&doc.path, &config.domains) != DomainKind::Code
        || is_test_exempt_path(doc.path.as_str())
    {
        return Validation::Valid(());
    }
    let stem = effective_module_stem(&doc.path);
    if !has_forbidden_catchall_name(stem) {
        return Validation::Valid(());
    }
    Validation::invalid_one(rule_error(
        "GF001",
        format!(
            "non-semantic catch-all module name `{}` (`{stem}`) violates SRP module hygiene",
            doc.path
        ),
        "Name split modules after cohesive domain concepts (e.g. `span_locator.rs`, `shader_uniforms.rs`) instead of catch-all suffixes (`*_aux`, `*_helpers`, `*_utils`, `*_misc`, `*_tmp`, `*_batch_*`).",
        SourceLoc::new(&doc.path, Span::FIRST),
    ))
}

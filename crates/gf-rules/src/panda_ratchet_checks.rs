//! Pure `#![no_std]` Panda CSS legacy stylesheet sunset ratchet (`[domains] legacy_css_sunset`, `GF061`).

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use gf_core::{
    Config, Diagnostic, Language, PandaViolation, RepoPath, Span, UastDocument, Validation,
    is_forme_token_path,
};

use crate::checks::{SourceLoc, rule_error};

fn normalize_rel(raw: &str) -> String {
    let trimmed = raw.trim().trim_start_matches("./");
    trimmed.replace('\\', "/")
}

fn is_styled_system_path(path: &str) -> bool {
    path.starts_with("styled-system/") || path.contains("/styled-system/")
}

fn check_new_raw_css(
    docs: &[UastDocument],
    sunset_set: &BTreeSet<String>,
    config: &Config,
    out: &mut Vec<Diagnostic>,
) {
    for doc in docs {
        if doc.language != Language::Css {
            continue;
        }
        let norm = normalize_rel(doc.path.as_str());
        if is_styled_system_path(&norm) || is_forme_token_path(&doc.path, &config.domains) {
            continue;
        }
        if !sunset_set.contains(&norm) {
            out.push(rule_error(
                "GF061",
                format!(
                    "[PANDA-LEGACY-CSS-SUNSET] new raw stylesheet `{}` is forbidden while `domains.legacy_css_sunset` ratchet is active",
                    doc.path
                ),
                "Author new styles using Panda CSS semantic tokens and `css()`/`cva()`/`sva()` recipes instead of adding raw CSS files.",
                SourceLoc::new(&doc.path, Span::FIRST),
            ));
        }
    }
}

fn check_pruned_sunset_entries(
    sunset_set: &BTreeSet<String>,
    existing_css: &BTreeSet<String>,
    out: &mut Vec<Diagnostic>,
) {
    let Ok(cfg_path) = RepoPath::new("garde-fou.toml") else {
        return;
    };
    for listed in sunset_set {
        if !existing_css.contains(listed) {
            out.push(rule_error(
                "GF061",
                format!(
                    "[PANDA-LEGACY-CSS-SUNSET] migrated stylesheet `{listed}` no longer exists; remove it from `domains.legacy_css_sunset`"
                ),
                "Remove migrated legacy CSS paths from `[domains] legacy_css_sunset` in `garde-fou.toml` to tighten the migration ratchet.",
                SourceLoc::new(&cfg_path, Span::FIRST),
            ));
        }
    }
}

/// Enforces a monotonically shrinking `[domains] legacy_css_sunset` migration list (`GF061`):
/// 1. Blocks any new raw CSS/SCSS stylesheet not listed in `legacy_css_sunset` (outside token files).
/// 2. Requires removing entries from `legacy_css_sunset` as soon as the legacy file is deleted/migrated.
pub fn check_legacy_css_sunset(
    docs: &[UastDocument],
    config: &Config,
) -> Validation<(), Diagnostic> {
    if config.domains.legacy_css_sunset.is_empty() {
        return Validation::Valid(());
    }
    let sunset_set: BTreeSet<String> = config
        .domains
        .legacy_css_sunset
        .iter()
        .map(|s| normalize_rel(s))
        .filter(|s| !s.is_empty())
        .collect();
    let existing_css: BTreeSet<String> = docs
        .iter()
        .filter(|d| d.language == Language::Css)
        .map(|d| normalize_rel(d.path.as_str()))
        .collect();
    let mut diags = Vec::new();
    check_new_raw_css(docs, &sunset_set, config, &mut diags);
    check_pruned_sunset_entries(&sunset_set, &existing_css, &mut diags);
    Validation::<(), Diagnostic>::from_errors(diags)
}

/// Detects cross-file duplicate Panda CSS `cva()`/`sva()` `base` blocks regardless of key order
/// (`PANDA-DUPLICATE-RECIPE-BASE`, `GF080`).
pub fn check_workspace_duplicate_panda_bases(docs: &[UastDocument]) -> Validation<(), Diagnostic> {
    let mut first_seen: BTreeMap<&str, (&RepoPath, Span)> = BTreeMap::new();
    let mut diags = Vec::new();
    let violation = PandaViolation::DuplicateRecipeBase;
    for doc in docs {
        let Some(we) = &doc.web_edge else {
            continue;
        };
        for (sig, span) in &we.panda_recipe_bases {
            if let Some(&(owner_path, owner_span)) = first_seen.get(sig.as_str()) {
                if owner_path != &doc.path {
                    diags.push(rule_error(
                        "GF080",
                        format!(
                            "[{}] Panda recipe `base` block duplicates `{owner_path}:{}` (commutative key-order match)",
                            violation.code(),
                            owner_span.start_line()
                        ),
                        violation.remediation(),
                        SourceLoc::new(&doc.path, *span),
                    ));
                }
            } else {
                first_seen.insert(sig.as_str(), (&doc.path, *span));
            }
        }
    }
    Validation::<(), Diagnostic>::from_errors(diags)
}

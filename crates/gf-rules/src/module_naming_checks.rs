//! Pure `#![no_std]` module naming hygiene evaluator (`GF001` anti-saucissonnage).
//!
//! Blocks non-semantic catch-all filenames (`*_aux.*`, `*_helper.*`, `*_helpers.*`,
//! `*_util.*`, `*_utils.*`, `*_misc.*`, `*_tmp.*`, `*_temp.*`, `*_batch_[a-z0-9]*.*`)
//! inside `DomainKind::Code`, while exempting `tests/**` and `tests/common/mod.rs`.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use gf_core::{
    Config, Diagnostic, DomainKind, Language, LimitsConfig, RepoPath, Severity, Span, UastDocument,
    Validation, classify_path, glob_matches,
};

use crate::checks::{
    MetricErrorSpec, SourceLoc, build_metric_error, rule_error, should_enforce_line_cap,
};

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

const MAX_FLAT_PREFIX_SIBLINGS: usize = 3;

/// Evaluates file line-count caps (`GF001`), separating Rust production and terminal `#[cfg(test)]` budgets.
pub fn check_file_line_caps(doc: &UastDocument, config: &Config) -> Validation<(), Diagnostic> {
    if !should_enforce_line_cap(doc) {
        return Validation::Valid(());
    }
    let limits = config.effective_limits_for(&doc.path);
    let mut diags = Vec::new();
    push_file_line_cap_diags(doc, limits, &mut diags);
    Validation::<(), Diagnostic>::from_errors(diags)
}

fn push_file_line_cap_diags(doc: &UastDocument, limits: LimitsConfig, diags: &mut Vec<Diagnostic>) {
    let loc = SourceLoc::new(&doc.path, doc.root.span);
    let remediation = "SRP: Split cohesive types or functions into focused submodules; never compact multiple statements onto single lines or delete tests/docs to reduce line count.";
    if let (Some(prod), Some(test)) = (doc.prod_lines, doc.test_lines) {
        let max_prod = limits.max_prod_lines.unwrap_or(limits.max_file_lines);
        let max_test = limits.max_test_lines.unwrap_or(limits.max_file_lines);
        if prod > max_prod {
            diags.push(build_metric_error(MetricErrorSpec {
                rule_id: "GF001",
                message: format!(
                    "file `{}` has {prod} production lines (max {max_prod})",
                    doc.path
                ),
                remediation,
                measured: prod,
                threshold: max_prod,
                loc,
            }));
        }
        if test > max_test {
            diags.push(build_metric_error(MetricErrorSpec {
                rule_id: "GF001",
                message: format!(
                    "file `{}` has {test} test lines in terminal `#[cfg(test)]` block (max {max_test})",
                    doc.path
                ),
                remediation: "SRP: Move large inline `#[cfg(test)]` suites into dedicated integration test modules under `tests/`.",
                measured: test,
                threshold: max_test,
                loc,
            }));
        }
    } else if doc.total_lines > limits.max_file_lines {
        diags.push(build_metric_error(MetricErrorSpec {
            rule_id: "GF001",
            message: format!(
                "file `{}` has {} lines (max {})",
                doc.path, doc.total_lines, limits.max_file_lines
            ),
            remediation,
            measured: doc.total_lines,
            threshold: limits.max_file_lines,
            loc,
        }));
    }
}

fn is_src_directory(dir: &str) -> bool {
    dir == "src" || dir.starts_with("src/") || dir.ends_with("/src") || dir.contains("/src/")
}

fn flat_prefix_stem(fname: &str) -> Option<&str> {
    if matches!(fname, "lib.rs" | "main.rs" | "mod.rs") {
        return None;
    }
    let stem = fname.strip_suffix(".rs")?;
    let (prefix, rest) = stem.split_once('_')?;
    (!prefix.is_empty() && !rest.is_empty()).then_some(prefix)
}

fn group_flat_prefix_files<'a>(
    docs: &'a [UastDocument],
    config: &Config,
) -> BTreeMap<(&'a str, &'a str), Vec<&'a RepoPath>> {
    let mut groups: BTreeMap<(&'a str, &'a str), Vec<&'a RepoPath>> = BTreeMap::new();
    for doc in docs {
        let is_eligible = doc.language == Language::Rust
            && classify_path(&doc.path, &config.domains) == DomainKind::Code
            && !is_test_exempt_path(doc.path.as_str());
        let dir = doc.path.as_str().rsplit_once('/').map_or("", |(d, _)| d);
        if is_eligible
            && is_src_directory(dir)
            && let Some(prefix) = flat_prefix_stem(doc.path.file_name())
        {
            groups.entry((dir, prefix)).or_default().push(&doc.path);
        }
    }
    groups
}

/// Detects flat-prefix sharding (`>= 4` `<stem>_*.rs` siblings in the same `src/` directory, `GF079`).
pub fn check_flat_prefix_sharding(
    docs: &[UastDocument],
    config: &Config,
) -> Validation<(), Diagnostic> {
    let mut diags = Vec::new();
    for ((dir, prefix), mut files) in group_flat_prefix_files(docs, config) {
        if files.len() <= MAX_FLAT_PREFIX_SIBLINGS {
            continue;
        }
        files.sort();
        let Some(&first_path) = files.first() else {
            continue;
        };
        let count = u32::try_from(files.len()).unwrap_or(u32::MAX);
        diags.push(Diagnostic {
            rule_id: String::from("GF079"),
            severity: Severity::Error,
            message: format!(
                "[flat-prefix-sharding] directory `{dir}` contains {count} flat Rust files sharing prefix `{prefix}_*.rs` (max {MAX_FLAT_PREFIX_SIBLINGS})"
            ),
            remediation: format!(
                "Group `{prefix}_*.rs` files into a cohesive submodule `{dir}/{prefix}/mod.rs` instead of flat prefix sharding."
            ),
            measured: count,
            threshold: u32::try_from(MAX_FLAT_PREFIX_SIBLINGS).unwrap_or(3),
            path: first_path.clone(),
            span: Span::FIRST,
        });
    }
    Validation::<(), Diagnostic>::from_errors(diags)
}

//! Pure `#![no_std]` Rust Atomic Design hierarchy, Storybook isolation, and `Cargo.toml`
//! inter-crate DAG `[[boundaries]]` helpers (`GF072`).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use gf_core::{
    BoundaryRule, Config, Diagnostic, DomainKind, FeatureId, Language, ProjectContext, Span,
    UastDocument, classify_path, glob_matches,
};

use crate::checks::{SourceLoc, rule_error};

fn is_storybook_path(raw: &str) -> bool {
    glob_matches("**/storybook/**", raw)
        || glob_matches("storybook/**", raw)
        || raw.ends_with("/storybook.rs")
        || raw == "storybook.rs"
        || glob_matches("**/*.stories.*", raw)
}

fn is_pages_or_templates_in_storybook(raw: &str) -> bool {
    if !(glob_matches("**/storybook/**", raw) || glob_matches("storybook/**", raw)) {
        return false;
    }
    let after_sb = raw
        .split_once("storybook/")
        .map_or("", |(_, rest)| rest)
        .to_ascii_lowercase();
    let fname = after_sb.rsplit('/').next().unwrap_or(&after_sb);
    let stem = fname.rsplit_once('.').map_or(fname, |(s, _)| s);
    after_sb.starts_with("pages/")
        || after_sb.contains("/pages/")
        || after_sb.starts_with("templates/")
        || after_sb.contains("/templates/")
        || matches!(stem, "pages" | "templates")
        || stem.starts_with("pages_")
        || stem.starts_with("templates_")
}

fn import_references_storybook(module_source: &str, resolved_targets: &[String]) -> bool {
    module_source
        .split([':', '/', '.'])
        .any(|seg| seg.trim() == "storybook")
        || resolved_targets.iter().any(|t| is_storybook_path(t))
}

struct AtomicLayerSpec {
    rank: u8,
    exact: &'static str,
    prefix: &'static str,
}

const ATOMIC_LAYERS: [AtomicLayerSpec; 5] = [
    AtomicLayerSpec {
        rank: 0,
        exact: "atoms",
        prefix: "atoms_",
    },
    AtomicLayerSpec {
        rank: 1,
        exact: "molecules",
        prefix: "molecules_",
    },
    AtomicLayerSpec {
        rank: 2,
        exact: "organisms",
        prefix: "organisms_",
    },
    AtomicLayerSpec {
        rank: 3,
        exact: "templates",
        prefix: "templates_",
    },
    AtomicLayerSpec {
        rank: 4,
        exact: "pages",
        prefix: "pages_",
    },
];

fn rust_atomic_layer_rank(path_or_mod: &str) -> Option<(u8, &'static str)> {
    let lower = path_or_mod.to_ascii_lowercase();
    for seg in lower.split(['/', ':', '.']).filter(|s| !s.is_empty()) {
        if let Some(layer) = ATOMIC_LAYERS
            .iter()
            .find(|l| seg == l.exact || seg.starts_with(l.prefix))
        {
            return Some((layer.rank, layer.exact));
        }
    }
    None
}

fn is_folder_atomic_path(raw: &str) -> bool {
    [
        "**/atoms/**",
        "**/molecules/**",
        "**/organisms/**",
        "**/templates/**",
    ]
    .iter()
    .any(|pat| glob_matches(pat, raw))
}

/// Checks `Cargo.toml` production `[dependencies]` against matching `[[boundaries]]` (`GF072`).
pub fn check_cargo_manifest_boundaries(
    doc: &UastDocument,
    matching_rules: &[&BoundaryRule],
    violates: fn(&BoundaryRule, &[String]) -> Option<String>,
    diags: &mut Vec<Diagnostic>,
) {
    let Some(meta) = &doc.toml_manifest else {
        return;
    };
    if meta.is_workspace_root {
        return;
    }
    for (dep_name, span) in &meta.cargo_deps {
        let targets = alloc::vec![
            dep_name.clone(),
            dep_name.replace('-', "_"),
            format!("crates/{dep_name}/Cargo.toml"),
            format!("crates/{dep_name}/src/lib.rs"),
        ];
        for rule in matching_rules {
            if let Some(why) = violates(rule, &targets) {
                diags.push(rule_error(
                    "GF072",
                    format!(
                        "Cargo DAG boundary violation in `{}` depending on `{dep_name}` ({why}): {}",
                        doc.path, rule.reason
                    ),
                    &rule.reason,
                    SourceLoc::new(&doc.path, *span),
                ));
            }
        }
    }
}

fn check_doc_storybook_imports(
    doc: &UastDocument,
    resolve_targets: &dyn Fn(&UastDocument, &gf_core::ImportDecl) -> Vec<String>,
    diags: &mut Vec<Diagnostic>,
) {
    for imp in &doc.imports {
        let targets = resolve_targets(doc, imp);
        if import_references_storybook(&imp.module_source, &targets) {
            diags.push(rule_error(
                "GF072",
                format!(
                    "Storybook boundary violation: production module `{}` must not import `storybook` (`{}`)",
                    doc.path, imp.module_source
                ),
                "Keep `storybook` isolated to story/showcase modules or `#[cfg(test)]`; production code must never depend on `storybook`.",
                SourceLoc::new(&doc.path, imp.span),
            ));
        }
    }
}

fn check_doc_flat_rust_atomic(
    doc: &UastDocument,
    resolve_targets: &dyn Fn(&UastDocument, &gf_core::ImportDecl) -> Vec<String>,
    diags: &mut Vec<Diagnostic>,
) {
    let raw = doc.path.as_str();
    if doc.language != Language::Rust || is_folder_atomic_path(raw) {
        return;
    }
    let Some((from_rank, from_label)) = rust_atomic_layer_rank(raw) else {
        return;
    };
    for imp in &doc.imports {
        let targets = resolve_targets(doc, imp);
        let upward = targets
            .iter()
            .filter_map(|t| rust_atomic_layer_rank(t))
            .find(|(to_rank, _)| *to_rank > from_rank);
        if let Some((_, to_label)) = upward {
            diags.push(rule_error(
                "GF072",
                format!(
                    "Atomic Design violation in Rust `{from_label}` module `{}` importing upward `{to_label}` (`{}`)",
                    doc.path, imp.module_source
                ),
                "Respect unidirectional Atomic Design (`atoms -> molecules -> organisms -> templates -> pages`); never import higher layers.",
                SourceLoc::new(&doc.path, imp.span),
            ));
        }
    }
}

#[derive(Clone, Copy)]
struct AtomicCheckFlags {
    has_storybook: bool,
    ui_active: bool,
}

fn check_single_storybook_and_atomic(
    doc: &UastDocument,
    flags: AtomicCheckFlags,
    resolve_targets: &dyn Fn(&UastDocument, &gf_core::ImportDecl) -> Vec<String>,
    diags: &mut Vec<Diagnostic>,
) {
    if flags.has_storybook && !is_storybook_path(doc.path.as_str()) {
        check_doc_storybook_imports(doc, resolve_targets, diags);
    }
    if flags.ui_active {
        check_doc_flat_rust_atomic(doc, resolve_targets, diags);
    }
}

/// Evaluates Storybook isolation and flat Rust Atomic Design layer ordering (`GF072`).
pub fn check_rust_atomic_and_storybook(
    docs: &[UastDocument],
    ctx: &ProjectContext,
    config: &Config,
    resolve_targets: &dyn Fn(&UastDocument, &gf_core::ImportDecl) -> Vec<String>,
) -> Vec<Diagnostic> {
    let flags = AtomicCheckFlags {
        has_storybook: ctx.features.contains(&FeatureId::Storybook)
            || docs.iter().any(|d| is_storybook_path(d.path.as_str())),
        ui_active: ctx.features.contains(&FeatureId::Ui),
    };
    let mut diags = Vec::new();

    for doc in docs {
        if is_pages_or_templates_in_storybook(doc.path.as_str()) {
            diags.push(rule_error(
                "GF072",
                format!(
                    "Atomic Design inversion: production `pages*`/`templates*` module `{}` must not be placed inside `storybook/`",
                    doc.path
                ),
                "Move production `pages` and `templates` modules out of `storybook/` into the application UI layer.",
                SourceLoc::new(&doc.path, Span::FIRST),
            ));
        }
        if classify_path(&doc.path, &config.domains) == DomainKind::Code {
            check_single_storybook_and_atomic(doc, flags, resolve_targets, &mut diags);
        }
    }
    diags
}

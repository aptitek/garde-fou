//! MD3 tonal color algebra normalization (`M3E-TONAL-PAIRING`) and commutative Panda CSS
//! `cva()` / `sva()` / `defineRecipe()` / `defineSlotRecipe()` `base` deduplication
//! (`PANDA-DUPLICATE-RECIPE-BASE`).

use std::collections::BTreeMap;

use gf_core::{LangRuleFinding, PandaViolation, UastDocument, WebEdgeSummary};
use tree_sitter::Node;

use crate::cst::{node_span, node_text};

#[rustfmt::skip]
const SURFACE_INKS: &[&str] = &[
    "onSurface", "onSurfaceVariant", "primary", "secondary", "tertiary", "error",
];

#[rustfmt::skip]
const MD3_TONAL_PAIRS: &[(&str, &[&str])] = &[
    ("primary", &["onPrimary"]), ("onPrimary", &["primary"]),
    ("primaryContainer", &["onPrimaryContainer"]),
    ("primaryFixed", &["onPrimaryFixed", "onPrimaryFixedVariant"]),
    ("primaryFixedDim", &["onPrimaryFixed", "onPrimaryFixedVariant"]),
    ("secondary", &["onSecondary"]),
    ("secondaryContainer", &["onSecondaryContainer"]),
    ("secondaryFixed", &["onSecondaryFixed", "onSecondaryFixedVariant"]),
    ("secondaryFixedDim", &["onSecondaryFixed", "onSecondaryFixedVariant"]),
    ("tertiary", &["onTertiary"]),
    ("tertiaryContainer", &["onTertiaryContainer"]),
    ("tertiaryFixed", &["onTertiaryFixed", "onTertiaryFixedVariant"]),
    ("tertiaryFixedDim", &["onTertiaryFixed", "onTertiaryFixedVariant"]),
    ("error", &["onError"]),
    ("errorContainer", &["onErrorContainer"]),
    ("inverseSurface", &["inverseOnSurface", "inversePrimary"]),
];

fn kebab_to_camel(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut upper_next = false;
    for ch in raw.chars() {
        if ch == '-' || ch == '_' {
            upper_next = true;
        } else if upper_next {
            out.push(ch.to_ascii_uppercase());
            upper_next = false;
        } else {
            out.push(ch);
        }
    }
    out
}

/// Normalizes a Panda/MD3 color token (`colors.surfaceContainer`, `surface-container`,
/// `var(--colors-on-primary)`) into its canonical camelCase MD3 role name.
pub(super) fn normalize_md3_role(raw: &str) -> String {
    let trimmed = raw.trim().trim_matches(['"', '\'']);
    let inner = trimmed
        .strip_prefix("var(")
        .and_then(|s| s.strip_suffix(')'))
        .map_or(trimmed, |s| s.split(',').next().unwrap_or(s).trim());
    let stripped = inner
        .trim_start_matches("--colors-")
        .trim_start_matches("--color-")
        .trim_start_matches("--md-sys-color-");
    let leaf = stripped.rsplit('.').next().unwrap_or(stripped);
    if leaf.contains('-') || leaf.contains('_') {
        kebab_to_camel(leaf)
    } else {
        String::from(leaf)
    }
}

/// Returns allowed `on*` / ink MD3 roles for a normalized surface/container role.
pub(super) fn expected_md3_inks_for_role(role: &str) -> Option<&'static [&'static str]> {
    if role.starts_with("surface") {
        return Some(SURFACE_INKS);
    }
    MD3_TONAL_PAIRS
        .iter()
        .find_map(|&(surf, inks)| (surf == role).then_some(inks))
}

fn normalize_scalar_expr(raw: &str) -> String {
    raw.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn canonicalize_object(obj: Node<'_>, source: &str) -> (String, usize) {
    let mut entries: Vec<(String, String)> = Vec::new();
    let mut prop_count = 0_usize;
    let mut cursor = obj.walk();
    for ch in obj.named_children(&mut cursor) {
        if ch.kind() == "pair"
            && let (Some(k_node), Some(v_node)) = (
                ch.child_by_field_name("key"),
                ch.child_by_field_name("value"),
            )
        {
            let key = String::from(node_text(k_node, source).trim().trim_matches(['"', '\'']));
            if v_node.kind() == "object" {
                let (nested, sub_count) = canonicalize_object(v_node, source);
                prop_count += sub_count;
                entries.push((key, nested));
            } else {
                prop_count += 1;
                entries.push((key, normalize_scalar_expr(node_text(v_node, source))));
            }
        } else {
            prop_count += 1;
            entries.push((
                String::from("~"),
                normalize_scalar_expr(node_text(ch, source)),
            ));
        }
    }
    entries.sort();
    let body: Vec<String> = entries
        .into_iter()
        .map(|(k, v)| format!("{k}:{v}"))
        .collect();
    (format!("{{{}}}", body.join(";")), prop_count)
}

fn find_base_object<'a>(recipe_obj: Node<'a>, source: &str) -> Option<Node<'a>> {
    let mut cursor = recipe_obj.walk();
    for ch in recipe_obj.named_children(&mut cursor) {
        if ch.kind() == "pair"
            && let (Some(k_node), Some(v_node)) = (
                ch.child_by_field_name("key"),
                ch.child_by_field_name("value"),
            )
            && node_text(k_node, source).trim().trim_matches(['"', '\'']) == "base"
            && v_node.kind() == "object"
        {
            return Some(v_node);
        }
    }
    None
}

fn walk_recipe_bases(
    node: Node<'_>,
    source: &str,
    seen: &mut BTreeMap<String, u32>,
    doc: &mut UastDocument,
) {
    if node.kind() == "call_expression"
        && let Some(func) = node.child_by_field_name("function")
        && matches!(
            node_text(func, source).trim(),
            "cva" | "sva" | "defineRecipe" | "defineSlotRecipe"
        )
        && let Some(arg0) = node
            .child_by_field_name("arguments")
            .and_then(|a| a.named_child(0))
        && arg0.kind() == "object"
        && let Some(base_obj) = find_base_object(arg0, source)
    {
        let (canonical, prop_count) = canonicalize_object(base_obj, source);
        if prop_count >= 3 {
            let span = node_span(base_obj);
            if let Some(&first_line) = seen.get(&canonical) {
                doc.lang_rule_findings.push(LangRuleFinding::new(
                    PandaViolation::DuplicateRecipeBase,
                    span,
                    format!(
                        "Panda recipe `base` block duplicates the `base` block at line {first_line} (commutative key-order match)"
                    ),
                ));
            } else {
                seen.insert(canonical.clone(), span.start_line());
            }
            doc.web_edge
                .get_or_insert_with(WebEdgeSummary::default)
                .panda_recipe_bases
                .push((canonical, span));
        }
    }
    let mut cursor = node.walk();
    for ch in node.children(&mut cursor) {
        walk_recipe_bases(ch, source, seen, doc);
    }
}

/// Extracts and deduplicates Panda CSS recipe `base` blocks commutatively (`PANDA-DUPLICATE-RECIPE-BASE`).
pub(super) fn extract_panda_recipe_bases(root: Node<'_>, source: &str, doc: &mut UastDocument) {
    let mut seen = BTreeMap::new();
    walk_recipe_bases(root, source, &mut seen, doc);
}

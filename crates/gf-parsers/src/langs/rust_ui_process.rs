//! Rust AST analyzers for UI raw color leaks (`FORME-RUST-TOKEN-LEAK`) and runtime
//! subprocess invocations (`RUST-FORBIDDEN-SUBPROCESS` & `EffectSightingKind::ProcessCommand`).

use gf_core::{
    EffectSightingKind, LangRuleFinding, RustViolation, StyleLeakFinding, StyleLeakKind,
    UastDocument,
};
use tree_sitter::Node;

use super::rust_effects::{has_preceding_cfg_test_attr, push_effect};
use crate::cst::{node_span, node_text};

const RAW_COLOR_CONSTRUCTORS: &[&str] = &[
    "Color32::from_rgb",
    "Color32::from_rgba_unmultiplied",
    "Color32::from_rgba_premultiplied",
    "Color32::from_gray",
    "Color32::from_hex",
    "Color::Rgb",
    "Color::from_rgb",
    "Color::srgb",
    "Color::srgba",
    "Color::rgb",
    "Color::rgba",
];

const UI_COLOR_KEYWORDS: &[&str] = &[
    "color",
    "fill",
    "stroke",
    "background",
    "style",
    "tint",
    "bg",
    "fg",
];

fn inspect_command_bin_arg(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let Some(args) = node.child_by_field_name("arguments") else {
        return;
    };
    let mut ac = args.walk();
    let Some(first) = args.named_children(&mut ac).next() else {
        return;
    };
    if first.kind() != "string_literal" {
        return;
    }
    let bin = node_text(first, source).trim().trim_matches('"');
    let leaf = bin.rsplit(['/', '\\']).next().unwrap_or(bin);
    if matches!(leaf, "curl" | "wget") {
        doc.lang_rule_findings.push(LangRuleFinding::new(
            RustViolation::ForbiddenSubprocess,
            node_span(node),
            format!("forbidden runtime subprocess `Command::new(\"{bin}\")`"),
        ));
    }
}

fn inspect_call_node(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let Some(func) = node.child_by_field_name("function") else {
        return;
    };
    let clean: String = node_text(func, source)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let span = node_span(node);
    if RAW_COLOR_CONSTRUCTORS
        .iter()
        .any(|pat| clean == *pat || clean.ends_with(&format!("::{pat}")))
    {
        doc.style_leaks.push(StyleLeakFinding {
            kind: StyleLeakKind::RawColorLiteral,
            detail: format!("[FORME-RUST-TOKEN-LEAK] raw color constructor `{clean}`"),
            span,
        });
    }
    if clean == "Command::new" || clean.ends_with("::Command::new") {
        push_effect(doc, EffectSightingKind::ProcessCommand, &clean, span);
        inspect_command_bin_arg(node, source, doc);
    }
}

fn is_hex_color_literal(s: &str) -> bool {
    let inner = s.trim().trim_matches('"');
    let Some(hex) = inner.strip_prefix('#') else {
        return false;
    };
    matches!(hex.len(), 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

fn is_ui_color_context(node: Node<'_>, source: &str) -> bool {
    let mut cur = node.parent();
    for _ in 0..4 {
        let Some(p) = cur else { break };
        if p.kind() == "attribute_item" {
            return true;
        }
        if matches!(p.kind(), "call_expression" | "field_initializer") {
            let txt = node_text(p, source).to_ascii_lowercase();
            if UI_COLOR_KEYWORDS.iter().any(|kw| txt.contains(kw)) {
                return true;
            }
        }
        cur = p.parent();
    }
    false
}

fn inspect_use_command(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    if has_preceding_cfg_test_attr(node, source) {
        return;
    }
    let Some(arg) = node.child_by_field_name("argument") else {
        return;
    };
    let compact: String = node_text(arg, source)
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    if compact.contains("process::Command") {
        push_effect(
            doc,
            EffectSightingKind::ProcessCommand,
            &compact,
            node_span(node),
        );
    }
}

fn inspect_struct_color(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let Some(name) = node.child_by_field_name("name") else {
        return;
    };
    let n = node_text(name, source).trim();
    if n == "wgpu::Color" || n.ends_with("::wgpu::Color") {
        doc.style_leaks.push(StyleLeakFinding {
            kind: StyleLeakKind::RawColorLiteral,
            detail: String::from("[FORME-RUST-TOKEN-LEAK] raw `wgpu::Color` struct literal"),
            span: node_span(node),
        });
    }
}

fn inspect_hex_literal(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let raw = node_text(node, source);
    if is_hex_color_literal(raw) && is_ui_color_context(node, source) {
        doc.style_leaks.push(StyleLeakFinding {
            kind: StyleLeakKind::RawColorLiteral,
            detail: format!("[FORME-RUST-TOKEN-LEAK] raw hex color literal {raw}"),
            span: node_span(node),
        });
    }
}

/// Inspects a Rust CST node for raw UI color constructors/literals and runtime `Command` usage.
pub fn inspect_rust_ui_and_process(
    node: Node<'_>,
    source: &str,
    in_cfg_test: bool,
    doc: &mut UastDocument,
) {
    if in_cfg_test {
        return;
    }
    match node.kind() {
        "call_expression" => inspect_call_node(node, source, doc),
        "use_declaration" => inspect_use_command(node, source, doc),
        "struct_expression" => inspect_struct_color(node, source, doc),
        "string_literal" => inspect_hex_literal(node, source, doc),
        _ => {}
    }
}

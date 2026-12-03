//! TypeScript / JavaScript style-leak (`GF060`), inline-asset (`GF064`), and `t(...)` (`GF062`)
//! AST extraction.

use gf_core::{StyleLeakFinding, StyleLeakKind, UastDocument, is_asset_extension};
use tree_sitter::Node;

use crate::cst::{node_span, node_text};

const CSS_UNITS: &[&str] = &["px", "rem", "em", "vh", "vw", "vmin", "vmax"];

fn is_hex_color_token(tok: &str) -> bool {
    let Some(hex) = tok.strip_prefix('#') else {
        return false;
    };
    matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
}

#[rustfmt::skip]
fn contains_css_color_fn(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    ["rgb(", "rgba(", "hsl(", "hsla(", "oklch(", "oklab("].iter().any(|pfx| {
        lower.match_indices(pfx).any(|(i, _)| {
            i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || matches!(bytes[i - 1], b'_' | b'-'))
        })
    })
}

#[rustfmt::skip]
fn looks_like_glsl_shader(lower: &str) -> bool {
    ["gl_fragcolor", "gl_position", "precision mediump", "precision highp", "vec2(", "vec3(", "vec4("]
        .iter()
        .any(|kw| lower.contains(kw))
}

pub(super) fn contains_raw_color(val: &str) -> bool {
    let lower = val.to_ascii_lowercase();
    if looks_like_glsl_shader(&lower) {
        return false;
    }
    if contains_css_color_fn(&lower) {
        return true;
    }
    if lower.contains("http://") || lower.contains("https://") {
        return false;
    }
    val.split(|c: char| c.is_whitespace() || matches!(c, ',' | ';' | ':' | '(' | ')'))
        .any(is_hex_color_token)
}

pub(super) fn is_standalone_css_unit(val: &str) -> bool {
    let trimmed = val.trim();
    for &unit in CSS_UNITS {
        if let Some(num) = trimmed.strip_suffix(unit)
            && !num.is_empty()
            && num
                .chars()
                .all(|c| c.is_ascii_digit() || c == '.' || c == '-')
            && num.chars().any(|c| c.is_ascii_digit())
        {
            return true;
        }
    }
    false
}

fn maybe_extract_asset_ref(unquoted: &str) -> Option<String> {
    let trimmed = unquoted.trim();
    if trimmed.is_empty()
        || trimmed.contains("://")
        || trimmed.starts_with("data:")
        || trimmed.contains(' ')
    {
        return None;
    }
    let clean = trimmed.split(['?', '#']).next().unwrap_or(trimmed);
    let (stem, ext) = clean.rsplit_once('.')?;
    (!stem.is_empty() && !stem.ends_with('/') && is_asset_extension(ext))
        .then(|| String::from(clean))
}

pub(super) fn unquote_literal(raw: &str) -> Option<&str> {
    let bytes = raw.as_bytes();
    if bytes.len() >= 2
        && matches!(bytes[0], b'"' | b'\'' | b'`')
        && bytes[bytes.len() - 1] == bytes[0]
    {
        raw.get(1..raw.len() - 1)
    } else {
        None
    }
}

fn is_translation_call(callee_text: &str) -> bool {
    let member = callee_text
        .rsplit_once('.')
        .map_or(callee_text, |(_, prop)| prop);
    member == "t" || member == "translate"
}

fn is_runtime_css_in_js_call(node: Node<'_>, callee: &str, doc: &UastDocument) -> bool {
    if callee.starts_with("styled.")
        || callee.starts_with("styled(")
        || callee == "createGlobalStyle"
    {
        return true;
    }
    if callee != "css" {
        return false;
    }
    let has_runtime_import = doc.imports.iter().any(|i| {
        i.module_source == "styled-components"
            || i.module_source.starts_with("@emotion/")
            || i.module_source.starts_with("@stitches/")
            || i.module_source == "goober"
    });
    if has_runtime_import {
        return true;
    }
    let first_arg = node.child_by_field_name("arguments").and_then(|a| {
        if a.kind() == "template_string" {
            Some(a)
        } else {
            a.named_child(0)
        }
    });
    first_arg.is_none_or(|arg| arg.kind() != "object")
}

fn handle_call_expr(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let Some(func) = node.child_by_field_name("function") else {
        return;
    };
    let callee = node_text(func, source).trim();
    if is_runtime_css_in_js_call(node, callee, doc) {
        doc.style_leaks.push(StyleLeakFinding {
            kind: StyleLeakKind::CssInJs,
            detail: format!("CSS-in-JS call `{callee}`"),
            span: node_span(node),
        });
        return;
    }
    if !is_translation_call(callee) {
        return;
    }
    let Some(first_arg) = node
        .child_by_field_name("arguments")
        .and_then(|a| a.named_child(0))
    else {
        return;
    };
    if let Some(key) = unquote_literal(node_text(first_arg, source))
        && !key.is_empty()
    {
        doc.translation_keys_used.insert(String::from(key));
    }
}

fn is_runtime_css_in_js_specifier(spec: &str) -> bool {
    spec == "styled-components"
        || spec.starts_with("@emotion/")
        || spec.starts_with("@stitches/")
        || spec == "goober"
}

fn handle_import_string(val: &str, span: gf_core::Span, doc: &mut UastDocument) {
    if is_runtime_css_in_js_specifier(val) {
        doc.style_leaks.push(StyleLeakFinding {
            kind: StyleLeakKind::CssInJs,
            detail: format!("runtime CSS-in-JS import `{val}`"),
            span,
        });
    } else if let Some(asset) = maybe_extract_asset_ref(val) {
        doc.asset_refs.insert(asset);
    }
}

#[rustfmt::skip]
fn is_exempt_web_api_unit_prop(node: Node<'_>, source: &str) -> bool {
    let Some(pair) = node.parent().filter(|p| p.kind() == "pair") else { return false };
    pair.child_by_field_name("key")
        .is_some_and(|k| node_text(k, source).trim().trim_matches(['"', '\'']) == "rootMargin")
}

fn handle_string_node(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let Some(val) = unquote_literal(node_text(node, source)) else {
        return;
    };
    let span = node_span(node);
    if node
        .parent()
        .is_some_and(|p| p.kind() == "import_statement")
    {
        handle_import_string(val, span, doc);
        return;
    }
    if val.trim_start().starts_with("data:") {
        doc.style_leaks.push(StyleLeakFinding {
            kind: StyleLeakKind::DataUri,
            detail: String::from("inline `data:` URI in code"),
            span,
        });
    } else if let Some(asset) = maybe_extract_asset_ref(val) {
        doc.asset_refs.insert(asset);
    } else if contains_raw_color(val) {
        doc.style_leaks.push(StyleLeakFinding {
            kind: StyleLeakKind::RawColorLiteral,
            detail: format!("raw color literal `{val}`"),
            span,
        });
    } else if is_standalone_css_unit(val) && !is_exempt_web_api_unit_prop(node, source) {
        doc.style_leaks.push(StyleLeakFinding {
            kind: StyleLeakKind::RawCssUnit,
            detail: format!("hardcoded CSS unit `{val}`"),
            span,
        });
    }
}

/// Extracts CSS-in-JS leaks, raw colors/units, `t("...")` keys, and asset refs from TS/JS ASTs.
pub fn extract_ts_style_and_i18n(root: Node<'_>, source: &str, doc: &mut UastDocument) {
    walk_style_i18n(root, source, doc);
}

fn walk_style_i18n(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    match node.kind() {
        "call_expression" => handle_call_expr(node, source, doc),
        "assignment_expression" => {
            if let Some(lhs) = node.child_by_field_name("left") {
                let text = node_text(lhs, source);
                let tail_style = text.rsplit_once('.').is_some_and(|(_, p)| p == "style");
                if text.contains(".style.") || tail_style {
                    doc.style_leaks.push(StyleLeakFinding {
                        kind: StyleLeakKind::CssInJs,
                        detail: format!("imperative DOM style mutation `{text}`"),
                        span: node_span(node),
                    });
                }
            }
        }
        "string" | "template_string" => handle_string_node(node, source, doc),
        _ => {}
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_style_i18n(child, source, doc);
    }
}

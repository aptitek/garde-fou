//! Rust AST anti-evasion analyzers:
//! - `RUST-TEXTUAL-NUMERIC-CAST`: blocks `format!(...).parse::<Num>()` and `.to_string().parse::<Num>()`
//! - `RUST-DEBUG-FORMAT-SERIALIZATION`: blocks `format!("{x:?}")` outside diagnostics, errors, and tests.

use gf_core::{LangRuleFinding, RustViolation, UastDocument};
use tree_sitter::Node;

use crate::cst::{field_name_string, node_span, node_text};

const PRIMITIVE_NUM_TYPES: &[&str] = &[
    "f32", "f64", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128",
    "isize",
];

const EXEMPT_DEBUG_MACROS: &[&str] = &[
    "trace",
    "debug",
    "info",
    "warn",
    "error",
    "eprintln",
    "eprint",
    "panic",
    "bail",
    "anyhow",
    "format_err",
];

fn is_primitive_numeric_turbofish(generic_fn: Node<'_>, source: &str) -> bool {
    let Some(type_args) = generic_fn.child_by_field_name("type_arguments") else {
        return false;
    };
    let mut cursor = type_args.walk();
    type_args.named_children(&mut cursor).any(|arg| {
        let ty = node_text(arg, source).trim();
        PRIMITIVE_NUM_TYPES.contains(&ty)
    })
}

fn unwrap_trim_receiver<'a>(mut node: Node<'a>, source: &str) -> Node<'a> {
    for _ in 0..4 {
        if node.kind() == "call_expression"
            && let Some(func) = node.child_by_field_name("function")
            && func.kind() == "field_expression"
            && matches!(
                field_name_string(func, "field", "", source).as_str(),
                "trim" | "trim_start" | "trim_end" | "as_str"
            )
            && let Some(val) = func.child_by_field_name("value")
        {
            node = val;
            continue;
        }
        break;
    }
    node
}

fn is_string_alloc_receiver(node: Node<'_>, source: &str) -> Option<&'static str> {
    let inner = unwrap_trim_receiver(node, source);
    match inner.kind() {
        "macro_invocation" => {
            let mac = inner.child_by_field_name("macro")?;
            let raw = node_text(mac, source).trim();
            let short = raw.rsplit("::").next().unwrap_or(raw);
            (short == "format").then_some("format!(...).parse::<Num>()")
        }
        "call_expression" => {
            let func = inner.child_by_field_name("function")?;
            if func.kind() == "field_expression"
                && field_name_string(func, "field", "", source) == "to_string"
            {
                Some(".to_string().parse::<Num>()")
            } else {
                None
            }
        }
        _ => None,
    }
}

fn inspect_textual_numeric_cast(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let Some(func) = node.child_by_field_name("function") else {
        return;
    };
    if func.kind() != "generic_function" || !is_primitive_numeric_turbofish(func, source) {
        return;
    }
    let Some(inner_fn) = func.child_by_field_name("function") else {
        return;
    };
    if inner_fn.kind() != "field_expression"
        || field_name_string(inner_fn, "field", "", source) != "parse"
    {
        return;
    }
    let Some(recv) = inner_fn.child_by_field_name("value") else {
        return;
    };
    if let Some(pattern) = is_string_alloc_receiver(recv, source) {
        doc.lang_rule_findings.push(LangRuleFinding::new(
            RustViolation::TextualNumericCast,
            node_span(node),
            format!("textual numeric conversion via `{pattern}` allocates a `String` to cast"),
        ));
    }
}

fn placeholder_has_debug_spec(spec: &str) -> bool {
    spec.split_once(':')
        .is_some_and(|(_, fmt_flags)| fmt_flags.contains('?'))
}

fn fmt_literal_uses_debug(raw_lit: &str) -> bool {
    let body = raw_lit.trim_matches('"');
    let bytes = body.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'{' {
            i += 1;
            continue;
        }
        if bytes.get(i + 1) == Some(&b'{') {
            i += 2;
            continue;
        }
        let Some(end) = body[i + 1..].find('}') else {
            return false;
        };
        if placeholder_has_debug_spec(&body[i + 1..i + 1 + end]) {
            return true;
        }
        i += end + 2;
    }
    false
}

fn is_exempt_macro_name(raw: &str) -> bool {
    let short = raw.rsplit("::").next().unwrap_or(raw);
    raw.starts_with("tracing::")
        || raw.starts_with("log::")
        || short.starts_with("assert")
        || short.starts_with("debug_assert")
        || short.starts_with("prop_assert")
        || EXEMPT_DEBUG_MACROS.contains(&short)
}

fn is_exempt_debug_ancestor(node: Node<'_>, source: &str) -> bool {
    let mut cur = node.parent();
    while let Some(p) = cur {
        let exempt = match p.kind() {
            "attribute_item" => node_text(p, source).contains("error("),
            "macro_invocation" => p
                .child_by_field_name("macro")
                .is_some_and(|m| is_exempt_macro_name(node_text(m, source).trim())),
            "call_expression" => p.child_by_field_name("function").is_some_and(|f| {
                let ft = node_text(f, source).trim();
                ft == "Err" || ft.ends_with("::Err")
            }),
            _ => false,
        };
        if exempt {
            return true;
        }
        cur = p.parent();
    }
    false
}

fn inspect_debug_format_macro(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let Some(mac) = node.child_by_field_name("macro") else {
        return;
    };
    let raw = node_text(mac, source).trim();
    let short = raw.rsplit("::").next().unwrap_or(raw);
    if short != "format" || is_exempt_debug_ancestor(node, source) {
        return;
    }
    let mut cursor = node.walk();
    let Some(tt) = node
        .children(&mut cursor)
        .find(|c| c.kind() == "token_tree")
    else {
        return;
    };
    let mut tc = tt.walk();
    let Some(first_str) = tt
        .named_children(&mut tc)
        .find(|c| matches!(c.kind(), "string_literal" | "raw_string_literal"))
    else {
        return;
    };
    if fmt_literal_uses_debug(node_text(first_str, source)) {
        doc.lang_rule_findings.push(LangRuleFinding::new(
            RustViolation::DebugFormatSerialization,
            node_span(node),
            String::from("`format!` Debug formatting specifier used in production code"),
        ));
    }
}

/// Inspects a Rust CST node for textual numeric casts and production Debug formatting.
pub fn inspect_rust_casts_and_debug(
    node: Node<'_>,
    source: &str,
    in_cfg_test: bool,
    doc: &mut UastDocument,
) {
    if in_cfg_test {
        return;
    }
    match node.kind() {
        "call_expression" => inspect_textual_numeric_cast(node, source, doc),
        "macro_invocation" => inspect_debug_format_macro(node, source, doc),
        _ => {}
    }
}

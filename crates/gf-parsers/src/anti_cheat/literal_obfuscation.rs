//! CST detector for `anti-literal-obfuscation` (`GF070`) across Rust, JS/TS, and Python.

use gf_core::{Language, LiteralObfuscationFinding, UastDocument};
use tree_sitter::Node;

use crate::cst::{node_span, node_text};

fn unquote_rust_raw_str(raw: &str) -> Option<&str> {
    let rest = raw.strip_prefix('r')?;
    let hashes = rest.bytes().take_while(|&b| b == b'#').count();
    let after = rest.get(hashes..)?.strip_prefix('"')?;
    let body_len = after.len().checked_sub(hashes.saturating_add(1))?;
    let (body, suffix) = (after.get(..body_len)?, after.get(body_len..)?);
    (suffix.starts_with('"') && suffix[1..].bytes().all(|b| b == b'#')).then_some(body)
}

fn strip_quotes(s: &str) -> Option<&str> {
    s.strip_prefix('"')
        .and_then(|v| v.strip_suffix('"'))
        .or_else(|| s.strip_prefix('\'').and_then(|v| v.strip_suffix('\'')))
}

fn unquote_literal_node<'a>(node: Node<'_>, source: &'a str) -> Option<&'a str> {
    let raw = node_text(node, source).trim();
    match node.kind() {
        "string" | "string_literal" => strip_quotes(raw).or_else(|| {
            raw.strip_prefix(['r', 'R', 'u', 'U'])
                .and_then(strip_quotes)
        }),
        "char_literal" => raw.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')),
        "raw_string_literal" => unquote_rust_raw_str(raw),
        "template_string" if !raw.contains("${") => {
            raw.strip_prefix('`').and_then(|s| s.strip_suffix('`'))
        }
        _ => None,
    }
}

fn is_empty_string_lit(node: Node<'_>, source: &str) -> bool {
    unquote_literal_node(node, source).is_some_and(str::is_empty)
}

fn is_short_literal(node: Node<'_>, source: &str) -> bool {
    unquote_literal_node(node, source).is_some_and(|s| (1..=2).contains(&s.chars().count()))
}

fn count_short_literals(container: Node<'_>, source: &str) -> usize {
    let mut cursor = container.walk();
    container
        .named_children(&mut cursor)
        .filter(|&ch| is_short_literal(ch, source))
        .count()
}

fn single_named_child(node: Node<'_>) -> Option<Node<'_>> {
    let mut cursor = node.walk();
    let mut iter = node.named_children(&mut cursor);
    let first = iter.next()?;
    iter.next().is_none().then_some(first)
}

fn push_obfuscation(doc: &mut UastDocument, pattern: String, node: Node<'_>) {
    doc.literal_obfuscations.push(LiteralObfuscationFinding {
        pattern,
        span: node_span(node),
    });
}

fn inspect_js_ts_call(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let (Some(func), Some(args)) = (
        node.child_by_field_name("function"),
        node.child_by_field_name("arguments"),
    ) else {
        return;
    };
    if func.kind() != "member_expression" {
        return;
    }
    let Some(obj) = func.child_by_field_name("object") else {
        return;
    };
    let prop = func
        .child_by_field_name("property")
        .map_or("", |p| node_text(p, source).trim());

    if prop == "join"
        && obj.kind() == "array"
        && single_named_child(args).is_some_and(|a| is_empty_string_lit(a, source))
        && count_short_literals(obj, source) >= 3
    {
        push_obfuscation(doc, String::from("[...].join(\"\")"), node);
    } else if prop == "fromCharCode"
        && node_text(obj, source).trim() == "String"
        && is_numeric_only_char_codes(args, source)
    {
        push_obfuscation(doc, String::from("String.fromCharCode(...)"), node);
    }
}

fn is_numeric_only_char_codes(args: Node<'_>, source: &str) -> bool {
    let mut cursor = args.walk();
    let (mut count, mut all_printable) = (0_usize, true);
    for ch in args.named_children(&mut cursor) {
        if ch.kind() != "number" {
            return false;
        }
        let Ok(code) = node_text(ch, source).trim().parse::<u32>() else {
            return false;
        };
        if !(32..=126).contains(&code) {
            all_printable = false;
        }
        count = count.saturating_add(1);
    }
    count >= 3 || (count >= 2 && all_printable)
}

fn inspect_python_call(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let (Some(func), Some(args)) = (
        node.child_by_field_name("function"),
        node.child_by_field_name("arguments"),
    ) else {
        return;
    };
    let is_empty_join = func.kind() == "attribute"
        && func
            .child_by_field_name("object")
            .is_some_and(|o| is_empty_string_lit(o, source))
        && func
            .child_by_field_name("attribute")
            .is_some_and(|a| node_text(a, source).trim() == "join");
    if is_empty_join
        && let Some(seq) = single_named_child(args)
        && matches!(seq.kind(), "list" | "tuple")
        && count_short_literals(seq, source) >= 3
    {
        push_obfuscation(doc, String::from("\"\".join([...])"), node);
    }
}

fn inspect_rust_concat_macro(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let Some(mac) = node.child_by_field_name("macro") else {
        return;
    };
    let short_name = node_text(mac, source)
        .trim()
        .rsplit("::")
        .next()
        .unwrap_or("");
    if short_name != "concat" {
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
    let mut short_count = 0_usize;
    let mut combined = String::new();
    for ch in tt.children(&mut tc).filter(Node::is_named) {
        let Some(val) = unquote_literal_node(ch, source) else {
            return;
        };
        if (1..=2).contains(&val.chars().count()) {
            short_count = short_count.saturating_add(1);
        }
        combined.push_str(val);
    }
    if short_count >= 3 && combined.contains(['.', '/', '\\']) {
        push_obfuscation(doc, format!("concat!(...) -> \"{combined}\""), node);
    }
}

fn inspect_rust_array_join(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    let (Some(func), Some(args)) = (
        node.child_by_field_name("function"),
        node.child_by_field_name("arguments"),
    ) else {
        return;
    };
    if func.kind() != "field_expression" {
        return;
    }
    let Some(val) = func
        .child_by_field_name("value")
        .filter(|v| v.kind() == "array_expression")
    else {
        return;
    };
    let field = func
        .child_by_field_name("field")
        .map_or("", |f| node_text(f, source).trim());
    let is_empty_join =
        field == "join" && single_named_child(args).is_some_and(|a| is_empty_string_lit(a, source));
    let is_concat = field == "concat" && args.named_child_count() == 0;
    if (is_empty_join || is_concat) && count_short_literals(val, source) >= 3 {
        push_obfuscation(doc, format!("[...].{field}(...)"), node);
    }
}

fn walk_obfuscation(node: Node<'_>, source: &str, doc: &mut UastDocument) {
    match doc.language {
        Language::TypeScript | Language::Tsx | Language::JavaScript | Language::Jsx
            if node.kind() == "call_expression" =>
        {
            inspect_js_ts_call(node, source, doc);
        }
        Language::Python if node.kind() == "call" => inspect_python_call(node, source, doc),
        Language::Rust => match node.kind() {
            "macro_invocation" => inspect_rust_concat_macro(node, source, doc),
            "call_expression" => inspect_rust_array_join(node, source, doc),
            _ => {}
        },
        _ => {}
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        walk_obfuscation(child, source, doc);
    }
}

/// Extracts AST literal obfuscation bypass attempts (`GF070`) for Rust, JS/TS, and Python.
pub fn extract_literal_obfuscations(root: Node<'_>, source: &str, doc: &mut UastDocument) {
    if matches!(
        doc.language,
        Language::Rust
            | Language::TypeScript
            | Language::Tsx
            | Language::JavaScript
            | Language::Jsx
            | Language::Python
    ) {
        walk_obfuscation(root, source, doc);
    }
}

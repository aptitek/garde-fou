//! Rust `#[test]` / `#[tokio::test]` domain-call presence analyzer (`GF076`).
//!
//! Detects alibi/tautological tests that never invoke any domain function, constructor,
//! validator, or transformation method (e.g. `assert_eq!(std::mem::size_of::<u32>(), 4)`,
//! constant arithmetic, or `let s = Foo { a: 1 }; assert_eq!(s.a, 1);`).

use tree_sitter::Node;

use crate::cst::node_text;

const TRIVIA_CALL_PATHS: &[&str] = &[
    "size_of",
    "align_of",
    "size_of_val",
    "align_of_val",
    "type_name",
    "type_name_of_val",
    "mem::size_of",
    "mem::align_of",
    "mem::size_of_val",
    "mem::align_of_val",
    "any::type_name",
    "String::from",
    "String::new",
    "Vec::new",
    "Vec::with_capacity",
    "BTreeSet::new",
    "BTreeMap::new",
    "HashSet::new",
    "HashMap::new",
    "Box::new",
    "Arc::new",
    "Rc::new",
    "Path::new",
    "PathBuf::from",
    "Some",
    "Ok",
    "Err",
];

const TRIVIA_MACROS: &[&str] = &[
    "vec",
    "format",
    "println",
    "print",
    "eprintln",
    "eprint",
    "dbg",
    "cfg",
    "line",
    "file",
    "column",
    "stringify",
    "concat",
    "include_str",
    "env",
];

fn strip_turbofish(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    let mut depth = 0_u32;
    while let Some(ch) = rest.chars().next() {
        if depth == 0 && rest.starts_with("::<") {
            rest = &rest[3..];
            depth = 1;
            continue;
        }
        rest = &rest[ch.len_utf8()..];
        if depth > 0 {
            depth = match ch {
                '<' => depth.saturating_add(1),
                '>' => depth.saturating_sub(1),
                _ => depth,
            };
        } else if !ch.is_whitespace() {
            out.push(ch);
        }
    }
    out
}

fn is_trivia_callee_path(path: &str) -> bool {
    let clean = strip_turbofish(path);
    let trimmed = clean.trim_start_matches("::");
    if trimmed.is_empty()
        || trimmed.starts_with("std::mem::")
        || trimmed.starts_with("core::mem::")
        || trimmed.starts_with("std::any::")
        || trimmed.starts_with("core::any::")
    {
        return true;
    }
    TRIVIA_CALL_PATHS
        .iter()
        .any(|t| trimmed == *t || trimmed.ends_with(&format!("::{t}")))
}

fn is_literal_receiver(node: Node<'_>) -> bool {
    matches!(
        node.kind(),
        "string_literal"
            | "raw_string_literal"
            | "integer_literal"
            | "float_literal"
            | "boolean_literal"
            | "char_literal"
    )
}

fn is_domain_call_node(call_node: Node<'_>, source: &str) -> bool {
    let Some(callee) = call_node.child_by_field_name("function") else {
        return false;
    };
    let raw = node_text(callee, source).trim();
    if callee.kind() == "field_expression" {
        let method = callee
            .child_by_field_name("field")
            .map_or("", |f| node_text(f, source).trim());
        if method.starts_with("assert") {
            return false;
        }
        let recv_is_lit = callee
            .child_by_field_name("value")
            .is_some_and(is_literal_receiver);
        if recv_is_lit && matches!(method, "to_string" | "to_owned" | "into" | "clone") {
            return false;
        }
        return !method.is_empty();
    }
    !is_trivia_callee_path(raw)
}

const fn skip_quoted_string(bytes: &[u8], start: usize) -> usize {
    let mut i = start + 1;
    while i < bytes.len() {
        if bytes[i] == b'\\' {
            i += 2;
        } else if bytes[i] == b'"' {
            return i + 1;
        } else {
            i += 1;
        }
    }
    bytes.len()
}

fn token_expr_has_domain_call(expr: &str) -> bool {
    let bytes = expr.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = skip_quoted_string(bytes, i);
            continue;
        }
        if bytes[i] == b'(' {
            let call_head = extract_callee_before_paren(expr[..i].trim_end());
            if !call_head.is_empty() && !is_trivia_callee_path(&call_head) {
                return true;
            }
        }
        i += 1;
    }
    false
}

fn extract_callee_before_paren(prefix: &str) -> String {
    let stripped = strip_trailing_turbofish(prefix);
    let start = stripped
        .rfind(|c: char| !c.is_ascii_alphanumeric() && !matches!(c, '_' | ':' | '.'))
        .map_or(0, |idx| idx + 1);
    let candidate = stripped.get(start..).unwrap_or("").trim();
    if let Some((_, method)) = candidate.rsplit_once('.') {
        if matches!(method, "to_string" | "to_owned" | "into" | "clone")
            && candidate.starts_with('"')
        {
            return String::new();
        }
        return String::from(method);
    }
    String::from(candidate)
}

fn strip_trailing_turbofish(s: &str) -> &str {
    let trimmed = s.trim_end();
    if !trimmed.ends_with('>') {
        return trimmed;
    }
    let mut depth = 0_u32;
    for (idx, ch) in trimmed.char_indices().rev() {
        if ch == '>' {
            depth = depth.saturating_add(1);
        } else if ch == '<' {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return trimmed[..idx].trim_end().trim_end_matches("::");
            }
        }
    }
    trimmed
}

fn is_assert_macro_short(short: &str) -> bool {
    short == "assert"
        || short.starts_with("assert_")
        || short.starts_with("debug_assert")
        || short.starts_with("prop_assert")
}

fn macro_has_domain_call(body: Node<'_>, source: &str) -> Option<bool> {
    let mac = body.child_by_field_name("macro")?;
    let raw = node_text(mac, source).trim();
    let short = raw.rsplit("::").next().unwrap_or(raw);
    if is_assert_macro_short(short) {
        let found = node_text(body, source)
            .split_once('!')
            .is_some_and(|(_, tail)| token_expr_has_domain_call(tail));
        return Some(found);
    }
    (!TRIVIA_MACROS.contains(&short)).then_some(true)
}

/// Returns `true` if `body` invokes at least one non-trivial domain function, method, or macro.
#[must_use]
pub fn rust_test_body_has_domain_call(body: Node<'_>, source: &str) -> bool {
    if body.kind() == "call_expression" && is_domain_call_node(body, source) {
        return true;
    }
    if body.kind() == "macro_invocation"
        && let Some(found) = macro_has_domain_call(body, source)
    {
        return found;
    }
    let mut cursor = body.walk();
    body.children(&mut cursor)
        .any(|ch| rust_test_body_has_domain_call(ch, source))
}

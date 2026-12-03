//! React Error Boundary production stack-trace hygiene (`REACT-ERROR-BOUNDARY-STACK-LEAK`).

use gf_core::{LangRuleFinding, ReactViolation};
use tree_sitter::Node;

use crate::cst::{node_span, node_text};

fn is_dev_guard_expr(text: &str) -> bool {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    compact.contains("import.meta.env.DEV")
        || compact.contains("import.meta.env.MODE!=='production'")
        || compact.contains("import.meta.env.MODE!==\"production\"")
        || compact.contains("import.meta.env.MODE==='development'")
        || compact.contains("import.meta.env.MODE===\"development\"")
        || compact.contains("NODE_ENV!=='production'")
        || compact.contains("NODE_ENV!==\"production\"")
        || compact.contains("NODE_ENV==='development'")
        || compact.contains("NODE_ENV===\"development\"")
        || compact.contains("__DEV__")
}

fn is_guarded_by_dev_check(mut node: Node<'_>, source: &str) -> bool {
    while let Some(parent) = node.parent() {
        match parent.kind() {
            "if_statement" | "ternary_expression" => {
                if let Some(cond) = parent.child_by_field_name("condition")
                    && is_dev_guard_expr(node_text(cond, source))
                {
                    return true;
                }
            }
            "binary_expression" => {
                let op = parent
                    .child_by_field_name("operator")
                    .map_or("", |o| node_text(o, source).trim());
                if op == "&&"
                    && let Some(lhs) = parent.child_by_field_name("left")
                    && is_dev_guard_expr(node_text(lhs, source))
                {
                    return true;
                }
            }
            _ => {}
        }
        node = parent;
    }
    false
}

fn is_error_stack_member(node: Node<'_>, source: &str) -> bool {
    if node.kind() != "member_expression" {
        return false;
    }
    let Some(prop) = node.child_by_field_name("property") else {
        return false;
    };
    if node_text(prop, source).trim() != "stack" {
        return false;
    }
    let Some(obj) = node.child_by_field_name("object") else {
        return false;
    };
    let obj_lower = node_text(obj, source).trim().to_ascii_lowercase();
    let leaf = obj_lower.rsplit('.').next().unwrap_or(&obj_lower);
    matches!(leaf, "error" | "err") || leaf.ends_with("error")
}

fn walk_jsx_error_stacks(
    node: Node<'_>,
    in_jsx_expr: bool,
    source: &str,
    out: &mut Vec<LangRuleFinding>,
) {
    let now_in_jsx = in_jsx_expr || node.kind() == "jsx_expression";
    if now_in_jsx && is_error_stack_member(node, source) && !is_guarded_by_dev_check(node, source) {
        let expr_txt = node_text(node, source).trim();
        out.push(LangRuleFinding::new(
            ReactViolation::ErrorBoundaryStackLeak,
            node_span(node),
            format!(
                "unguarded `{expr_txt}` rendered in JSX leaks production stack traces; guard with `import.meta.env.DEV` or `NODE_ENV !== 'production'`"
            ),
        ));
        return;
    }
    let mut cursor = node.walk();
    for ch in node.children(&mut cursor) {
        walk_jsx_error_stacks(ch, now_in_jsx, source, out);
    }
}

/// Audits TSX/JSX trees for unguarded `error.stack` rendering (`REACT-ERROR-BOUNDARY-STACK-LEAK`).
pub(super) fn extract_error_boundary_hygiene(
    root: Node<'_>,
    source: &str,
    out: &mut Vec<LangRuleFinding>,
) {
    walk_jsx_error_stacks(root, false, source, out);
}

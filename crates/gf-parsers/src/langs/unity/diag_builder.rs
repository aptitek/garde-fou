//! Leaf diagnostic-push helper shared across `langs/unity/*` without cyclic `mod.rs` imports.

use gf_core::diagnostic::Span;
use gf_core::lang_rule_violation::LangRuleViolation;
use gf_core::tool_ingest::LangRuleFinding;

pub fn push_lang_finding<V: Into<LangRuleViolation>>(
    out: &mut Vec<LangRuleFinding>,
    violation: V,
    line: usize,
    msg: String,
) {
    let ln = u32::try_from(line).unwrap_or(1).max(1);
    if let Ok(span) = Span::new(ln, ln) {
        out.push(LangRuleFinding {
            violation: violation.into(),
            span,
            message: msg,
        });
    }
}

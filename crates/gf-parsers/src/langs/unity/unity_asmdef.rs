//! Unity `.asmdef` JSON parser and hygiene checks (`UNITY-ASMDEF-HYGIENE`).

use gf_core::diagnostic::Span;
use gf_core::tool_ingest::LangRuleFinding;
use gf_core::unity_summary::UnityAsmdefSummary;
use gf_core::unity_violations::UnityViolation;
use serde_json::Value;

fn extract_string_array(obj: &serde_json::Map<String, Value>, key: &str) -> Vec<String> {
    obj.get(key)
        .and_then(Value::as_array)
        .map_or_default(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(String::from)
                .collect()
        })
}

/// Parses a Unity `.asmdef` JSON file and returns `(summary, local_hygiene_findings)`.
#[must_use]
pub fn parse_asmdef_json(source: &str) -> Option<(UnityAsmdefSummary, Vec<LangRuleFinding>)> {
    let val = serde_json::from_str::<Value>(source).ok()?;
    let obj = val.as_object()?;
    let name = obj
        .get("name")
        .and_then(Value::as_str)
        .map_or_default(String::from);
    let root_namespace = obj
        .get("rootNamespace")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(String::from);
    let references = extract_string_array(obj, "references");
    let include_platforms = extract_string_array(obj, "includePlatforms");

    let allow_unsafe = obj
        .get("allowUnsafeCode")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut findings = Vec::new();
    if root_namespace.is_none()
        && !name.is_empty()
        && let Ok(span) = Span::new(1, 1)
    {
        findings.push(LangRuleFinding {
            violation: UnityViolation::AsmdefHygiene.into(),
            span,
            message: format!("Assembly `{name}` is missing a non-empty `rootNamespace`"),
        });
    }
    if allow_unsafe && let Ok(span) = Span::new(1, 1) {
        findings.push(LangRuleFinding {
            violation: UnityViolation::AsmdefHygiene.into(),
            span,
            message: format!(
                "Assembly `{name}` enables `allowUnsafeCode: true` (forbidden in modular/VRC packages)"
            ),
        });
    }

    Some((
        UnityAsmdefSummary {
            name,
            root_namespace,
            references,
            include_platforms,
        },
        findings,
    ))
}

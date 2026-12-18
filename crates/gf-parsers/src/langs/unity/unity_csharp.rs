//! Unity C# static analyzer (`UNT0001`, `UNT0002`, `UNT0007`/`UNT0008`, hot-loop allocations,
//! `new MonoBehaviour()`, and unguarded `using UnityEditor;` detection).

use std::collections::BTreeSet;

use gf_core::tool_ingest::LangRuleFinding;
use gf_core::unity_violations::UnityViolation;

use super::diag_builder::push_lang_finding;

#[rustfmt::skip]
const UNITY_OBJECT_TYPES: &[&str] = &[
    "GameObject", "Transform", "RectTransform", "Component", "MonoBehaviour",
    "UdonSharpBehaviour", "ScriptableObject", "Behaviour", "Collider", "Rigidbody",
    "Renderer", "Camera", "Light", "Material", "Texture", "Texture2D",
    "AudioClip", "AudioSource", "Animator", "Canvas", "Object",
];
const HOT_LOOP_METHODS: &[&str] = &["Update", "FixedUpdate", "LateUpdate", "OnGUI"];
#[rustfmt::skip]
const EXPENSIVE_CALLS: &[&str] = &[
    "GetComponent", "GetComponents", "GameObject.Find", "FindWithTag",
    "FindGameObjectsWithTag", "FindObjectOfType", "FindObjectsOfType",
    "FindObjectsByType", "FindFirstObjectByType", "FindAnyObjectByType", "Resources.Load",
];
const ANIMATOR_STR_SETTERS: &[&str] = &[
    ".SetBool(\"",
    ".SetFloat(\"",
    ".SetInteger(\"",
    ".SetTrigger(\"",
];

/// Output of analyzing a C# source file for Unity-specific diagnostics and metadata.
#[derive(Clone, Debug, Default)]
pub struct UnityCsharpReport {
    /// Tier 1 Unity C# findings (`GF080`).
    pub findings: Vec<LangRuleFinding>,
    /// `true` when `using UnityEditor;` appears outside `#if UNITY_EDITOR`.
    pub has_unguarded_unity_editor_using: bool,
    /// `true` when the file declares a `MonoBehaviour`, `ScriptableObject`, or `UdonSharpBehaviour`.
    pub is_unity_behaviour_script: bool,
}

fn extract_ident_after(trimmed: &str, ty: &str) -> Option<String> {
    let needle = format!("{ty} ");
    let idx = trimmed.find(&needle)?;
    let after = trimmed[idx + needle.len()..].trim_start();
    let ident: String = after
        .chars()
        .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    (!ident.is_empty() && ident != "new").then_some(ident)
}

fn collect_unity_object_vars(source: &str) -> BTreeSet<String> {
    let mut vars = BTreeSet::new();
    for line in source.lines() {
        let trimmed = line.trim();
        for &ty in UNITY_OBJECT_TYPES {
            if let Some(ident) = extract_ident_after(trimmed, ty) {
                vars.insert(ident);
            }
        }
    }
    vars
}

fn check_null_coalescing(
    line: &str,
    line_no: usize,
    vars: &BTreeSet<String>,
    out: &mut Vec<LangRuleFinding>,
) {
    if !(line.contains("?.") || line.contains("??")) {
        return;
    }
    for var in vars {
        if line.contains(&format!("{var}?.")) || line.contains(&format!("{var} ??")) {
            push_lang_finding(
                out,
                UnityViolation::NullCoalescingOnObject,
                line_no,
                format!(
                    "`?.`/`??` on `UnityEngine.Object` variable `{var}` bypasses destroyed-object null check"
                ),
            );
            return;
        }
    }
}

fn check_hot_loop_line(line: &str, line_no: usize, out: &mut Vec<LangRuleFinding>) {
    let has_call_syntax = line.contains('(') || line.contains('<');
    if has_call_syntax && let Some(&call) = EXPENSIVE_CALLS.iter().find(|&&c| line.contains(c)) {
        push_lang_finding(
            out,
            UnityViolation::ExpensiveCallInHotLoop,
            line_no,
            format!("Expensive `{call}` call inside hot Unity lifecycle loop"),
        );
        return;
    }
    let has_anim = (line.contains("Animator") || line.contains("animator"))
        && ANIMATOR_STR_SETTERS.iter().any(|&s| line.contains(s));
    if has_anim {
        push_lang_finding(
            out,
            UnityViolation::ExpensiveCallInHotLoop,
            line_no,
            String::from("String-keyed Animator setter in hot loop; cache `Animator.StringToHash`"),
        );
    }
}

fn check_general_unity_line(line: &str, line_no: usize, out: &mut Vec<LangRuleFinding>) {
    if (line.contains(".tag ==") || line.contains(".tag !=")) && line.contains('"') {
        push_lang_finding(
            out,
            UnityViolation::TagStringEquality,
            line_no,
            String::from("Use `.CompareTag(\"...\")` instead of allocating `.tag == \"...\"`"),
        );
    }
    for base in ["new MonoBehaviour(", "new ScriptableObject("] {
        if line.contains(base) {
            push_lang_finding(
                out,
                UnityViolation::NewMonoBehaviour,
                line_no,
                format!("Direct `{base})` construction is invalid in Unity"),
            );
        }
    }
}

fn is_hot_loop_header(trimmed: &str) -> Option<&'static str> {
    if !trimmed.contains("void ") {
        return None;
    }
    HOT_LOOP_METHODS
        .iter()
        .copied()
        .find(|m| trimmed.contains(&format!("void {m}(")))
}

fn detect_empty_messages(lines: &[&str], out: &mut Vec<LangRuleFinding>) {
    for (idx, raw) in lines.iter().enumerate() {
        let trimmed = raw.trim();
        let Some(method) = is_hot_loop_header(trimmed) else {
            continue;
        };
        let next = lines.get(idx + 1).map_or("", |l| l.trim());
        let next2 = lines.get(idx + 2).map_or("", |l| l.trim());
        let is_empty = trimmed.contains("{}")
            || trimmed.contains("{ }")
            || (trimmed.ends_with('{') && next == "}")
            || (next == "{" && next2 == "}");
        if is_empty {
            push_lang_finding(
                out,
                UnityViolation::EmptyMessage,
                idx + 1,
                format!(
                    "Empty Unity lifecycle callback `{method}()` incurs per-frame interop overhead"
                ),
            );
        }
    }
}

#[derive(Default)]
struct ScanState {
    editor_guard_depth: u32,
    hot_loop_depth: i32,
    pending_hot_loop: bool,
}

impl ScanState {
    fn track_editor_and_behaviour(&mut self, trimmed: &str, report: &mut UnityCsharpReport) {
        if trimmed.contains(": MonoBehaviour")
            || trimmed.contains(": ScriptableObject")
            || trimmed.contains(": UdonSharpBehaviour")
        {
            report.is_unity_behaviour_script = true;
        }
        if trimmed.starts_with("#if") && trimmed.contains("UNITY_EDITOR") {
            self.editor_guard_depth = self.editor_guard_depth.saturating_add(1);
        } else if trimmed.starts_with("#endif") {
            self.editor_guard_depth = self.editor_guard_depth.saturating_sub(1);
        }
        if trimmed.starts_with("using UnityEditor") && self.editor_guard_depth == 0 {
            report.has_unguarded_unity_editor_using = true;
        }
    }

    fn step(&mut self, trimmed: &str, line_no: usize, report: &mut UnityCsharpReport) {
        self.track_editor_and_behaviour(trimmed, report);
        if is_hot_loop_header(trimmed).is_some() {
            self.pending_hot_loop = true;
        }
        let opens = i32::try_from(trimmed.bytes().filter(|&b| b == b'{').count()).unwrap_or(0);
        let closes = i32::try_from(trimmed.bytes().filter(|&b| b == b'}').count()).unwrap_or(0);
        if self.pending_hot_loop && opens > 0 {
            self.hot_loop_depth = opens - closes;
            self.pending_hot_loop = false;
        } else if self.hot_loop_depth > 0 {
            check_hot_loop_line(trimmed, line_no, &mut report.findings);
            self.hot_loop_depth = (self.hot_loop_depth + opens - closes).max(0);
        }
    }
}

/// Analyzes C# source for Unity-specific rules (`UNT0001`, `UNT0002`, `UNT0007`/`UNT0008`, hot loops).
#[must_use]
pub fn analyze_unity_csharp(source: &str) -> UnityCsharpReport {
    let mut report = UnityCsharpReport::default();
    let lines: Vec<&str> = source.lines().collect();
    let unity_vars = collect_unity_object_vars(source);
    detect_empty_messages(&lines, &mut report.findings);

    let mut state = ScanState::default();
    for (idx, raw) in lines.iter().enumerate() {
        let trimmed = raw.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        check_null_coalescing(trimmed, idx + 1, &unity_vars, &mut report.findings);
        check_general_unity_line(trimmed, idx + 1, &mut report.findings);
        state.step(trimmed, idx + 1, &mut report);
    }
    report
}

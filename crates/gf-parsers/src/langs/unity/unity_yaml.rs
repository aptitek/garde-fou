//! Unity YAML asset (`.unity`, `.prefab`, `.controller`) static safety analyzer (`GF080`).

use gf_core::path::RepoPath;
use gf_core::tool_ingest::LangRuleFinding;
use gf_core::unity_violations::{UnityViolation, VrChatViolation};

use super::diag_builder::push_lang_finding;

fn check_missing_scripts(source: &str, out: &mut Vec<LangRuleFinding>) {
    let mut in_monobehaviour = false;
    for (idx, raw) in source.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed.starts_with("--- !u!") {
            in_monobehaviour = false;
            continue;
        }
        if trimmed == "MonoBehaviour:" {
            in_monobehaviour = true;
            continue;
        }
        if in_monobehaviour && trimmed.starts_with("m_Script:") && trimmed.contains("fileID: 0") {
            push_lang_finding(
                out,
                UnityViolation::YamlMissingScript,
                idx + 1,
                String::from(
                    "Unity YAML `MonoBehaviour` has a missing script reference (`m_Script: {fileID: 0}`)",
                ),
            );
            in_monobehaviour = false;
        }
    }
}

fn check_controller_write_defaults(source: &str, out: &mut Vec<LangRuleFinding>) {
    let mut saw_zero: Option<usize> = None;
    let mut saw_one: Option<usize> = None;
    for (idx, raw) in source.lines().enumerate() {
        let trimmed = raw.trim();
        if let Some(val) = trimmed.strip_prefix("m_WriteDefaultValues:") {
            match val.trim() {
                "0" if saw_zero.is_none() => saw_zero = Some(idx + 1),
                "1" if saw_one.is_none() => saw_one = Some(idx + 1),
                _ => {}
            }
        }
    }
    if let (Some(z), Some(o)) = (saw_zero, saw_one) {
        let line = z.max(o);
        push_lang_finding(
            out,
            VrChatViolation::MixedWriteDefaults,
            line,
            String::from(
                "Animator `.controller` mixes `m_WriteDefaultValues: 0` and `1` across states",
            ),
        );
    }
}

/// Analyzes Unity YAML scenes, prefabs, and animator controllers for missing scripts and mixed Write Defaults.
#[must_use]
pub fn analyze_unity_yaml(path: &RepoPath, source: &str) -> Vec<LangRuleFinding> {
    let mut out = Vec::new();
    let ext = path.extension().unwrap_or("");
    if ext.eq_ignore_ascii_case("unity") || ext.eq_ignore_ascii_case("prefab") {
        check_missing_scripts(source, &mut out);
    } else if ext.eq_ignore_ascii_case("controller") {
        check_controller_write_defaults(source, &mut out);
    }
    out
}

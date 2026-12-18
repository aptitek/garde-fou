//! `VRChat` SDK3 & `UdonSharp` static constraint analyzer (`UDON-*` under `GF080`).

use gf_core::path::RepoPath;
use gf_core::tool_ingest::LangRuleFinding;
use gf_core::unity_violations::VrChatViolation;

use super::diag_builder::push_lang_finding;

struct UdonClassDecl {
    line: usize,
    name: String,
    is_abstract: bool,
}

fn extract_udon_class(source: &str) -> Option<UdonClassDecl> {
    for (idx, raw) in source.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed.starts_with("//") || !trimmed.contains("UdonSharpBehaviour") {
            continue;
        }
        let Some(cls_idx) = trimmed.find("class ") else {
            continue;
        };
        let is_abstract = trimmed.contains("abstract class ");
        let after = trimmed[cls_idx + 6..].trim_start();
        let name: String = after
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if !name.is_empty() {
            return Some(UdonClassDecl {
                line: idx + 1,
                name,
                is_abstract,
            });
        }
    }
    None
}

fn check_forbidden_udon_line(trimmed: &str, line_no: usize, out: &mut Vec<LangRuleFinding>) {
    let patterns: &[(&str, &str)] = &[
        (
            "using System.Linq;",
            "`using System.Linq;` is unsupported by UdonSharp",
        ),
        ("async ", "`async`/`await` is unsupported by the Udon VM"),
        ("await ", "`async`/`await` is unsupported by the Udon VM"),
        (
            "List<",
            "Generic `List<T>` is unsupported in UdonSharp; use `T[]` or `DataList`",
        ),
        (
            "Dictionary<",
            "Generic `Dictionary<K,V>` is unsupported in UdonSharp; use `DataDictionary`",
        ),
        (
            "HashSet<",
            "Generic `HashSet<T>` is unsupported in UdonSharp; use `DataDictionary`",
        ),
    ];
    for &(needle, msg) in patterns {
        if trimmed.contains(needle) {
            push_lang_finding(
                out,
                VrChatViolation::ForbiddenCsharpConstruct,
                line_no,
                String::from(msg),
            );
            return;
        }
    }
    let starts_try = trimmed == "try"
        || trimmed.starts_with("try ")
        || trimmed.starts_with("try{")
        || trimmed.starts_with("catch")
        || trimmed.starts_with("finally")
        || trimmed.starts_with("throw ");
    if starts_try {
        push_lang_finding(
            out,
            VrChatViolation::ForbiddenCsharpConstruct,
            line_no,
            String::from(
                "Exception handling (`try`/`catch`/`finally`/`throw`) is unsupported by UdonSharp",
            ),
        );
    }
}

fn scan_udon_body(source: &str, out: &mut Vec<LangRuleFinding>) {
    let mut editor_only_depth: u32 = 0;
    for (idx, raw) in source.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed.starts_with("//") {
            continue;
        }
        if trimmed.starts_with("#if") && trimmed.contains("!COMPILER_UDONSHARP") {
            editor_only_depth = editor_only_depth.saturating_add(1);
        } else if trimmed.starts_with("#endif") {
            editor_only_depth = editor_only_depth.saturating_sub(1);
        } else if editor_only_depth == 0 {
            check_forbidden_udon_line(trimmed, idx + 1, out);
        }
    }
}

fn check_synced_serialization(source: &str, class_line: usize, out: &mut Vec<LangRuleFinding>) {
    if !source.contains("[UdonSynced") {
        return;
    }
    let is_manual = source.contains("BehaviourSyncMode.Manual");
    let has_request = source.contains("RequestSerialization(");
    let has_owner =
        source.contains("Networking.IsOwner(") || source.contains("Networking.SetOwner(");

    if is_manual && !has_request {
        push_lang_finding(
            out,
            VrChatViolation::SyncedWithoutSerializationOrOwner,
            class_line,
            String::from(
                "Manual-sync `UdonSharpBehaviour` declares `[UdonSynced]` without calling `RequestSerialization()`",
            ),
        );
    } else if !has_owner {
        push_lang_finding(
            out,
            VrChatViolation::SyncedWithoutSerializationOrOwner,
            class_line,
            String::from(
                "`UdonSharpBehaviour` declares `[UdonSynced]` without `Networking.IsOwner`/`Networking.SetOwner` ownership guard",
            ),
        );
    }
}

/// Analyzes a C# file for `UdonSharp` compiler & `VRChat` SDK3 networking invariants.
#[must_use]
pub fn analyze_udonsharp(path: &RepoPath, source: &str) -> Vec<LangRuleFinding> {
    let Some(decl) = extract_udon_class(source) else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    if let Some(stem) = path.file_name().strip_suffix(".cs")
        && stem != decl.name
    {
        push_lang_finding(
            &mut findings,
            VrChatViolation::ClassFileMismatch,
            decl.line,
            format!(
                "UdonSharp class `{}` must match filename `{stem}.cs`",
                decl.name
            ),
        );
    }
    if !decl.is_abstract && !source.contains("[UdonBehaviourSyncMode(") {
        push_lang_finding(
            &mut findings,
            VrChatViolation::MissingSyncMode,
            decl.line,
            format!(
                "Concrete UdonSharp class `{}` is missing `[UdonBehaviourSyncMode(...)]`",
                decl.name
            ),
        );
    }
    scan_udon_body(source, &mut findings);
    check_synced_serialization(source, decl.line, &mut findings);
    findings
}

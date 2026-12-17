//! Pure `#![no_std]` Unity `.meta` bijection and GUID uniqueness workspace checks.

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use gf_core::unity_violations::UnityViolation;
use gf_core::{Diagnostic, FrameworkId, ProjectContext, RepoPath, Severity, Span, UastDocument};

fn push_meta_diag(out: &mut Vec<Diagnostic>, path: &RepoPath, msg: String, remediation: &str) {
    if let Ok(span) = Span::new(1, 1) {
        out.push(Diagnostic {
            rule_id: String::from("GF080"),
            severity: Severity::Error,
            path: path.clone(),
            span,
            message: msg,
            measured: 1,
            threshold: 0,
            remediation: String::from(remediation),
        });
    }
}

fn is_unity_ignored_segment(seg: &str) -> bool {
    seg.starts_with('.')
        || seg.ends_with('~')
        || seg.eq_ignore_ascii_case("cvs")
        || seg
            .rsplit_once('.')
            .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("tmp"))
}

fn is_unity_meta_tracked(path: &RepoPath, is_package_root: bool) -> bool {
    let raw = path.as_str();
    let base = raw.strip_suffix(".meta").unwrap_or(raw);
    let is_root_gov = matches!(
        base,
        "garde-fou.toml"
            | "garde.lock"
            | "AGENTS.md"
            | "README.md"
            | "LICENSE"
            | "CHANGELOG.md"
            | "lefthook.yml"
            | ".lefthook.yml"
            | "Taskfile.yml"
            | "mise.toml"
    );
    let in_scope = raw.starts_with("Assets/")
        || raw.starts_with("Packages/")
        || (is_package_root && !is_root_gov);
    let is_pkg_manifest = raw.starts_with("Packages/manifest.json")
        || raw.starts_with("Packages/vpm-manifest.json")
        || raw.starts_with("Packages/packages-lock.json");
    in_scope && !is_pkg_manifest && !raw.split('/').any(is_unity_ignored_segment)
}

fn collect_folder_paths(all_paths: &BTreeSet<&str>) -> BTreeSet<String> {
    let mut folders = BTreeSet::new();
    for p in all_paths {
        let mut cur = *p;
        while let Some((parent, _)) = cur.rsplit_once('/') {
            folders.insert(String::from(parent));
            cur = parent;
        }
    }
    folders
}

#[derive(Clone, Copy)]
struct KnownPaths<'a> {
    files: &'a BTreeSet<&'a str>,
    folders: &'a BTreeSet<String>,
}

fn check_meta_guid(
    doc: &UastDocument,
    seen_guids: &mut BTreeMap<String, RepoPath>,
    out: &mut Vec<Diagnostic>,
) {
    let guid = doc
        .unity
        .as_ref()
        .and_then(|u| u.meta.as_ref())
        .and_then(|m| m.guid.as_ref());
    let v = UnityViolation::DuplicateOrInvalidGuid;
    match guid {
        None => push_meta_diag(
            out,
            &doc.path,
            format!(
                "[{}] `.meta` file lacks a valid 32-hex lowercase `guid`",
                v.code()
            ),
            v.remediation(),
        ),
        Some(g) => {
            if let Some(prev) = seen_guids.insert(g.clone(), doc.path.clone()) {
                push_meta_diag(
                    out,
                    &doc.path,
                    format!(
                        "[{}] duplicate Unity GUID `{g}` collides with `{}`",
                        v.code(),
                        prev.as_str()
                    ),
                    v.remediation(),
                );
            }
        }
    }
}

fn check_single_meta(
    doc: &UastDocument,
    target: &str,
    known: KnownPaths<'_>,
    seen_guids: &mut BTreeMap<String, RepoPath>,
) -> Vec<Diagnostic> {
    let mut out = Vec::new();
    if !known.files.contains(target) && !known.folders.contains(target) {
        let v = UnityViolation::OrphanMeta;
        push_meta_diag(
            &mut out,
            &doc.path,
            format!(
                "[{}] orphan `.meta` file has no matching `{target}`",
                v.code()
            ),
            v.remediation(),
        );
    }
    check_meta_guid(doc, seen_guids, &mut out);
    out
}

fn check_meta_bijection(docs: &[UastDocument], is_package_root: bool, out: &mut Vec<Diagnostic>) {
    let all_paths: BTreeSet<&str> = docs.iter().map(|d| d.path.as_str()).collect();
    let folder_paths = collect_folder_paths(&all_paths);
    let known = KnownPaths {
        files: &all_paths,
        folders: &folder_paths,
    };
    let mut seen_guids = BTreeMap::new();
    for doc in docs {
        let raw = doc.path.as_str();
        if !is_unity_meta_tracked(&doc.path, is_package_root) {
            continue;
        }
        if let Some(target) = raw.strip_suffix(".meta") {
            out.extend(check_single_meta(doc, target, known, &mut seen_guids));
        } else {
            let expected = format!("{raw}.meta");
            if !all_paths.contains(expected.as_str()) {
                let v = UnityViolation::MissingMeta;
                push_meta_diag(
                    out,
                    &doc.path,
                    format!("[{}] missing companion `{expected}`", v.code()),
                    v.remediation(),
                );
            }
        }
    }
}

/// Evaluates Unity `.meta` bijection, GUID uniqueness, `.asmdef` cycles, and Editor leaks.
pub fn check_meta_and_asmdef(
    docs: &[UastDocument],
    ctx: &ProjectContext,
    out: &mut Vec<Diagnostic>,
) {
    let has_unity = ctx.frameworks.contains(&FrameworkId::Unity)
        || ctx.frameworks.contains(&FrameworkId::UnityPackage)
        || ctx.frameworks.contains(&FrameworkId::VrChat);
    let has_any_meta = docs.iter().any(|d| {
        d.path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("meta"))
    });
    if has_unity || has_any_meta {
        let is_pkg = ctx.frameworks.contains(&FrameworkId::UnityPackage)
            && !docs.iter().any(|d| d.path.as_str().starts_with("Assets/"));
        check_meta_bijection(docs, is_pkg, out);
        crate::unity_asmdef_checks::check_asmdef_and_editor_leaks(docs, out);
    }
}

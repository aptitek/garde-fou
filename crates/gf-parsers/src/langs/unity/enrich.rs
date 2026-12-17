//! Post-dispatch Unity, `VRChat`, `ShaderLab`/HLSL, and 3D Asset enrichment hook for `UastDocument`.

use gf_core::unity_summary::UnityDocumentSummary;
use gf_core::{Language, RepoPath, UastDocument};

use super::{
    analyze_shader_source, analyze_udonsharp, analyze_unity_csharp, analyze_unity_yaml,
    check_3d_backup_path, check_visual_manifest_json, parse_asmdef_json, parse_gitattributes_lfs,
    parse_unity_manifest_json, parse_unity_meta, parse_vpm_manifest_json,
};

fn ensure_summary(doc: &mut UastDocument) -> &mut UnityDocumentSummary {
    doc.unity.get_or_insert_with(UnityDocumentSummary::default)
}

fn enrich_csharp(path: &RepoPath, source: &str, doc: &mut UastDocument) {
    let report = analyze_unity_csharp(source);
    let udon_findings = analyze_udonsharp(path, source);
    let has_any_unity = report.is_unity_behaviour_script
        || report.has_unguarded_unity_editor_using
        || !report.findings.is_empty()
        || !udon_findings.is_empty();
    if has_any_unity {
        let summary = ensure_summary(doc);
        summary.has_unguarded_unity_editor_using = report.has_unguarded_unity_editor_using;
        summary.is_unity_behaviour_script = report.is_unity_behaviour_script;
        doc.lang_rule_findings.extend(report.findings);
        doc.lang_rule_findings.extend(udon_findings);
    }
}

fn enrich_manifest_or_gitattributes(path: &RepoPath, source: &str, doc: &mut UastDocument) {
    let file_name = path.file_name();
    if file_name.eq_ignore_ascii_case(".gitattributes") {
        let lfs = parse_gitattributes_lfs(source);
        if !lfs.is_empty() {
            ensure_summary(doc).lfs_tracked_exts = lfs;
        }
        return;
    }
    let manifest = if file_name.eq_ignore_ascii_case("vpm-manifest.json") {
        parse_vpm_manifest_json(source)
    } else if path.as_str() == "Packages/manifest.json"
        || path.as_str().ends_with("/Packages/manifest.json")
    {
        parse_unity_manifest_json(source, false)
    } else if file_name.eq_ignore_ascii_case("package.json") {
        parse_unity_manifest_json(source, true)
    } else {
        None
    };
    if let Some(m) = manifest {
        ensure_summary(doc).manifest = Some(m);
    }
}

/// Enriches `doc` with Unity `.meta`, `.asmdef`, UPM/VPM manifests, `ShaderLab`, `UdonSharp`, and 3D hygiene.
pub fn enrich_unity_and_3d(lang: Language, path: &RepoPath, source: &str, doc: &mut UastDocument) {
    if let Some(backup) = check_3d_backup_path(path) {
        doc.lang_rule_findings.push(backup);
    }
    if let Some(manifest_err) = check_visual_manifest_json(path, source) {
        doc.lang_rule_findings.push(manifest_err);
    }
    if lang == Language::UnityYaml {
        doc.lang_rule_findings
            .extend(analyze_unity_yaml(path, source));
        return;
    }
    if lang == Language::ShaderLab {
        let (summary, findings) = analyze_shader_source(source);
        ensure_summary(doc).shader = Some(summary);
        doc.lang_rule_findings.extend(findings);
        return;
    }
    if lang == Language::CSharp {
        enrich_csharp(path, source, doc);
        return;
    }
    let ext = path.extension().unwrap_or("");
    if ext.eq_ignore_ascii_case("meta") {
        ensure_summary(doc).meta = Some(parse_unity_meta(source));
    } else if ext.eq_ignore_ascii_case("asmdef")
        && let Some((summary, findings)) = parse_asmdef_json(source)
    {
        ensure_summary(doc).asmdef = Some(summary);
        doc.lang_rule_findings.extend(findings);
    } else {
        enrich_manifest_or_gitattributes(path, source, doc);
    }
}

//! Direct `gf-rules` unit tests for Unity `.meta`, `.asmdef`, `ShaderLab` VR, 3D LFS,
//! VPM/UPM manifest checks, and `Language::Unknown` line-cap exemption.

use std::collections::{BTreeMap, BTreeSet};

use gf_core::unity_summary::{
    ShaderFileSummary, ShaderStereoState, UnityAsmdefSummary, UnityDocumentSummary,
    UnityManifestSummary, UnityMetaEntry,
};
use gf_core::{Config, FrameworkId, Language, ProjectContext, RepoPath, UastDocument};
use gf_rules::{evaluate_document_validated, evaluate_workspace_sorted};

fn doc_with_unity(
    path: &str,
    lang: Language,
    unity: UnityDocumentSummary,
) -> Result<UastDocument, Box<dyn std::error::Error>> {
    let mut d = UastDocument::new(RepoPath::new(path)?, lang, 10, 10)?;
    d.unity = Some(unity);
    Ok(d)
}

#[test]
fn unknown_language_serialized_unity_asset_skips_gf001_line_cap()
-> Result<(), Box<dyn std::error::Error>> {
    let d = UastDocument::new(
        RepoPath::new("Assets/Mat.mat")?,
        Language::Unknown,
        600,
        600,
    )?;
    let diags = match evaluate_document_validated(&d, &Config::strict_defaults()) {
        gf_core::Validation::Valid(()) => Vec::new(),
        gf_core::Validation::Invalid(e) => e,
    };
    assert!(!diags.iter().any(|x| x.rule_id == "GF001"));

    let rs = UastDocument::new(RepoPath::new("src/big.rs")?, Language::Rust, 600, 600)?;
    let rs_diags = match evaluate_document_validated(&rs, &Config::strict_defaults()) {
        gf_core::Validation::Valid(()) => Vec::new(),
        gf_core::Validation::Invalid(e) => e,
    };
    assert!(rs_diags.iter().any(|x| x.rule_id == "GF001"));
    Ok(())
}

fn asm_summary(name: &str, dep: &str) -> UnityDocumentSummary {
    UnityDocumentSummary {
        asmdef: Some(UnityAsmdefSummary {
            name: String::from(name),
            root_namespace: Some(String::from(name)),
            references: vec![String::from(dep)],
            include_platforms: Vec::new(),
        }),
        ..Default::default()
    }
}

fn meta_summary(g: &str) -> UnityDocumentSummary {
    UnityDocumentSummary {
        meta: Some(UnityMetaEntry {
            guid: Some(String::from(g)),
            is_folder: false,
        }),
        ..Default::default()
    }
}

#[test]
fn asmdef_cycles_editor_leaks_and_meta_bijection_are_enforced()
-> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = ProjectContext::default();
    ctx.frameworks.insert(FrameworkId::Unity);
    let leak = UnityDocumentSummary {
        has_unguarded_unity_editor_using: true,
        ..Default::default()
    };
    let docs = vec![
        doc_with_unity("Assets/A/A.asmdef", Language::Json, asm_summary("A", "B"))?,
        doc_with_unity(
            "Assets/A/A.asmdef.meta",
            Language::Yaml,
            meta_summary("0123456789abcdef0123456789abcdef"),
        )?,
        doc_with_unity("Assets/B/B.asmdef", Language::Json, asm_summary("B", "A"))?,
        doc_with_unity(
            "Assets/B/B.asmdef.meta",
            Language::Yaml,
            meta_summary("fedcba9876543210fedcba9876543210"),
        )?,
        doc_with_unity("Assets/A/Runtime.cs", Language::CSharp, leak.clone())?,
        doc_with_unity("Assets/Editor/Tool.cs", Language::CSharp, leak)?,
    ];
    let diags = evaluate_workspace_sorted(&docs, &ctx, &Config::strict_defaults());
    let msgs: Vec<&str> = diags.iter().map(|d| d.message.as_str()).collect();
    assert!(msgs.iter().any(|m| m.contains("Cyclic Unity `.asmdef`")));
    assert!(
        msgs.iter()
            .any(|m| m.contains("UNITY-EDITOR-LEAK-IN-RUNTIME"))
    );
    assert!(!diags.iter().any(|d| {
        d.path.as_str() == "Assets/Editor/Tool.cs"
            && d.message.contains("UNITY-EDITOR-LEAK-IN-RUNTIME")
    }));
    assert!(msgs.iter().any(|m| m.contains("UNITY-MISSING-META")));
    Ok(())
}

#[test]
fn shaders_vr_stereo_and_includes_are_enforced() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = ProjectContext::default();
    ctx.frameworks.insert(FrameworkId::VrChat);
    let sh_bad = UnityDocumentSummary {
        shader: Some(ShaderFileSummary {
            includes: vec![
                (1, String::from("UnityCG.cginc")),
                (
                    2,
                    String::from("Packages/com.unity.render-pipelines/Core.hlsl"),
                ),
                (3, String::from("Packages/com.vrchat.base/VRC.cginc")),
                (4, String::from("./missing.cginc")),
            ],
            stereo_state: ShaderStereoState::InlineMissingStereo,
            provides_stereo_macros: false,
        }),
        ..Default::default()
    };
    let sh_ok = UnityDocumentSummary {
        shader: Some(ShaderFileSummary {
            includes: vec![(1, String::from("./pass.cginc"))],
            stereo_state: ShaderStereoState::DelegatedToInclude,
            provides_stereo_macros: false,
        }),
        ..Default::default()
    };
    let inc_ok = UnityDocumentSummary {
        shader: Some(ShaderFileSummary {
            includes: Vec::new(),
            stereo_state: ShaderStereoState::NoVertexPragma,
            provides_stereo_macros: true,
        }),
        ..Default::default()
    };
    let docs = vec![
        doc_with_unity("Shaders/Bad.shader", Language::ShaderLab, sh_bad)?,
        doc_with_unity("Shaders/Ok.shader", Language::ShaderLab, sh_ok)?,
        doc_with_unity("Shaders/pass.cginc", Language::ShaderLab, inc_ok)?,
    ];
    let diags = evaluate_workspace_sorted(&docs, &ctx, &Config::strict_defaults());
    let msgs: Vec<&str> = diags.iter().map(|d| d.message.as_str()).collect();
    assert!(msgs.iter().any(|m| m.contains("SHADER-BROKEN-INCLUDE")));
    assert!(
        msgs.iter()
            .any(|m| m.contains("SHADER-VR-MISSING-SINGLE-PASS-INSTANCED"))
    );
    assert!(!msgs.iter().any(|m| m.contains("Shaders/Ok.shader")));
    Ok(())
}

#[test]
fn lfs_and_vpm_manifest_rules_are_enforced() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = ProjectContext::default();
    ctx.frameworks.insert(FrameworkId::VrChat);
    let vpm = UnityDocumentSummary {
        manifest: Some(UnityManifestSummary {
            package_name: None,
            dependencies: BTreeMap::from([(
                String::from("com.ext.git"),
                String::from("https://github.com/org/repo.git"),
            )]),
            vpm_dependencies: BTreeMap::from([(
                String::from("com.vrchat.worlds"),
                String::from("3.7.0"),
            )]),
            vpm_locked: BTreeMap::new(),
            is_unity_package_json: false,
        }),
        ..Default::default()
    };
    let attr = UnityDocumentSummary {
        lfs_tracked_exts: BTreeSet::from([String::from("fbx")]),
        ..Default::default()
    };
    let docs = vec![
        doc_with_unity("Packages/vpm-manifest.json", Language::Json, vpm)?,
        doc_with_unity(".gitattributes", Language::Unknown, attr)?,
        UastDocument::new(RepoPath::new("Sources/a.blend")?, Language::Unknown, 1, 1)?,
        UastDocument::new(RepoPath::new("Sources/b.fbx")?, Language::Unknown, 1, 1)?,
    ];
    let diags = evaluate_workspace_sorted(&docs, &ctx, &Config::strict_defaults());
    let msgs: Vec<&str> = diags.iter().map(|d| d.message.as_str()).collect();
    assert!(
        msgs.iter()
            .any(|m| m.contains("ASSET3D-MISSING-GIT-LFS-TRACKING") && m.contains("a.blend"))
    );
    assert!(!msgs.iter().any(|m| m.contains("b.fbx")));
    assert!(
        msgs.iter()
            .any(|m| m.contains("UNITY-DEP-VERSION-DRIFT-OR-CYCLE")
                && m.contains("com.vrchat.worlds"))
    );
    assert!(
        msgs.iter()
            .any(|m| m.contains("UNITY-DEP-VERSION-DRIFT-OR-CYCLE") && m.contains("com.ext.git"))
    );
    Ok(())
}

#[test]
fn stock_vpm_package_committed_is_blocked() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = ProjectContext::default();
    ctx.frameworks.insert(FrameworkId::VrChat);
    let stock_manifest = UnityDocumentSummary {
        manifest: Some(UnityManifestSummary {
            package_name: Some(String::from("com.stock.furry-base")),
            ..Default::default()
        }),
        ..Default::default()
    };
    let docs = vec![doc_with_unity(
        "Packages/com.stock.furry-base/package.json",
        Language::Json,
        stock_manifest,
    )?];
    let diags = evaluate_workspace_sorted(&docs, &ctx, &Config::strict_defaults());
    assert!(
        diags
            .iter()
            .any(|d| d.message.contains("UNITY-STOCK-PKG-COMMITTED"))
    );
    Ok(())
}

//! Unit tests for `UNITY-STOCK-PKG-COMMITTED` (`GF064`) and standalone Unity YAML/package exemptions.

use gf_core::domain_summaries::AssetDocument;
use gf_core::unity_summary::{UnityDocumentSummary, UnityManifestSummary};
use gf_core::{Config, FrameworkId, Language, ProjectContext, RepoPath, UastDocument};
use gf_rules::{evaluate_document, evaluate_workspace_sorted};

fn doc_with_unity(
    path: &str,
    lang: Language,
    unity: UnityDocumentSummary,
) -> Result<UastDocument, Box<dyn std::error::Error>> {
    let mut doc = UastDocument::new(RepoPath::new(path)?, lang, 1, 1)?;
    doc.unity = Some(unity);
    Ok(doc)
}

fn manifest_doc(path: &str, pkg_name: &str) -> Result<UastDocument, Box<dyn std::error::Error>> {
    doc_with_unity(
        path,
        Language::Json,
        UnityDocumentSummary {
            manifest: Some(UnityManifestSummary {
                package_name: Some(String::from(pkg_name)),
                is_unity_package_json: true,
                ..Default::default()
            }),
            ..Default::default()
        },
    )
}

#[test]
fn stock_vpm_package_committed_is_blocked() -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = ProjectContext::default();
    ctx.frameworks.insert(FrameworkId::VrChat);
    let docs = vec![
        manifest_doc("Packages/com.custom.ok/package.json", "com.custom.ok")?,
        manifest_doc("Packages/alias/package.json", "com.stock.furry-base")?,
        UastDocument::new(
            RepoPath::new("com.stock.root/a.txt")?,
            Language::Unknown,
            1,
            1,
        )?,
        UastDocument::new(
            RepoPath::new("Assets/com.stock.nested/a.txt")?,
            Language::Unknown,
            1,
            1,
        )?,
        UastDocument::new(
            RepoPath::new("Packages/com.stock.pkg/a.txt")?,
            Language::Unknown,
            1,
            1,
        )?,
    ];
    let diags = evaluate_workspace_sorted(&docs, &ctx, &Config::strict_defaults());
    let stock_hits: Vec<&str> = diags
        .iter()
        .filter(|d| d.message.contains("UNITY-STOCK-PKG-COMMITTED"))
        .map(|d| d.path.as_str())
        .collect();
    assert_eq!(
        stock_hits,
        vec![
            "Assets/com.stock.nested/a.txt",
            "Packages/alias/package.json",
            "Packages/com.stock.pkg/a.txt",
            "com.stock.root/a.txt",
        ]
    );
    Ok(())
}

fn asset_doc(path: &str, ext: &str) -> Result<UastDocument, Box<dyn std::error::Error>> {
    let mut doc = UastDocument::new(RepoPath::new(path)?, Language::BinaryAsset, 1, 1)?;
    doc.asset = Some(AssetDocument {
        byte_size: 128,
        extension: String::from(ext),
        hazards: Vec::new(),
        lfs_tracked: false,
    });
    Ok(doc)
}

#[test]
fn standalone_stock_root_and_unity_yaml_skip_false_positives()
-> Result<(), Box<dyn std::error::Error>> {
    let mut standalone = ProjectContext::default();
    standalone.frameworks.insert(FrameworkId::UnityPackage);
    let mut mat = UastDocument::new(
        RepoPath::new("Moon/lambert2.mat")?,
        Language::UnityYaml,
        1,
        1,
    )?;
    mat.total_lines = 743;
    let docs = vec![
        manifest_doc("package.json", "com.stock.moon")?,
        UastDocument::new(RepoPath::new("garde.lock.meta")?, Language::Unknown, 1, 1)?,
        mat,
    ];
    let diags = evaluate_workspace_sorted(&docs, &standalone, &Config::strict_defaults());
    assert!(
        !diags.iter().any(|d| {
            d.message.contains("UNITY-STOCK-PKG-COMMITTED")
                || d.message.contains("UNITY-ORPHAN-META")
                || d.rule_id == "GF001"
        }),
        "unexpected false positives: {diags:#?}"
    );
    let cfg = Config::strict_defaults();
    for ok_path in [
        "Assets/Model.fbx",
        "Sources/a.blend",
        "Sources~/b.blend",
        "Samples~/c.png",
        "Packages/d.png",
    ] {
        let doc = asset_doc(ok_path, "fbx")?;
        assert_eq!(evaluate_document(&doc, &cfg), Vec::new());
    }
    let bad_doc = asset_doc("src/leak.png", "png")?;
    assert_ne!(evaluate_document(&bad_doc, &cfg), Vec::new());
    Ok(())
}

//! Unit tests for `UNITY-STOCK-PKG-COMMITTED` (`GF064`).

use gf_core::unity_summary::{UnityDocumentSummary, UnityManifestSummary};
use gf_core::{Config, FrameworkId, Language, ProjectContext, RepoPath, UastDocument};
use gf_rules::evaluate_workspace_sorted;

fn doc_with_unity(
    path: &str,
    lang: Language,
    unity: UnityDocumentSummary,
) -> Result<UastDocument, Box<dyn std::error::Error>> {
    let mut doc = UastDocument::new(RepoPath::new(path)?, lang, 1, 1)?;
    doc.unity = Some(unity);
    Ok(doc)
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
    let docs = vec![
        doc_with_unity(
            "Packages/com.custom.ok/package.json",
            Language::Json,
            UnityDocumentSummary {
                manifest: Some(UnityManifestSummary {
                    package_name: Some(String::from("com.custom.ok")),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )?,
        doc_with_unity(
            "Packages/alias/package.json",
            Language::Json,
            stock_manifest,
        )?,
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

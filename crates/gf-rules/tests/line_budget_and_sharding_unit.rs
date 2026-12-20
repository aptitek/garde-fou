//! TDD unit tests for separate Prod/Test line budgets (`GF001`) and `flat-prefix-sharding` (`GF079`).

use gf_core::{Config, Language, ProjectContext, RepoPath, UastDocument};
use gf_rules::{evaluate_document, evaluate_workspace_sorted};

#[test]
fn separate_prod_and_test_budgets_allow_inline_tests_and_enforce_caps()
-> Result<(), Box<dyn std::error::Error>> {
    let mut doc = UastDocument::new(RepoPath::new("src/calc.rs")?, Language::Rust, 320, 290)?;
    doc.prod_lines = Some(200);
    doc.test_lines = Some(120);

    // Default config (max_file_lines = 250): 200 prod <= 250 and 120 test <= 250 => clean!
    let cfg = Config::strict_defaults();
    let diags = evaluate_document(&doc, &cfg);
    assert!(
        diags.iter().all(|d| d.rule_id != "GF001"),
        "expected no GF001 when prod=200 and test=120 with cap 250, got {diags:?}"
    );

    // Custom max_prod_lines = 180, max_test_lines = 100 => both fail GF001!
    let mut strict_cfg = Config::strict_defaults();
    strict_cfg.limits.max_prod_lines = Some(180);
    strict_cfg.limits.max_test_lines = Some(100);
    let diags2 = evaluate_document(&doc, &strict_cfg);
    let gf001: Vec<_> = diags2.iter().filter(|d| d.rule_id == "GF001").collect();
    assert_eq!(gf001.len(), 2);
    assert_eq!(gf001[0].measured, 120);
    assert_eq!(gf001[0].threshold, 100);
    assert_eq!(gf001[1].measured, 200);
    assert_eq!(gf001[1].threshold, 180);

    // Exact boundaries (prod == max_prod, test == max_test) must pass!
    let mut exact_cfg = Config::strict_defaults();
    exact_cfg.limits.max_prod_lines = Some(200);
    exact_cfg.limits.max_test_lines = Some(120);
    assert!(
        evaluate_document(&doc, &exact_cfg)
            .iter()
            .all(|d| d.rule_id != "GF001")
    );

    // Non-Rust / unsplit file uses total_lines vs max_file_lines boundary.
    let ts_ok = UastDocument::new(RepoPath::new("src/ok.ts")?, Language::TypeScript, 250, 200)?;
    let ts_bad = UastDocument::new(RepoPath::new("src/bad.ts")?, Language::TypeScript, 251, 200)?;
    assert!(
        evaluate_document(&ts_ok, &cfg)
            .iter()
            .all(|d| d.rule_id != "GF001")
    );
    assert!(
        evaluate_document(&ts_bad, &cfg)
            .iter()
            .any(|d| d.rule_id == "GF001")
    );
    Ok(())
}

#[test]
fn detects_flat_prefix_sharding_when_four_or_more_siblings_share_stem()
-> Result<(), Box<dyn std::error::Error>> {
    let make_doc = |p: &str| -> Result<UastDocument, Box<dyn std::error::Error>> {
        Ok(UastDocument::new(
            RepoPath::new(p)?,
            Language::Rust,
            20,
            15,
        )?)
    };
    let docs_three = vec![
        make_doc("crates/demo/src/foo_types.rs")?,
        make_doc("crates/demo/src/foo_ops.rs")?,
        make_doc("crates/demo/src/foo_sliders.rs")?,
    ];
    let ctx = ProjectContext::default();
    let cfg = Config::strict_defaults();
    let d3 = evaluate_workspace_sorted(&docs_three, &ctx, &cfg);
    assert!(d3.iter().all(|d| d.rule_id != "GF079"));

    let mut docs_four = docs_three;
    docs_four.push(make_doc("crates/demo/src/foo_view.rs")?);
    let d4 = evaluate_workspace_sorted(&docs_four, &ctx, &cfg);
    let gf079: Vec<_> = d4.iter().filter(|d| d.rule_id == "GF079").collect();
    assert_eq!(gf079.len(), 1);
    assert!(gf079[0].message.contains("flat-prefix-sharding"));
    assert!(gf079[0].message.contains("foo_*.rs"));
    assert!(gf079[0].remediation.contains("foo/mod.rs"));
    assert_eq!(gf079[0].measured, 4);
    assert_eq!(gf079[0].threshold, 3);
    Ok(())
}

#[test]
fn flat_prefix_sharding_respects_src_domain_lang_and_stem_boundaries()
-> Result<(), Box<dyn std::error::Error>> {
    let ctx = ProjectContext::default();
    let cfg = Config::strict_defaults();
    let exempt_paths = [
        ("crates/demo/examples/ex_a.rs", Language::Rust),
        ("crates/demo/examples/ex_b.rs", Language::Rust),
        ("crates/demo/examples/ex_c.rs", Language::Rust),
        ("crates/demo/examples/ex_d.rs", Language::Rust),
        ("crates/demo/src/tests/t_a.rs", Language::Rust),
        ("crates/demo/src/tests/t_b.rs", Language::Rust),
        ("crates/demo/src/tests/t_c.rs", Language::Rust),
        ("crates/demo/src/tests/t_d.rs", Language::Rust),
        ("crates/demo/src/_a.rs", Language::Rust),
        ("crates/demo/src/_b.rs", Language::Rust),
        ("crates/demo/src/_c.rs", Language::Rust),
        ("crates/demo/src/_d.rs", Language::Rust),
        ("crates/demo/src/js_a.ts", Language::TypeScript),
        ("crates/demo/src/js_b.ts", Language::TypeScript),
        ("crates/demo/src/js_c.ts", Language::TypeScript),
        ("crates/demo/src/js_d.ts", Language::TypeScript),
    ];
    let exempt_docs: Vec<UastDocument> = exempt_paths
        .iter()
        .map(|&(p, lang)| UastDocument::new(RepoPath::new(p)?, lang, 10, 8).map_err(Into::into))
        .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
    assert!(
        evaluate_workspace_sorted(&exempt_docs, &ctx, &cfg)
            .iter()
            .all(|d| d.rule_id != "GF079")
    );
    let root_src: Vec<UastDocument> = [
        "src/bar_a.rs",
        "src/bar_b.rs",
        "src/bar_c.rs",
        "src/bar_d.rs",
    ]
    .iter()
    .map(|p| UastDocument::new(RepoPath::new(p)?, Language::Rust, 10, 8).map_err(Into::into))
    .collect::<Result<Vec<_>, Box<dyn std::error::Error>>>()?;
    assert!(
        evaluate_workspace_sorted(&root_src, &ctx, &cfg)
            .iter()
            .any(|d| d.rule_id == "GF079")
    );
    Ok(())
}

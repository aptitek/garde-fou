//! Unit tests for `RustArchConfig`, `CargoMetadata`, `LiteralObfuscationFinding`,
//! and Prod/Test line limit overrides in `gf-core`.

use std::collections::BTreeMap;

use gf_core::{
    CargoDepKindInfo, CargoMetadata, CargoNodeDep, CargoPackage, CargoResolve, CargoResolveNode,
    Config, Language, LimitOverride, LimitsConfig, LiteralObfuscationFinding, RepoPath,
    RustArchConfig, Span, UastDocument,
};

#[test]
fn rust_arch_config_canonical_fragment_is_deterministic() {
    let mut cfg_a = RustArchConfig::empty();
    cfg_a.arch_bans.insert(
        String::from("vstrem-camd"),
        vec![String::from("wgpu"), String::from("egui")],
    );
    let mut cfg_b = RustArchConfig::empty();
    cfg_b.arch_bans.insert(
        String::from("vstrem-camd"),
        vec![String::from("egui"), String::from("wgpu")],
    );
    assert!(RustArchConfig::empty().is_empty());
    assert!(!cfg_a.is_empty());
    assert_eq!(cfg_a.canonical_fragment(), cfg_b.canonical_fragment());
    assert_ne!(
        cfg_a.canonical_fragment(),
        RustArchConfig::empty().canonical_fragment()
    );

    let mut full_a = Config::strict_defaults();
    let full_default = full_a.canonical_string();
    full_a.rust = cfg_a;
    assert_ne!(full_a.canonical_string(), full_default);
}

#[test]
fn limits_prod_and_test_lines_override_and_hash() -> Result<(), Box<dyn std::error::Error>> {
    let base = LimitsConfig::strict_defaults();
    assert_eq!(base.max_prod_lines, None);
    assert_eq!(base.max_test_lines, None);

    let ov = LimitOverride {
        max_prod_lines: Some(200),
        max_test_lines: Some(400),
        ..LimitOverride::default()
    };
    let applied = ov.apply_to(base);
    assert_eq!(applied.max_prod_lines, Some(200));
    assert_eq!(applied.max_test_lines, Some(400));
    assert_eq!(applied.max_file_lines, base.max_file_lines);
    assert_ne!(
        ov.canonical_fragment(),
        LimitOverride::default().canonical_fragment()
    );

    let mut cfg = Config::strict_defaults();
    let before = cfg.canonical_string();
    cfg.limits.max_prod_lines = Some(220);
    let mid = cfg.canonical_string();
    cfg.limits.max_test_lines = Some(350);
    let after = cfg.canonical_string();
    assert_ne!(before, mid);
    assert_ne!(mid, after);

    let mut overrides = BTreeMap::new();
    overrides.insert(String::from("crates/demo/**"), ov);
    cfg.limit_overrides = overrides;
    let resolved = cfg.effective_limits_for(&RepoPath::new("crates/demo/src/lib.rs")?);
    assert_eq!(resolved.max_prod_lines, Some(200));
    assert_eq!(resolved.max_test_lines, Some(400));
    Ok(())
}

#[test]
fn limit_override_apply_to_updates_every_field() {
    let base = LimitsConfig::strict_defaults();
    let all_ov = LimitOverride {
        max_file_lines: Some(301),
        max_prod_lines: Some(201),
        max_test_lines: Some(401),
        max_function_lines: Some(61),
        max_parameters: Some(5),
        max_cyclomatic_complexity: Some(11),
        max_cognitive_complexity: Some(12),
        max_nesting_depth: Some(6),
        max_imports_per_file: Some(21),
        max_methods_per_type: Some(13),
        max_struct_bools: Some(3),
        disabled_rules: Vec::new(),
    };
    let full = all_ov.apply_to(base);
    assert_eq!(full.max_file_lines, 301);
    assert_eq!(full.max_prod_lines, Some(201));
    assert_eq!(full.max_test_lines, Some(401));
    assert_eq!(full.max_function_lines, 61);
    assert_eq!(full.max_parameters, 5);
    assert_eq!(full.max_cyclomatic_complexity, 11);
    assert_eq!(full.max_cognitive_complexity, 12);
    assert_eq!(full.max_nesting_depth, 6);
    assert_eq!(full.max_imports_per_file, 21);
    assert_eq!(full.max_methods_per_type, 13);
    assert_eq!(full.max_struct_bools, 3);
}

#[test]
fn uast_document_and_cargo_metadata_defaults() -> Result<(), Box<dyn std::error::Error>> {
    let doc = UastDocument::new(RepoPath::new("src/lib.rs")?, Language::Rust, 120, 100)?;
    assert_eq!(doc.prod_lines, None);
    assert_eq!(doc.test_lines, None);
    assert_eq!(doc.literal_obfuscations.len(), 0);

    let finding = LiteralObfuscationFinding {
        pattern: String::from("concat!(\".\", \"p\", \"n\", \"g\")"),
        span: Span::new(5, 5)?,
    };
    assert_eq!(finding.span.start_line(), 5);

    let meta = CargoMetadata {
        packages: vec![CargoPackage {
            id: String::from("demo#0.1.0"),
            name: String::from("demo"),
            manifest_path: String::from("/ws/crates/demo/Cargo.toml"),
        }],
        workspace_members: vec![String::from("demo#0.1.0")],
        resolve: Some(CargoResolve {
            nodes: vec![CargoResolveNode {
                id: String::from("demo#0.1.0"),
                deps: vec![CargoNodeDep {
                    pkg: String::from("dep#0.1.0"),
                    dep_kinds: vec![CargoDepKindInfo { kind: None }],
                }],
            }],
        }),
        workspace_root: String::from("/ws"),
    };
    assert_eq!(meta.packages.len(), 1);
    assert_eq!(meta.workspace_members.len(), 1);
    Ok(())
}

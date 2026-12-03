//! Unit tests killing 100% of `cargo-mutants` in `gf-rules` for v0.5.2 fixes
//! (`is_barrel_index_path`, `is_exempt_from_import_limit`, `is_lang_finding_active`,
//! and `is_exempt_react_props_type`).

use gf_core::{
    CallableDecl, CallableKind, Config, ExportDecl, FrameworkId, ImportDecl, LangRuleFinding,
    Language, M3eViolation, PandaViolation, ReactPropsBoolPolicy, RepoPath, Span, TypeDecl,
    TypeKind, UastDocument,
};
use gf_rules::evaluate_document;

type Res = Result<(), Box<dyn std::error::Error>>;

fn doc(path: &str, lang: Language) -> Result<UastDocument, Box<dyn std::error::Error>> {
    Ok(UastDocument::new(RepoPath::new(path)?, lang, 20, 20)?)
}

fn has_rule(d: &UastDocument, cfg: &Config, rule: &str) -> bool {
    evaluate_document(d, cfg).iter().any(|x| x.rule_id == rule)
}

fn make_imports(n: usize) -> Vec<ImportDecl> {
    (0..n)
        .map(|i| ImportDecl {
            module_source: format!("./m{i}"),
            symbols: vec![format!("s{i}")],
            is_type_only: false,
            span: Span::FIRST,
        })
        .collect()
}

fn make_export(symbol: &str) -> ExportDecl {
    ExportDecl {
        symbol: String::from(symbol),
        is_type_only: false,
        is_crate_internal: false,
        span: Span::FIRST,
    }
}

fn make_type(name: &str, kind: TypeKind, bools: u32) -> TypeDecl {
    TypeDecl {
        name: String::from(name),
        kind,
        span: Span::FIRST,
        method_count: 0,
        field_count: bools,
        bool_field_count: bools,
    }
}

#[test]
fn gf007_barrel_and_entrypoint_exemption_kills_all_mutants() -> Res {
    let mut cfg = Config::strict_defaults();
    cfg.entrypoints.push(String::from("src/public-api.ts"));

    let mut entry = doc("src/public-api.ts", Language::TypeScript)?;
    entry.imports = make_imports(16);
    assert!(!has_rule(&entry, &cfg, "GF007"));

    let mut pure_barrel = doc("src/theme/index.ts", Language::TypeScript)?;
    pure_barrel.imports = make_imports(16);
    pure_barrel.exports.push(make_export("Button"));
    assert!(!has_rule(&pure_barrel, &cfg, "GF007"));

    let mut non_index = doc("src/theme/mod.ts", Language::TypeScript)?;
    non_index.imports = make_imports(16);
    non_index.exports.push(make_export("Button"));
    assert!(has_rule(&non_index, &cfg, "GF007"));

    let mut no_exports = doc("src/theme/index.ts", Language::TypeScript)?;
    no_exports.imports = make_imports(16);
    assert!(has_rule(&no_exports, &cfg, "GF007"));

    let mut with_fn = pure_barrel.clone();
    with_fn.callables.push(CallableDecl {
        name: String::from("helper"),
        kind: CallableKind::Function,
        span: Span::FIRST,
        effective_lines: 1,
        param_count: 0,
        cyclomatic_complexity: 1,
        cognitive_complexity: 0,
        max_nesting_depth: 0,
        structural_hash: None,
        shingle_sketch: None,
        ast_node_count: 1,
    });
    assert!(has_rule(&with_fn, &cfg, "GF007"));

    let mut with_ty = pure_barrel;
    with_ty
        .types
        .push(make_type("Theme", TypeKind::Interface, 0));
    assert!(has_rule(&with_ty, &cfg, "GF007"));
    Ok(())
}

#[test]
fn gf080_panda_forme_token_exemption_kills_all_mutants() -> Res {
    let cfg = Config::strict_defaults();

    let mut tok_doc = doc("src/tokens/recipes.ts", Language::TypeScript)?;
    tok_doc.lang_rule_findings.push(LangRuleFinding::new(
        PandaViolation::ArbitraryOrPrimitive,
        Span::FIRST,
        "token primitive",
    ));
    assert!(!has_rule(&tok_doc, &cfg, "GF080"));

    tok_doc.lang_rule_findings.push(LangRuleFinding::new(
        M3eViolation::TouchTargetAndStateLayer,
        Span::FIRST,
        "hover opacity",
    ));
    let tok_diags = evaluate_document(&tok_doc, &cfg);
    assert_eq!(tok_diags.iter().filter(|d| d.rule_id == "GF080").count(), 1);

    let mut code_doc = doc("src/components/Btn.tsx", Language::Tsx)?;
    code_doc.lang_rule_findings.push(LangRuleFinding::new(
        PandaViolation::ArbitraryOrPrimitive,
        Span::FIRST,
        "raw value in component",
    ));
    assert!(has_rule(&code_doc, &cfg, "GF080"));
    Ok(())
}

#[test]
fn gf009_react_props_exemption_kills_all_mutants() -> Res {
    let mut cfg = Config::strict_defaults();
    cfg.project.frameworks.insert(FrameworkId::React);

    let mut tsx_props = doc("src/Badge.tsx", Language::Tsx)?;
    tsx_props
        .types
        .push(make_type("BadgeProps", TypeKind::Interface, 4));
    assert!(!has_rule(&tsx_props, &cfg, "GF009"));

    cfg.clean_code.react_props_policy = ReactPropsBoolPolicy::Enforce;
    assert!(has_rule(&tsx_props, &cfg, "GF009"));

    cfg.clean_code.react_props_policy = ReactPropsBoolPolicy::Exempt;
    assert!(!has_rule(&tsx_props, &cfg, "GF009"));

    let mut rs_props = doc("src/badge.rs", Language::Rust)?;
    rs_props
        .types
        .push(make_type("BadgeProps", TypeKind::Interface, 4));
    assert!(has_rule(&rs_props, &cfg, "GF009"));

    let mut tsx_class = doc("src/Badge.tsx", Language::Tsx)?;
    tsx_class
        .types
        .push(make_type("BadgeProps", TypeKind::Class, 4));
    assert!(has_rule(&tsx_class, &cfg, "GF009"));

    let mut non_props = doc("src/Badge.tsx", Language::Tsx)?;
    non_props
        .types
        .push(make_type("BadgeState", TypeKind::Interface, 4));
    assert!(has_rule(&non_props, &cfg, "GF009"));
    Ok(())
}

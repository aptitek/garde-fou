//! TDD unit tests for `anti-literal-obfuscation` rule diagnostics (`GF070`).

use gf_core::{
    Config, Language, LiteralObfuscationFinding, RepoPath, Span, UastDocument, Validation,
};
use gf_rules::{check_stale_config_globs, evaluate_document};

#[test]
fn emits_explicit_agent_oriented_gf070_for_literal_obfuscation()
-> Result<(), Box<dyn std::error::Error>> {
    let mut doc = UastDocument::new(RepoPath::new("src/asset.ts")?, Language::TypeScript, 10, 8)?;
    doc.literal_obfuscations.push(LiteralObfuscationFinding {
        pattern: String::from("array.join(\"\")"),
        span: Span::new(4, 4)?,
    });
    let diags = evaluate_document(&doc, &Config::strict_defaults());
    assert_eq!(diags.len(), 1);
    assert_eq!(diags[0].rule_id, "GF070");
    assert!(diags[0].message.contains("anti-literal-obfuscation"));
    assert!(diags[0].message.contains("obfuscation"));
    assert!(diags[0].remediation.contains("garde-fou.toml"));
    assert_eq!(diags[0].span.start_line(), 4);
    Ok(())
}

#[test]
fn detects_stale_forme_adapter_and_ignore_path_globs() -> Result<(), Box<dyn std::error::Error>> {
    let existing = vec![
        RepoPath::new("src/ui/canvas.rs")?,
        RepoPath::new("generated/schema.rs")?,
    ];
    let mut cfg = Config::strict_defaults();
    assert_eq!(
        check_stale_config_globs(&existing, &cfg),
        Validation::Valid(())
    );

    cfg.domains.forme_adapter_globs = vec![
        String::from("src/ui/canvas.rs"),
        String::from("canvas.rs"),
        String::from("other/canvas.rs"),
        String::from("**/preview_viewport.rs"),
    ];
    cfg.ignore_paths = vec![
        String::from("generated/**"),
        String::from("legacy/obsolete.rs"),
    ];
    let Validation::Invalid(diags) = check_stale_config_globs(&existing, &cfg) else {
        return Err("expected stale glob diagnostics".into());
    };
    assert_eq!(diags.len(), 3);
    assert_eq!(diags[0].rule_id, "GF070");
    assert!(diags[0].message.contains("forme_adapter_globs"));
    assert!(diags[0].message.contains("other/canvas.rs"));
    assert_eq!(diags[1].rule_id, "GF070");
    assert!(diags[1].message.contains("forme_adapter_globs"));
    assert!(diags[1].message.contains("preview_viewport.rs"));
    assert_eq!(diags[2].rule_id, "GF070");
    assert!(diags[2].message.contains("ignore_paths"));
    assert!(diags[2].message.contains("legacy/obsolete.rs"));
    Ok(())
}

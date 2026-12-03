//! Tests for v0.5.1 upstreamed guardrails from `reapti` (B1–B7).

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use gf_core::{
    Config, DomainLayoutConfig, LockStatus, ProjectContext, RepoPath, validate_commit_message,
};
use gf_engine::config_loader::load_workspace_config;
use gf_engine::lockfile::{verify_garde_lock, write_garde_lock};
use gf_parsers::{parse_source, parse_source_with_context};
use gf_rules::{evaluate_document, evaluate_workspace_sorted};

type Res = Result<(), Box<dyn std::error::Error>>;
static SEQ: AtomicU64 = AtomicU64::new(0);

fn fresh_temp_dir(tag: &str) -> Result<PathBuf, std::io::Error> {
    let n = SEQ.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("gf-{tag}-{}-{n}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn cleanup_dir(dir: &std::path::Path) -> Result<(), std::io::Error> {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

#[test]
fn b1_srp_dry_kiss_remediation_messages_name_principles() -> Res {
    let src = "\
export function complex(a: number, b: number, c: number, d: number, e: number): number {
  if (a > 0) { if (b > 0) { if (c > 0) { if (d > 0) { if (e > 0) { return 1; } } } } }
  return 0;
}
";
    let mut cfg = Config::strict_defaults();
    cfg.limits.max_file_lines = 2;
    cfg.limits.max_function_lines = 2;
    let doc = parse_source(&RepoPath::new("src/demo.ts")?, src)?;
    let diags = evaluate_document(&doc, &cfg);
    let rem = |id: &str| {
        diags
            .iter()
            .find(|d| d.rule_id == id)
            .map(|d| d.remediation.as_str())
    };
    assert!(rem("GF001").is_some_and(|r| r.contains("SRP")));
    assert!(rem("GF002").is_some_and(|r| r.contains("SRP")));
    assert!(rem("GF003").is_some_and(|r| r.contains("Parameter Object")));
    assert!(rem("GF006").is_some_and(|r| r.contains("KISS")));
    Ok(())
}

#[test]
fn b2_commits_section_enforces_require_scope_and_min_subject_length() -> Res {
    let tmp = fresh_temp_dir("b2")?;
    let toml = "\
schema_version = 1
[commits]
allowed_scopes = [\"tokens\", \"button\"]
require_scope = true
min_subject_length = 15
";
    fs::write(tmp.join("garde-fou.toml"), toml)?;
    let loaded = load_workspace_config(&tmp)?;
    let c = &loaded.analyzer.commit;
    assert!(!validate_commit_message("feat: missing required scope here", c).is_valid());
    assert!(!validate_commit_message("feat(tokens): too short", c).is_valid());
    assert!(validate_commit_message("feat(tokens): add m3e surface elevation scale", c).is_valid());
    cleanup_dir(&tmp)?;
    Ok(())
}

#[test]
fn b3_integrity_locked_paths_seals_and_detects_tampering() -> Res {
    let tmp = fresh_temp_dir("b3")?;
    let toml = "\
schema_version = 1
[integrity]
require_lock = true
locked_paths = [\"eslint.config.js\", \"Taskfile.yml\", \".husky/**\"]
";
    fs::write(tmp.join("garde-fou.toml"), toml)?;
    fs::write(tmp.join("eslint.config.js"), "export default [];\n")?;
    fs::write(tmp.join("Taskfile.yml"), "version: '3'\n")?;
    fs::create_dir_all(tmp.join(".husky"))?;
    fs::write(tmp.join(".husky/pre-commit"), "#!/bin/sh\ngarde check\n")?;

    write_garde_lock(&tmp)?;
    assert_eq!(verify_garde_lock(&tmp, true)?, LockStatus::Verified);

    fs::write(tmp.join(".husky/pre-commit"), "#!/bin/sh\necho bypassed\n")?;
    assert!(matches!(
        verify_garde_lock(&tmp, true)?,
        LockStatus::Tampered { .. }
    ));
    cleanup_dir(&tmp)?;
    Ok(())
}

#[test]
fn b4_i18n_entropy_detects_untranslated_en_fr_copy_paste() -> Res {
    let en = parse_source(
        &RepoPath::new("locales/en.json")?,
        "{\"btn\": \"Submit Form\", \"ok\": \"OK\", \"count\": \"{n}\"}\n",
    )?;
    let fr = parse_source(
        &RepoPath::new("locales/fr.json")?,
        "{\"btn\": \"Submit Form\", \"ok\": \"OK\", \"count\": \"{n}\"}\n",
    )?;
    let cfg = Config::strict_defaults();
    let diags = evaluate_workspace_sorted(&[en, fr], &ProjectContext::default(), &cfg);
    assert!(
        diags
            .iter()
            .any(|d| d.rule_id == "GF062" && d.message.contains("btn"))
    );
    assert!(
        !diags
            .iter()
            .any(|d| d.message.contains("`ok`") || d.message.contains("`count`"))
    );
    Ok(())
}

#[test]
fn b5_legacy_css_sunset_ratchet_blocks_new_css_and_requires_pruning_migrated() -> Res {
    let mut cfg = Config::strict_defaults();
    cfg.domains.legacy_css_sunset = vec![
        String::from("styles/legacy.css"),
        String::from("styles/already_migrated.css"),
    ];
    let legacy = parse_source(
        &RepoPath::new("styles/legacy.css")?,
        ".a { color: var(--fg); }\n",
    )?;
    let brand_new = parse_source(
        &RepoPath::new("styles/new_raw.css")?,
        ".b { color: var(--fg); }\n",
    )?;
    let diags = evaluate_workspace_sorted(&[legacy, brand_new], &ProjectContext::default(), &cfg);
    assert!(
        diags
            .iter()
            .any(|d| d.rule_id == "GF061" && d.path.as_str() == "styles/new_raw.css")
    );
    assert!(
        diags
            .iter()
            .any(|d| d.rule_id == "GF061" && d.message.contains("already_migrated.css"))
    );
    assert!(!diags.iter().any(|d| d.path.as_str() == "styles/legacy.css"));
    Ok(())
}

#[test]
fn b6_md3_color_algebra_and_commutative_recipe_base_deduplication() -> Res {
    let r1 = "\
import { cva } from '../styled-system/css';
export const card = cva({
  base: { display: 'flex', alignItems: 'center', bg: 'surface-container', color: 'on-primary' },
});
";
    let r2 = "\
import { cva } from '../styled-system/css';
export const panel = cva({
  base: { color: 'on-primary', bg: 'surface-container', alignItems: 'center', display: 'flex' },
});
";
    let layout = DomainLayoutConfig::strict_defaults();
    let d1 = parse_source_with_context(&RepoPath::new("src/recipes/card.ts")?, r1, &layout, None)?;
    let d2 = parse_source_with_context(&RepoPath::new("src/recipes/panel.ts")?, r2, &layout, None)?;
    assert!(
        d1.lang_rule_findings
            .iter()
            .any(|f| f.code() == "M3E-TONAL-PAIRING")
    );
    let ws = evaluate_workspace_sorted(
        &[d1, d2],
        &ProjectContext::default(),
        &Config::strict_defaults(),
    );
    assert!(
        ws.iter()
            .any(|d| d.message.contains("PANDA-DUPLICATE-RECIPE-BASE"))
    );
    Ok(())
}

#[test]
fn b7_react_error_boundary_blocks_unguarded_stack_and_allows_dev_guard() -> Res {
    let bad = "export const ErrView = ({ error }: { error: Error }) => <pre>{error.stack}</pre>;\n";
    let good = "export const ErrView = ({ error }: { error: Error }) => <div>{import.meta.env.DEV && <pre>{error.stack}</pre>}</div>;\n";
    let bad_doc = parse_source(&RepoPath::new("src/ErrorBoundary.tsx")?, bad)?;
    let good_doc = parse_source(&RepoPath::new("src/ErrorBoundary.tsx")?, good)?;
    assert!(
        bad_doc
            .lang_rule_findings
            .iter()
            .any(|f| f.code() == "REACT-ERROR-BOUNDARY-STACK-LEAK")
    );
    assert!(
        !good_doc
            .lang_rule_findings
            .iter()
            .any(|f| f.code() == "REACT-ERROR-BOUNDARY-STACK-LEAK")
    );
    Ok(())
}

//! Regression tests for v0.5.1 false-positive fixes (A1–A5).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use gf_core::{
    Config, Diagnostic, DomainLayoutConfig, FrameworkId, ProjectContext, RepoPath, Severity, Span,
    TddParityGate,
};
use gf_engine::config_loader::load_workspace_config;
use gf_engine::scanners::gitleaks_ignore::{
    filter_ignored_gitleaks_diagnostics, render_gitleaks_config_toml,
};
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

fn cleanup_dir(dir: &Path) -> Result<(), std::io::Error> {
    if dir.exists() {
        fs::remove_dir_all(dir)?;
    }
    Ok(())
}

#[test]
fn a1_scoped_framework_rules_prevent_mongo_and_cloudflare_false_positives() -> Res {
    let story_src = "export const Primary = { args: { target: { ref: 'btn' } } };\n";
    let story_doc = parse_source(&RepoPath::new("src/Button.stories.tsx")?, story_src)?;
    let mut cfg = Config::strict_defaults();
    cfg.project.frameworks.insert(FrameworkId::React);
    let diags = evaluate_document(&story_doc, &cfg);
    assert!(
        !diags
            .iter()
            .any(|d| d.message.contains("MONGO-SCHEMA-STRICTNESS"))
    );

    let mongo_src =
        "import { Schema } from 'mongoose';\nexport const S = { owner: { ref: 'User' } };\n";
    let mongo_doc = parse_source(&RepoPath::new("src/user.model.ts")?, mongo_src)?;
    let mongo_diags = evaluate_document(&mongo_doc, &cfg);
    assert!(
        mongo_diags
            .iter()
            .any(|d| d.message.contains("MONGO-SCHEMA-STRICTNESS"))
    );

    let pw_src = "import fs from 'node:fs';\nexport const ok = Boolean(fs);\n";
    let pw_doc = parse_source(&RepoPath::new("src/playwright_helper.ts")?, pw_src)?;
    cfg.project.frameworks.insert(FrameworkId::NodeJs);
    assert!(
        !evaluate_document(&pw_doc, &cfg)
            .iter()
            .any(|d| d.message.contains("CF-FORBIDDEN-NODE-API"))
    );

    cfg.project
        .frameworks
        .insert(FrameworkId::CloudflareWorkers);
    assert!(
        evaluate_document(&pw_doc, &cfg)
            .iter()
            .any(|d| d.message.contains("CF-FORBIDDEN-NODE-API"))
    );
    Ok(())
}

#[test]
fn a2_react_hooks_ignores_non_react_methods_and_accepts_csf3_render_and_exported_arrows() -> Res {
    let src = "\
import { useState } from 'react';
export function setup(gl: { useProgram(p: unknown): void }, i18n: { use(x: unknown): void }, app: { use(x: unknown): void }) {
  gl.useProgram(null);
  i18n.use(null);
  app.use(null);
}
export const Interactive = {
  render: () => {
    const [open, setOpen] = useState(false);
    return <button type=\"button\" onClick={() => setOpen(!open)}>{String(open)}</button>;
  },
};
export const Counter = (props: { initial: number }) => {
  const [n] = useState(props.initial);
  return String(n);
};
";
    let doc = parse_source(&RepoPath::new("src/Button.stories.tsx")?, src)?;
    let hook_diags: Vec<_> = doc
        .lang_rule_findings
        .iter()
        .filter(|f| f.code() == "REACT-RULES-OF-HOOKS")
        .collect();
    assert!(
        hook_diags.is_empty(),
        "unexpected hook errors: {hook_diags:#?}"
    );
    Ok(())
}

#[test]
fn a3_gitleaks_ignores_default_dirs_ignore_paths_and_gitignore() -> Res {
    let tmp = fresh_temp_dir("a3")?;
    fs::write(tmp.join(".gitignore"), "generated/\n*.secret.txt\n")?;
    let ignore_paths = vec![String::from("fixtures/**")];
    let toml_cfg = render_gitleaks_config_toml(&ignore_paths);
    assert!(toml_cfg.contains(".wireit") && toml_cfg.contains("storybook-static"));
    assert!(toml_cfg.contains(".agents/skills") && toml_cfg.contains("fixtures"));

    let mk = |p: &str| -> Result<Diagnostic, Box<dyn std::error::Error>> {
        Ok(Diagnostic {
            rule_id: String::from("GF041"),
            severity: Severity::Error,
            message: String::from("secret"),
            remediation: String::from("fix"),
            measured: 1,
            threshold: 0,
            path: RepoPath::new(p)?,
            span: Span::FIRST,
        })
    };
    let raw = vec![
        mk(".wireit/cache.json")?,
        mk(".task/checksum")?,
        mk("storybook-static/main.js")?,
        mk("dist/bundle.js")?,
        mk(".agents/skills/demo/SKILL.md")?,
        mk("fixtures/token.txt")?,
        mk("generated/key.txt")?,
        mk("src/real_leak.ts")?,
    ];
    let kept = filter_ignored_gitleaks_diagnostics(&tmp, &ignore_paths, raw);
    assert_eq!(kept.len(), 1);
    assert_eq!(kept[0].path.as_str(), "src/real_leak.ts");
    cleanup_dir(&tmp)?;
    Ok(())
}

#[test]
fn a4_tdd_test_dirs_resolves_unit_companions() -> Res {
    let tmp = fresh_temp_dir("a4")?;
    let toml = "schema_version = 1\n[tdd]\nrequire_companion = true\ntest_dirs = [\"tests/unit\", \"tests\"]\n";
    fs::write(tmp.join("garde-fou.toml"), toml)?;
    let loaded = load_workspace_config(&tmp)?;
    assert!(
        loaded
            .analyzer
            .tdd
            .parity_gates
            .contains(&TddParityGate::CompanionTest)
    );
    let comp = parse_source_with_context(
        &RepoPath::new("src/Button.tsx")?,
        "export function Button(): number {\n  return 1;\n}\n",
        &DomainLayoutConfig::strict_defaults(),
        None,
    )?;
    let unit_test = parse_source(
        &RepoPath::new("tests/unit/Button.test.tsx")?,
        "import { expect, test } from 'vitest';\ntest('ok', () => { expect(1).toBe(1); });\n",
    )?;
    let ws_diags = evaluate_workspace_sorted(
        &[comp, unit_test],
        &ProjectContext::default(),
        &loaded.analyzer,
    );
    assert!(!ws_diags.iter().any(|d| d.rule_id == "GF076"));
    cleanup_dir(&tmp)?;
    Ok(())
}

#[test]
fn a5_limits_overrides_relaxes_stories_and_tests() -> Res {
    let tmp = fresh_temp_dir("a5")?;
    let toml = "\
schema_version = 1
[limits]
max_file_lines = 5
[limits.overrides.\"*.stories.tsx\"]
max_file_lines = 50
disabled_rules = [\"GF064\", \"GF073\"]
[limits.overrides.\"tests/**\"]
max_file_lines = 50
disabled_rules = [\"GF073\"]
";
    fs::write(tmp.join("garde-fou.toml"), toml)?;
    let loaded = load_workspace_config(&tmp)?;
    let unit_test = parse_source(
        &RepoPath::new("tests/unit/Button.test.tsx")?,
        "import { expect, test } from 'vitest';\ntest('ok', () => {\n  const x = a.b.c.d.e.f;\n  expect(x).toBe(1);\n});\n// line6\n",
    )?;
    let story = parse_source(
        &RepoPath::new("src/Button.stories.tsx")?,
        "export const S = () => <svg><circle r=\"1\" /></svg>;\n// 2\n// 3\n// 4\n// 5\n// 6\n",
    )?;
    assert!(
        !evaluate_document(&unit_test, &loaded.analyzer)
            .iter()
            .any(|d| d.rule_id == "GF001" || d.rule_id == "GF073")
    );
    assert!(
        !evaluate_document(&story, &loaded.analyzer)
            .iter()
            .any(|d| d.rule_id == "GF001" || d.rule_id == "GF064")
    );
    cleanup_dir(&tmp)?;
    Ok(())
}

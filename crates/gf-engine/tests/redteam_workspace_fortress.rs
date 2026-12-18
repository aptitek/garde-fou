//! Positive and negative tests for Red-Team Workspace Guardrails (Rules 5–8):
//! - Rule 5: Rust Atomic Design, Storybook isolation, and `Cargo.toml` crate DAG `[[boundaries]]`
//! - Rule 6: `TOOLCHAIN-PNPM-ONLY` in Taskfile/Justfile/Makefile/GHA & Rust subprocess scoping
//! - Rule 7: `#[mutants::skip]` in pure crates vs justified I/O adapters & `GF064` repo-wide LFS assets
//! - Rule 8: `garde sync` template & `SKILL.md` coverage.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use gf_core::{BoundaryRule, Config, FeatureId, ProjectContext, RepoPath};
use gf_engine::{CheckOptions, ScanScope, run_check_with_options};
use gf_parsers::parse_source;
use gf_rules::{evaluate_document, evaluate_workspace_sorted};

type Res = Result<(), Box<dyn std::error::Error>>;

const BAD_DOMAIN_CARGO: &str = "[package]\nname = \"vstrem-domain\"\nversion = \"0.1.0\"\n[dependencies]\nvstrem-tokens = { path = \"../vstrem-tokens\" }\nvstrem-i18n = { path = \"../vstrem-i18n\" }\n";
const CLEAN_DOMAIN_CARGO: &str = "[package]\nname = \"clean-domain\"\nversion = \"0.1.0\"\n[dependencies]\napp-tokens = { path = \"../app-tokens\" }\nserde = \"1.0\"\n";

fn make_temp_dir(label: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("garde_redteam_{label}_{}", std::process::id()));
    if dir.exists() {
        fs::remove_dir_all(&dir)?;
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn eval_doc(
    path: &str,
    src: &str,
    cfg: &Config,
) -> Result<Vec<gf_core::Diagnostic>, Box<dyn std::error::Error>> {
    Ok(evaluate_document(
        &parse_source(&RepoPath::new(path)?, src)?,
        cfg,
    ))
}

fn parse_pair(path: &str, src: &str) -> Result<gf_core::UastDocument, Box<dyn std::error::Error>> {
    Ok(parse_source(&RepoPath::new(path)?, src)?)
}

#[test]
fn rule5_enforces_rust_atomic_design_and_storybook_isolation() -> Res {
    let cfg = Config::strict_defaults();
    let mut ctx = ProjectContext::default();
    ctx.features.insert(FeatureId::Ui);
    let docs = vec![
        parse_pair(
            "crates/ui/src/storybook/pages_home.rs",
            "pub fn render() {}\n",
        )?,
        parse_pair(
            "crates/ui/src/pages/dashboard.rs",
            "use crate::storybook::Fixture;\npub fn show() {}\n",
        )?,
        parse_pair(
            "crates/ui/src/pages/clean.rs",
            "pub fn show() {}\n#[cfg(test)]\nmod t { use crate::storybook::Fixture; }\n",
        )?,
        parse_pair(
            "crates/ui/src/atoms_button.rs",
            "use crate::molecules_card::Card;\npub fn btn() {}\n",
        )?,
    ];
    let diags = evaluate_workspace_sorted(&docs, &ctx, &cfg);
    for needle in [
        "storybook/pages_home.rs",
        "pages/dashboard.rs",
        "atoms_button.rs",
    ] {
        assert!(
            diags
                .iter()
                .any(|d| d.rule_id == "GF072" && d.path.as_str().contains(needle))
        );
    }
    assert!(
        diags
            .iter()
            .all(|d| !(d.rule_id == "GF072" && d.path.as_str() == "crates/ui/src/pages/clean.rs"))
    );
    Ok(())
}

#[test]
fn rule5_enforces_cargo_manifest_crate_dag_boundaries() -> Res {
    let mut cfg = Config::strict_defaults();
    cfg.boundaries.push(BoundaryRule {
        from: String::from("crates/*-domain/Cargo.toml"),
        allow: vec![String::from("*-tokens"), String::from("serde")],
        deny: vec![
            String::from("*-i18n"),
            String::from("*-ui-*"),
            String::from("*-adapters"),
        ],
        reason: String::from("Domain crates may depend only on tokens/serde."),
    });
    let docs = vec![
        parse_pair("crates/vstrem-domain/Cargo.toml", BAD_DOMAIN_CARGO)?,
        parse_pair("crates/clean-domain/Cargo.toml", CLEAN_DOMAIN_CARGO)?,
    ];
    let diags = evaluate_workspace_sorted(&docs, &ProjectContext::default(), &cfg);
    assert!(
        diags
            .iter()
            .any(|d| d.rule_id == "GF072" && d.path.as_str().contains("vstrem-domain/Cargo.toml"))
    );
    assert!(diags.iter().all(|d| !(d.rule_id == "GF072" && d.path.as_str() == "crates/clean-domain/Cargo.toml")));
    Ok(())
}

#[test]
fn rule6_blocks_npm_yarn_in_task_runners() -> Res {
    let cfg = Config::strict_defaults();
    let tf = "version: '3'\ntasks:\n  web:\n    desc: Never run npm here\n    cmds:\n      - npm --prefix web install\n";
    assert_eq!(
        eval_doc("Taskfile.yml", tf, &cfg)?
            .iter()
            .filter(|d| d.message.contains("TOOLCHAIN-PNPM-ONLY"))
            .count(),
        1
    );
    for (p, s) in [
        ("Justfile", "build:\n  yarn --cwd app build\n"),
        ("Makefile", "build:\n\t@npm --prefix frontend ci\n"),
    ] {
        assert!(
            eval_doc(p, s, &cfg)?
                .iter()
                .any(|d| d.message.contains("TOOLCHAIN-PNPM-ONLY"))
        );
    }
    let clean_tf = "version: '3'\ntasks:\n  web:\n    cmds:\n      - pnpm --dir web install\n";
    assert!(
        eval_doc("Taskfile.yml", clean_tf, &cfg)?
            .iter()
            .all(|d| !d.message.contains("TOOLCHAIN-PNPM-ONLY"))
    );
    Ok(())
}

#[test]
fn rule6_blocks_curl_wget_and_unscoped_rust_commands() -> Res {
    let cfg = Config::strict_defaults();
    let curl_src =
        "use std::process::Command;\npub fn fetch() { let _ = Command::new(\"curl\"); }\n";
    let curl_diags = eval_doc("src/icon_painter.rs", curl_src, &cfg)?;
    assert!(
        curl_diags
            .iter()
            .any(|d| d.message.contains("RUST-FORBIDDEN-SUBPROCESS"))
    );
    assert!(
        curl_diags
            .iter()
            .any(|d| d.message.contains("RUST-UNSCOPED-COMMAND"))
    );

    let mut scoped_cfg = Config::strict_defaults();
    scoped_cfg.architecture.process_allowed_globs = vec![String::from("crates/media-adapter/**")];
    let ffmpeg_src =
        "use std::process::Command;\npub fn run() -> Command { Command::new(\"ffmpeg\") }\n";
    let allowed = eval_doc(
        "crates/media-adapter/src/transcoder.rs",
        ffmpeg_src,
        &scoped_cfg,
    )?;
    assert!(
        allowed
            .iter()
            .all(|d| !d.message.contains("RUST-UNSCOPED-COMMAND"))
    );
    Ok(())
}

#[test]
fn rule7_blocks_mutants_skip_in_pure_crates_and_oversized_agents_assets_unless_lfs() -> Res {
    let mut cfg = Config::strict_defaults();
    cfg.architecture.io_allowed_crates = BTreeSet::from([String::from("io-adapter")]);
    let skip_src = "// mutants-skip-reason: invokes external ffmpeg binary directly\n#[mutants::skip]\npub fn spawn_io() {}\n";
    assert!(
        eval_doc("crates/domain/src/calc.rs", skip_src, &cfg)?
            .iter()
            .any(|d| d.rule_id == "GF070")
    );
    assert!(
        eval_doc("crates/io-adapter/src/runner.rs", skip_src, &cfg)?
            .iter()
            .all(|d| d.rule_id != "GF070")
    );

    let root = make_temp_dir("lfs_assets")?;
    fs::write(
        root.join("garde-fou.toml"),
        "schema_version = 1\n[domains]\nmax_asset_bytes = 1024\n[paths]\nignore_paths = [\".agents/**\"]\n[scanners]\nsecrets = \"off\"\nvulns = \"off\"\n[agents]\nsync_policy = \"off\"\n",
    )?;
    fs::create_dir_all(root.join(".agents/design-ref"))?;
    fs::write(root.join(".agents/design-ref/mockup.png"), vec![0_u8; 4096])?;
    let opts = CheckOptions {
        scope: ScanScope::All,
        no_cache: true,
        ..CheckOptions::default()
    };
    let report = run_check_with_options(&root, &opts)?;
    assert!(
        report
            .diagnostics
            .iter()
            .any(|d| d.rule_id == "GF064"
                && d.path.as_str().contains(".agents/design-ref/mockup.png"))
    );

    fs::write(
        root.join(".gitattributes"),
        "*.png filter=lfs diff=lfs merge=lfs -text\n",
    )?;
    let report_lfs = run_check_with_options(&root, &opts)?;
    assert!(report_lfs.diagnostics.iter().all(|d| d.rule_id != "GF064"));
    fs::remove_dir_all(&root)?;
    Ok(())
}

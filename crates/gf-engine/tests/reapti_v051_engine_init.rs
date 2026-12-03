//! Non-regression tests for v0.5.1 reapti engine/init/config fixes (#1, #4, #9).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use gf_core::{FeatureId, FrameworkId, LanguageId, ScannerPolicy};
use gf_engine::config_loader::load_workspace_config;
use gf_engine::{CheckOptions, InitRequest, ScanScope, run_check_with_options, run_init};

type Res = Result<(), Box<dyn std::error::Error>>;

fn fresh_dir(label: &str) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "garde-reapti-v051-{label}-{}-{nanos}",
        std::process::id()
    ));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn issue_1_init_adoption_skips_starter_files() -> Res {
    let existing = fresh_dir("adopt")?;
    fs::create_dir_all(existing.join("src/components/atoms"))?;
    fs::create_dir_all(existing.join(".husky"))?;
    fs::create_dir_all(existing.join(".github/workflows"))?;
    fs::write(existing.join("package.json"), "{\"name\":\"reapti\"}\n")?;
    fs::write(existing.join("src/index.ts"), "export const v = 1;\n")?;
    fs::write(
        existing.join(".github/workflows/ci.yml"),
        "name: CI\njobs:\n  check:\n    steps:\n      - run: garde check\n",
    )?;

    let mut req = InitRequest::for_path(existing.clone());
    req.languages = BTreeSet::from([LanguageId::TypeScript]);
    req.features = BTreeSet::from([
        FeatureId::Ui,
        FeatureId::PandaCss,
        FeatureId::I18n,
        FeatureId::Storybook,
        FeatureId::CiGithub,
    ]);
    req.frameworks = BTreeSet::from([FrameworkId::React]);
    run_init(&req)?;

    for unwanted in [
        "src/App.tsx",
        "src/components/atoms/ActionButton.tsx",
        "styles/tokens.css",
        "locales/en.json",
        "assets/logo.svg",
        "lefthook.yml",
        ".github/workflows/garde-fou.yml",
        "tests/index.test.ts",
    ] {
        assert!(
            !existing.join(unwanted).exists(),
            "adoption mode should not create `{unwanted}`"
        );
    }
    assert!(existing.join("garde-fou.toml").is_file());
    fs::remove_dir_all(&existing)?;
    Ok(())
}

#[test]
fn issue_1_greenfield_storybook_action_button_has_no_gf021() -> Res {
    let fresh = fresh_dir("storybook-clean")?;
    let mut sb_req = InitRequest::for_path(fresh.clone());
    sb_req.languages = BTreeSet::from([LanguageId::TypeScript]);
    sb_req.features = BTreeSet::from([FeatureId::Storybook, FeatureId::Ui, FeatureId::TaskRunner]);
    sb_req.frameworks = BTreeSet::from([FrameworkId::React]);
    run_init(&sb_req)?;
    let taskfile = fs::read_to_string(fresh.join("Taskfile.yml"))?;
    assert!(taskfile.contains("storybook:"));
    assert!(taskfile.contains("storybook:build:"));
    let cfg_path = fresh.join("garde-fou.toml");
    let toml = fs::read_to_string(&cfg_path)?
        .replace("ignore_paths = []", "ignore_paths = [\"**/*.stories.tsx\"]");
    fs::write(&cfg_path, toml)?;
    let rep = run_check_with_options(&fresh, &CheckOptions::new(ScanScope::All, true))?;
    assert!(
        !rep.diagnostics.iter().any(|d| d.rule_id == "GF021"),
        "unexpected GF021 in starter templates: {:#?}",
        rep.diagnostics
    );
    fs::remove_dir_all(&fresh)?;
    Ok(())
}

#[test]
fn issue_4_ignore_paths_preserves_gf076_companions_and_gf064_asset_references() -> Res {
    let dir = fresh_dir("ignore-graph")?;
    fs::create_dir_all(dir.join("src/components/atoms"))?;
    fs::create_dir_all(dir.join("src/styles"))?;
    fs::create_dir_all(dir.join("public"))?;

    fs::write(
        dir.join("garde-fou.toml"),
        "schema_version = 1\n[project]\nlanguages = [\"typescript\"]\nfeatures = [\"storybook\"]\nframeworks = [\"react\"]\n\
         [paths]\nignore_paths = [\"**/*.stories.tsx\", \"src/styles/**\"]\n",
    )?;
    fs::write(
        dir.join("src/components/atoms/Pill.tsx"),
        "export function Pill() { return <span>ok</span>; }\n",
    )?;
    fs::write(
        dir.join("src/components/atoms/Pill.stories.tsx"),
        "export default { title: 'Atoms/Pill' };\n",
    )?;
    fs::write(
        dir.join("src/styles/map.css"),
        ".map { background-image: url('/lyon-dark.svg'); }\n",
    )?;
    fs::write(
        dir.join("public/lyon-dark.svg"),
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\"><circle cx=\"5\" cy=\"5\" r=\"4\"/></svg>\n",
    )?;

    let rep = run_check_with_options(&dir, &CheckOptions::new(ScanScope::All, true))?;
    assert!(
        !rep.diagnostics
            .iter()
            .any(|d| d.rule_id == "GF076" && d.message.contains("Pill.stories.tsx")),
        "unexpected GF076 missing story: {:#?}",
        rep.diagnostics
    );
    assert!(
        !rep.diagnostics
            .iter()
            .any(|d| d.rule_id == "GF064" && d.message.contains("lyon-dark.svg")),
        "unexpected GF064 orphan asset: {:#?}",
        rep.diagnostics
    );
    fs::remove_dir_all(&dir)?;
    Ok(())
}

#[test]
fn issue_9_strict_tools_respects_off_policies_and_declared_languages() -> Res {
    let dir = fresh_dir("strict-tools")?;
    fs::create_dir_all(dir.join("src"))?;
    fs::write(
        dir.join("garde-fou.toml"),
        "schema_version = 1\n[project]\nlanguages = [\"typescript\"]\n\
         [scanners]\nsecrets = \"off\"\nvulns = \"off\"\n\
         [tools.css]\nstylelint = \"off\"\n\
         [tools.toml]\ntaplo = \"off\"\n\
         [tools.yaml]\nyamllint = \"off\"\n\
         [tools.markdown]\nrumdl = \"off\"\n\
         [tools.typescript]\noxlint = \"off\"\nbiome = \"off\"\ntsc = \"off\"\n\
         [clean_code]\nexempt_react_props = true\n",
    )?;
    let cfg = load_workspace_config(&dir)?.analyzer;
    assert_eq!(cfg.tools.css.stylelint, ScannerPolicy::Off);
    assert_eq!(cfg.tools.toml.taplo, ScannerPolicy::Off);
    assert_eq!(cfg.tools.yaml.yamllint, ScannerPolicy::Off);
    assert_eq!(cfg.tools.markdown.rumdl, ScannerPolicy::Off);

    fs::write(dir.join("README.md"), "# Demo\n")?;
    fs::write(dir.join("ci.yml"), "name: demo\n")?;
    fs::write(dir.join("src/index.ts"), "export const ok = 1;\n")?;
    let mut opts = CheckOptions::new(ScanScope::All, true);
    opts.strict_tools = true;
    let rep = run_check_with_options(&dir, &opts)?;
    let gf043: Vec<_> = rep
        .diagnostics
        .iter()
        .filter(|d| d.rule_id == "GF043")
        .collect();
    assert!(gf043.is_empty(), "unexpected GF043: {gf043:#?}");
    fs::remove_dir_all(&dir)?;
    Ok(())
}

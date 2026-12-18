//! Positive and negative unit tests for Red-Team Rust Guardrails (Rules 1–4):
//! - Rule 1: `RUST-TEXTUAL-NUMERIC-CAST` & `RUST-DEBUG-FORMAT-SERIALIZATION`
//! - Rule 2: Hardened `GF076` Rust tautology & struct-literal-echo detection
//! - Rule 3: `GF001` module naming hygiene (anti-saucissonnage)
//! - Rule 4: `GF060` `FORME-RUST-TOKEN-LEAK` in Rust UI workspaces.

use gf_core::{
    Config, EMBEDDED_GARDE_FOU_SKILL, FeatureId, LanguageId, ProjectContext, RepoPath,
    WorkspaceArchetype, compose_agents_managed_block,
};
use gf_parsers::parse_source;
use gf_rules::evaluate_document;

type Res = Result<(), Box<dyn std::error::Error>>;

const BAD_ALIBI_TESTS: &str = r"
struct Foo { a: u32, b: u32 }
#[cfg(test)]
mod tests {
    use super::Foo;
    #[test] fn compiles() { assert_eq!(std::mem::size_of::<u32>(), 4); }
    #[test] fn literal_math() { assert_eq!(2 + 2, 4); }
    #[test] fn struct_echo() { let s = Foo { a: 1, b: 2 }; assert_eq!(s.a, 1); }
    #[tokio::test] async fn async_echo() { let s = Foo { a: 3, b: 4 }; assert_eq!(s.b, 4); }
}
";

const GOOD_DOMAIN_TESTS: &str = r"
struct Foo { a: u32, b: u32 }
impl Foo {
    const fn new(a: u32, b: u32) -> Self { Self { a, b } }
    const fn sum(&self) -> u32 { self.a + self.b }
}
#[cfg(test)]
mod tests {
    use super::Foo;
    #[test] fn ctor_sets_fields() { let s = Foo::new(1, 2); assert_eq!(s.a, 1); }
    #[test] fn sum_adds_fields() { let s = Foo { a: 2, b: 5 }; assert_eq!(s.sum(), 7); }
    #[tokio::test] async fn async_calls_domain() { assert_eq!(Foo::new(3, 4).sum(), 7); }
}
";

fn eval_rust(
    path: &str,
    src: &str,
    cfg: &Config,
) -> Result<Vec<gf_core::Diagnostic>, Box<dyn std::error::Error>> {
    let rp = RepoPath::new(path)?;
    let doc = parse_source(&rp, src)?;
    Ok(evaluate_document(&doc, cfg))
}

fn assert_rust_rule_pair(path: &str, code: &str, bad: &str, good: &str) -> Res {
    let cfg = Config::strict_defaults();
    let bad_hits = eval_rust(path, bad, &cfg)?
        .into_iter()
        .filter(|d| d.message.contains(code))
        .count();
    assert_eq!(bad_hits, 2, "expected 2 `{code}` hits");
    let clean = eval_rust(path, good, &cfg)?;
    assert!(clean.iter().all(|d| !d.message.contains(code)));
    Ok(())
}

#[test]
fn rule1_blocks_textual_numeric_casts_and_allows_real_parsing() -> Res {
    let bad = concat!(
        "pub fn bad_cast(x: f64, n: u32) -> Result<(usize, f32), std::num::ParseIntError> {\n",
        "    let a = format!(\"{",
        "x:.0}\").parse::<usize>()?;\n",
        "    let b = n.to_string().parse::<f32>().unwrap_or(0.0);\n",
        "    Ok((a, b))\n}\n",
    );
    let good = r"
pub fn parse_input(raw: &str, n: u32) -> Option<(u32, usize)> {
    Some((raw.trim().parse::<u32>().ok()?, usize::try_from(n).ok()?))
}
";
    assert_rust_rule_pair("src/converter.rs", "RUST-TEXTUAL-NUMERIC-CAST", bad, good)
}

#[test]
fn rule1_blocks_prod_debug_format_and_allows_diagnostics_errors_and_tests() -> Res {
    let bad = concat!(
        "pub fn serialize_state(state: &u32) -> String {\n",
        "    let a = format!(\"{",
        "state:?}\");\n",
        "    let b = format!(\"{",
        ":?}\", state);\n",
        "    format!(\"{a}:{b}\")\n}\n",
    );
    let good = concat!(
        "pub fn handle(x: u32) -> Result<String, String> {\n",
        "    tracing::debug!(\"{",
        "x:?}\");\n",
        "    log::warn!(\"{}\", format!(\"{",
        "x:?}\"));\n",
        "    if x == 0 { return Err(format!(\"invalid: {",
        "x:?}\")); }\n",
        "    Ok(format!(\"{x}\"))\n}\n",
        "#[cfg(test)]\nmod tests {\n",
        "    #[test] fn check_fmt() { assert!(format!(\"{",
        ":?}\", super::handle(1)).contains(\"1\")); }\n}\n",
    );
    assert_rust_rule_pair(
        "src/protocol.rs",
        "RUST-DEBUG-FORMAT-SERIALIZATION",
        bad,
        good,
    )
}

#[test]
fn rule2_blocks_tautological_alibi_tests_and_allows_real_domain_tests() -> Res {
    let cfg = Config::strict_defaults();
    let bad_diags = eval_rust("src/model.rs", BAD_ALIBI_TESTS, &cfg)?;
    assert_eq!(bad_diags.iter().filter(|d| d.rule_id == "GF076").count(), 4);
    let clean = eval_rust("src/model.rs", GOOD_DOMAIN_TESTS, &cfg)?;
    assert!(clean.iter().all(|d| d.rule_id != "GF076"));
    Ok(())
}

#[test]
fn rule3_blocks_catchall_module_names_and_allows_semantic_and_test_helpers() -> Res {
    let cfg = Config::strict_defaults();
    let body = "pub const fn value() -> u32 { 42 }\n";
    for bad_path in [
        "src/shaders_aux.rs",
        "crates/ui/src/pages_batch_b_helpers.rs",
        "src/foo_utils.rs",
        "src/bar_util.rs",
        "src/baz_misc.rs",
        "src/scratch_tmp.rs",
        "src/items_batch_1.rs",
        "src/foo_helpers/mod.rs",
    ] {
        assert!(
            eval_rust(bad_path, body, &cfg)?
                .iter()
                .any(|d| d.rule_id == "GF001")
        );
    }
    for ok_path in [
        "src/shader_uniforms.rs",
        "src/batch_processor.rs",
        "tests/common/mod.rs",
        "tests/ui_helpers.rs",
    ] {
        assert!(
            eval_rust(ok_path, body, &cfg)?
                .iter()
                .all(|d| d.rule_id != "GF001")
        );
    }
    Ok(())
}

#[test]
fn rule4_blocks_rust_ui_raw_colors_and_allows_tokens_theme_and_adapters() -> Res {
    let mut cfg = Config::strict_defaults();
    cfg.project.features.insert(FeatureId::Ui);
    cfg.domains.forme_adapter_globs = vec![String::from("crates/ui-egui/src/projection/**")];
    let raw_ui = r##"
pub fn paint() {
    let _a = egui::Color32::from_gray(140);
    let _b = Color32::from_rgb(10, 20, 30);
    let _c = ratatui::style::Color::Rgb(255, 0, 0);
    let _d = wgpu::Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
    let _e = set_fill("#ff00aa");
}
"##;
    let blocked = eval_rust("crates/ui-egui/src/panel.rs", raw_ui, &cfg)?;
    let leaks = blocked
        .iter()
        .filter(|d| d.rule_id == "GF060" && d.message.contains("FORME-RUST-TOKEN-LEAK"))
        .count();
    assert_eq!(leaks, 5);
    for exempt in [
        "crates/app-tokens/src/palette.rs",
        "crates/app-theme/src/dark.rs",
        "crates/ui-egui/src/projection/egui_colors.rs",
    ] {
        assert!(
            eval_rust(exempt, raw_ui, &cfg)?
                .iter()
                .all(|d| !d.message.contains("FORME-RUST-TOKEN-LEAK"))
        );
    }
    let non_ui = eval_rust(
        "crates/ui-egui/src/panel.rs",
        raw_ui,
        &Config::strict_defaults(),
    )?;
    assert!(
        non_ui
            .iter()
            .all(|d| !d.message.contains("FORME-RUST-TOKEN-LEAK"))
    );
    Ok(())
}

#[test]
fn rule8_sync_templates_and_skill_document_all_redteam_guardrails() {
    let mut ctx = ProjectContext {
        archetype: WorkspaceArchetype::Software,
        ..ProjectContext::default()
    };
    ctx.languages.insert(LanguageId::Rust);
    ctx.features.insert(FeatureId::Ui);
    let block = compose_agents_managed_block(&ctx, &Config::strict_defaults(), &[]);
    for kw in [
        "RUST-TEXTUAL-NUMERIC-CAST",
        "RUST-DEBUG-FORMAT-SERIALIZATION",
        "FORME-RUST-TOKEN-LEAK",
        "mutants::skip",
        "Git LFS",
    ] {
        assert!(block.contains(kw), "missing `{kw}` in AGENTS.md template");
    }
    for kw in [
        "RUST-TEXTUAL-NUMERIC-CAST",
        "FORME-RUST-TOKEN-LEAK",
        "Taskfile.yml",
    ] {
        assert!(
            EMBEDDED_GARDE_FOU_SKILL.contains(kw),
            "missing `{kw}` in SKILL.md"
        );
    }
}

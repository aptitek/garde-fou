//! TDD unit tests for `[rust.arch_bans]` TOML config loading and `cargo metadata` JSON ingestion.

use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use gf_core::{CargoMetadata, Validation};
use gf_engine::load_workspace_config;
use gf_rules::check_rust_arch_bans;

fn temp_dir(tag: &str) -> Result<std::path::PathBuf, Box<dyn std::error::Error>> {
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let dir = std::env::temp_dir().join(format!("gf_arch_bans_{tag}_{nanos}"));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
fn loads_rust_arch_bans_and_prod_test_limits_from_toml() -> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("toml")?;
    fs::write(
        dir.join("garde-fou.toml"),
        r#"
schema_version = 1

[limits]
max_lines = 260
max_prod_lines = 200
max_test_lines = 400

[rust.arch_bans]
vstrem-camd = ["egui", "wgpu", "gltf", "gilrs"]
"#,
    )?;
    let loaded = load_workspace_config(&dir)?;
    fs::remove_dir_all(&dir)?;

    assert_eq!(loaded.analyzer.limits.max_file_lines, 260);
    assert_eq!(loaded.analyzer.limits.max_prod_lines, Some(200));
    assert_eq!(loaded.analyzer.limits.max_test_lines, Some(400));
    assert_eq!(
        loaded.analyzer.rust.arch_bans.get("vstrem-camd"),
        Some(&vec![
            String::from("egui"),
            String::from("wgpu"),
            String::from("gltf"),
            String::from("gilrs"),
        ])
    );
    Ok(())
}

#[test]
fn deserializes_cargo_metadata_json_and_detects_banned_chain()
-> Result<(), Box<dyn std::error::Error>> {
    let raw_json = r#"{
        "workspace_root": "/ws",
        "workspace_members": ["camd#0.1.0"],
        "packages": [
            {"id": "camd#0.1.0", "name": "vstrem-camd", "version": "0.1.0", "manifest_path": "/ws/crates/vstrem-camd/Cargo.toml"},
            {"id": "adp#0.1.0", "name": "vstrem-adapters", "version": "0.1.0", "manifest_path": "/ws/crates/vstrem-adapters/Cargo.toml"},
            {"id": "egui#0.29.0", "name": "egui", "version": "0.29.0", "manifest_path": "/cargo/egui/Cargo.toml"}
        ],
        "resolve": {
            "nodes": [
                {"id": "camd#0.1.0", "deps": [{"name": "vstrem_adapters", "pkg": "adp#0.1.0", "dep_kinds": [{"kind": null, "target": null}]}]},
                {"id": "adp#0.1.0", "deps": [{"name": "egui", "pkg": "egui#0.29.0", "dep_kinds": [{"kind": null, "target": null}]}]}
            ]
        }
    }"#;
    let meta: CargoMetadata = serde_json::from_str(raw_json)?;
    let mut bans = std::collections::BTreeMap::new();
    bans.insert(String::from("vstrem-camd"), vec![String::from("egui")]);
    let Validation::Invalid(diags) = check_rust_arch_bans(&meta, &bans) else {
        return Err("expected violation".into());
    };
    assert_eq!(diags.len(), 1);
    assert!(
        diags[0]
            .message
            .contains("vstrem-camd -> vstrem-adapters -> egui")
    );
    Ok(())
}

#[test]
fn pipeline_reports_stale_forme_adapter_and_ignore_globs_against_disk()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = temp_dir("stale_globs")?;
    fs::create_dir_all(dir.join("src"))?;
    fs::create_dir_all(dir.join("ignored"))?;
    fs::write(dir.join("src/lib.rs"), "pub fn ok() -> u32 { 1 }\n")?;
    fs::write(dir.join("ignored/skip.rs"), "pub fn skipped() {}\n")?;
    fs::write(
        dir.join("garde-fou.toml"),
        r#"
schema_version = 1

[project]
languages = ["rust"]

[domains]
forme_adapter_globs = ["**/preview_viewport.rs"]

[paths]
ignore_paths = ["ignored/**", "ghost/missing.rs"]

[scanners]
secrets = "off"
vulns = "off"

[agents]
sync_policy = "off"
"#,
    )?;
    let report = gf_engine::run_check_with_options(&dir, &gf_engine::CheckOptions::default())?;
    fs::remove_dir_all(&dir)?;

    let stale: Vec<_> = report
        .diagnostics
        .iter()
        .filter(|d| d.message.contains("stale-config-glob"))
        .collect();
    assert_eq!(stale.len(), 2, "unexpected diagnostics: {stale:?}");
    assert!(
        stale
            .iter()
            .any(|d| d.message.contains("preview_viewport.rs"))
    );
    assert!(stale.iter().any(|d| d.message.contains("ghost/missing.rs")));
    Ok(())
}

//! TDD unit tests for pure `[rust.arch_bans]` transitive dependency graph resolution (`GF072`).

use std::collections::BTreeMap;

use gf_core::{
    CargoDepKindInfo, CargoMetadata, CargoNodeDep, CargoPackage, CargoResolve, CargoResolveNode,
    Validation,
};
use gf_rules::check_rust_arch_bans;

fn pkg(id: &str, name: &str, manifest: &str) -> CargoPackage {
    CargoPackage {
        id: String::from(id),
        name: String::from(name),
        manifest_path: String::from(manifest),
    }
}

fn dep(pkg_id: &str, kinds: &[Option<&str>]) -> CargoNodeDep {
    CargoNodeDep {
        pkg: String::from(pkg_id),
        dep_kinds: kinds
            .iter()
            .map(|k| CargoDepKindInfo {
                kind: k.map(String::from),
            })
            .collect(),
    }
}

fn sample_metadata() -> CargoMetadata {
    CargoMetadata {
        workspace_root: String::from("/repo"),
        workspace_members: vec![String::from("camd#0.1"), String::from("adapters#0.1")],
        packages: vec![
            pkg(
                "camd#0.1",
                "vstrem-camd",
                "/repo/crates/vstrem-camd/Cargo.toml",
            ),
            pkg(
                "adapters#0.1",
                "vstrem-adapters",
                "/repo/crates/vstrem-adapters/Cargo.toml",
            ),
            pkg("egui#0.29", "egui", "/cargo/egui/Cargo.toml"),
            pkg("wgpu#22.0", "wgpu", "/cargo/wgpu/Cargo.toml"),
            pkg("criterion#0.5", "criterion", "/cargo/criterion/Cargo.toml"),
            pkg("cc#1.0", "cc", "/cargo/cc/Cargo.toml"),
        ],
        resolve: Some(CargoResolve {
            nodes: vec![
                CargoResolveNode {
                    id: String::from("camd#0.1"),
                    deps: vec![
                        dep("adapters#0.1", &[None]),
                        dep("criterion#0.5", &[Some("dev")]),
                        dep("cc#1.0", &[Some("build")]),
                    ],
                },
                CargoResolveNode {
                    id: String::from("adapters#0.1"),
                    deps: vec![
                        dep("egui#0.29", &[None]),
                        dep("wgpu#22.0", &[Some("dev"), None]),
                    ],
                },
                CargoResolveNode {
                    id: String::from("egui#0.29"),
                    deps: vec![dep("adapters#0.1", &[None])],
                },
            ],
        }),
    }
}

#[test]
fn reports_exact_transitive_chain_and_ignores_dev_or_build_deps()
-> Result<(), Box<dyn std::error::Error>> {
    let meta = sample_metadata();
    let mut bans = BTreeMap::new();
    bans.insert(
        String::from("vstrem-camd"),
        vec![
            String::from("egui"),
            String::from("wgpu"),
            String::from("criterion"),
            String::from("cc"),
            String::from("gilrs"),
        ],
    );

    let Validation::Invalid(mut diags) = check_rust_arch_bans(&meta, &bans) else {
        return Err("expected GF072 diagnostics for banned transitive crates".into());
    };
    diags.sort();
    assert_eq!(diags.len(), 2);
    assert_eq!(diags[0].rule_id, "GF072");
    assert_eq!(diags[0].path.as_str(), "crates/vstrem-camd/Cargo.toml");
    assert!(
        diags[0]
            .message
            .contains("vstrem-camd -> vstrem-adapters -> egui"),
        "unexpected message: {}",
        diags[0].message
    );
    assert!(
        diags[1]
            .message
            .contains("vstrem-camd -> vstrem-adapters -> wgpu"),
        "unexpected message: {}",
        diags[1].message
    );
    Ok(())
}

#[test]
fn empty_bans_or_missing_resolve_returns_valid() {
    let meta = sample_metadata();
    assert_eq!(
        check_rust_arch_bans(&meta, &BTreeMap::new()),
        Validation::Valid(())
    );

    let no_resolve = CargoMetadata {
        resolve: None,
        ..meta
    };
    let mut bans = BTreeMap::new();
    bans.insert(String::from("vstrem-camd"), vec![String::from("egui")]);
    assert_eq!(
        check_rust_arch_bans(&no_resolve, &bans),
        Validation::Valid(())
    );
}

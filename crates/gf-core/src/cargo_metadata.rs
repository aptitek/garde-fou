//! Pure `#![no_std]` Rust workspace architecture ban configuration (`[rust.arch_bans]`, `GF072`)
//! and deserializable `cargo metadata --format-version 1` graph projection types.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Rust-specific workspace architecture policies (`[rust]` in `garde-fou.toml`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RustArchConfig {
    /// Map from workspace member crate name to banned transitive normal dependency crate names (`GF072`).
    #[serde(default)]
    pub arch_bans: BTreeMap<String, Vec<String>>,
}

impl RustArchConfig {
    /// Returns an empty `[rust]` architecture policy with no crate bans.
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            arch_bans: BTreeMap::new(),
        }
    }

    /// Returns `true` when no `[rust.arch_bans]` rules are configured.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.arch_bans.is_empty()
    }

    /// Deterministic fragment for `BLAKE3` cache keys.
    #[must_use]
    pub fn canonical_fragment(&self) -> String {
        let parts: Vec<String> = self
            .arch_bans
            .iter()
            .map(|(member, bans)| {
                let mut sorted = bans.clone();
                sorted.sort();
                sorted.dedup();
                format!("{member}=>[{}]", sorted.join(","))
            })
            .collect();
        format!("rab[{}]", parts.join(";"))
    }
}

/// Pure projection of `cargo metadata --format-version 1` JSON output.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CargoMetadata {
    /// All packages in the resolved workspace and dependency graph.
    #[serde(default)]
    pub packages: Vec<CargoPackage>,
    /// Package IDs belonging to the Cargo workspace.
    #[serde(default)]
    pub workspace_members: Vec<String>,
    /// Resolved dependency graph (`None` if `--no-deps` was passed).
    #[serde(default)]
    pub resolve: Option<CargoResolve>,
    /// Absolute path to the workspace root directory.
    #[serde(default)]
    pub workspace_root: String,
}

/// Package entry in `cargo metadata --format-version 1`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CargoPackage {
    /// Unique opaque package identifier.
    pub id: String,
    /// Package name as declared in `Cargo.toml`.
    pub name: String,
    /// Path to the package's `Cargo.toml` manifest.
    #[serde(default)]
    pub manifest_path: String,
}

/// Resolved dependency graph section in `cargo metadata --format-version 1`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CargoResolve {
    /// Resolved dependency nodes keyed by package ID.
    #[serde(default)]
    pub nodes: Vec<CargoResolveNode>,
}

/// Single package node in `cargo metadata` `resolve.nodes`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CargoResolveNode {
    /// Package ID matching [`CargoPackage::id`].
    pub id: String,
    /// Direct dependency edges from this package.
    #[serde(default)]
    pub deps: Vec<CargoNodeDep>,
}

/// Direct dependency edge in `cargo metadata` `resolve.nodes[*].deps`.
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CargoNodeDep {
    /// Target package ID matching [`CargoPackage::id`].
    pub pkg: String,
    /// Dependency kind descriptors (`kind: None` means normal `[dependencies]`).
    #[serde(default)]
    pub dep_kinds: Vec<CargoDepKindInfo>,
}

/// Dependency kind descriptor (`None` = normal, `Some("dev")` = dev, `Some("build")` = build).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub struct CargoDepKindInfo {
    /// Cargo dependency kind (`null` in JSON for normal dependencies).
    #[serde(default)]
    pub kind: Option<String>,
}

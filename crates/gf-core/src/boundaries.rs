//! Integrity lock policies (`garde.lock`, `GF070`), declarative `[[boundaries]]` (`GF072`),
//! and crate effect-isolation `[architecture]` (`GF078`).

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

pub use crate::cargo_metadata::RustArchConfig;

/// Integrity lock policy (`[integrity]` in `garde-fou.toml`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntegrityConfig {
    /// Require a cryptographically matching `garde.lock` alongside `garde-fou.toml`.
    pub require_lock: bool,
    /// Arbitrary repository-relative paths or globs cryptographically sealed into `garde.lock` (`GF070`).
    #[serde(default)]
    pub locked_paths: Vec<String>,
}

impl IntegrityConfig {
    /// Returns the default integrity policy (`require_lock = false`, empty `locked_paths`).
    #[must_use]
    pub const fn defaults() -> Self {
        Self {
            require_lock: false,
            locked_paths: Vec::new(),
        }
    }

    /// Deterministic fragment for `BLAKE3` cache keys.
    #[must_use]
    pub fn canonical_fragment(&self) -> String {
        let mut sorted = self.locked_paths.clone();
        sorted.sort();
        format!("{}:[{}]", self.require_lock, sorted.join(","))
    }
}

/// Verification state of `garde.lock` relative to `garde-fou.toml` (`GF070`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
pub enum LockStatus {
    /// Neither `garde.lock` nor `require_lock = true` is active.
    #[default]
    NotRequired,
    /// `garde.lock` exists and its `BLAKE3` digest matches `garde-fou.toml`.
    Verified,
    /// `require_lock = true` is active, but `garde.lock` is missing from the workspace root.
    Missing,
    /// `garde.lock` exists, but `garde-fou.toml` was modified without running `garde lock`.
    Tampered {
        /// Digest recorded inside `garde.lock`.
        expected: String,
        /// Actual digest computed from `garde-fou.toml`.
        actual: String,
    },
}

/// Single architectural import boundary rule (`[[boundaries]]` in `garde-fou.toml`, `GF072`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoundaryRule {
    /// Glob matching source files subject to this boundary (e.g. `"crates/gf-core/**"`).
    pub from: String,
    /// Optional closed allow-list of permitted import targets/globs (empty = allow all not denied).
    pub allow: Vec<String>,
    /// Forbidden target globs or module/crate identifiers.
    pub deny: Vec<String>,
    /// Human/agent rationale surfaced in `GF072` remediation output.
    pub reason: String,
}

impl BoundaryRule {
    /// Deterministic string fragment included in `Config::canonical_string`.
    #[must_use]
    pub fn canonical_fragment(&self) -> String {
        format!(
            "({}=>+[{}]-[{}]:{})",
            self.from,
            self.allow.join(","),
            self.deny.join(","),
            self.reason
        )
    }
}

fn s_vec(items: &[&str]) -> Vec<String> {
    items.iter().map(|&s| String::from(s)).collect()
}

fn atomic_layer_rule(from: &str, deny: &[&str], reason: &str) -> BoundaryRule {
    BoundaryRule {
        from: String::from(from),
        allow: Vec::new(),
        deny: s_vec(deny),
        reason: String::from(reason),
    }
}

/// Built-in Atomic Design import hierarchy activated when `FeatureId::Ui` is active (`GF072`).
#[must_use]
pub fn default_atomic_design_boundaries() -> Vec<BoundaryRule> {
    vec![
        atomic_layer_rule(
            "**/atoms/**",
            &[
                "**/molecules/**",
                "**/organisms/**",
                "**/templates/**",
                "**/pages/**",
                "**/routes/**",
                "**/api/**",
                "**/services/**",
                "**/store/**",
            ],
            "Atomic Design: `atoms` must remain stateless leaf UI primitives without importing `molecules`, `organisms`, `templates`, `pages`, or `api`/`services`/`store`.",
        ),
        atomic_layer_rule(
            "**/molecules/**",
            &[
                "**/organisms/**",
                "**/templates/**",
                "**/pages/**",
                "**/routes/**",
                "**/api/**",
                "**/services/**",
            ],
            "Atomic Design: `molecules` compose `atoms` only and must not import `organisms`, `templates`, `pages`, or `api`/`services`.",
        ),
        atomic_layer_rule(
            "**/organisms/**",
            &["**/templates/**", "**/pages/**", "**/routes/**"],
            "Atomic Design: `organisms` must not depend upward on `templates`, `pages`, or `routes`.",
        ),
        atomic_layer_rule(
            "**/templates/**",
            &["**/pages/**", "**/routes/**"],
            "Atomic Design: `templates` must not depend upward on `pages` or `routes`.",
        ),
    ]
}

/// Crate/folder effect-isolation and `#![no_std]` policy (`[architecture]`, `GF078`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchitectureConfig {
    /// Crate names required to declare `#![no_std]` and ban `std::` outside `#[cfg(test)]`.
    pub no_std_crates: BTreeSet<String>,
    /// Crates permitted to import/call I/O primitives (`fs`, `net`, `process`, `env`).
    pub io_allowed_crates: BTreeSet<String>,
    /// Crates permitted to write to `stdout`/`stderr` (`println!`, `eprintln!`, `console.log`, `print`).
    pub console_allowed_crates: BTreeSet<String>,
    /// Explicit adapter file globs permitted to spawn runtime subprocesses (`std::process::Command`).
    #[serde(default)]
    pub process_allowed_globs: Vec<String>,
}

impl ArchitectureConfig {
    /// Empty `[architecture]` policy (unrestricted unless crates are listed).
    #[must_use]
    pub const fn empty() -> Self {
        Self {
            no_std_crates: BTreeSet::new(),
            io_allowed_crates: BTreeSet::new(),
            console_allowed_crates: BTreeSet::new(),
            process_allowed_globs: Vec::new(),
        }
    }

    /// Deterministic fragment for `BLAKE3` cache keys.
    #[must_use]
    pub fn canonical_fragment(&self) -> String {
        let ns: Vec<&str> = self.no_std_crates.iter().map(String::as_str).collect();
        let io: Vec<&str> = self.io_allowed_crates.iter().map(String::as_str).collect();
        let con: Vec<&str> = self
            .console_allowed_crates
            .iter()
            .map(String::as_str)
            .collect();
        format!(
            "arch(ns={},io={},con={},proc={})",
            ns.join(","),
            io.join(","),
            con.join(","),
            self.process_allowed_globs.join(",")
        )
    }
}

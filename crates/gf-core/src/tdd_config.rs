//! TDD Fortress (`[tdd]`, `GF076`) configuration types.

use alloc::collections::BTreeSet;
use alloc::format;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// Optional 1:1 companion file parity gate under `[tdd]` (`GF076`).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum TddParityGate {
    /// Require 1:1 unit test coverage (inline tests or companion test file) per `Code` module.
    CompanionTest,
    /// Require `.stories.tsx` companion per Atomic Design UI component.
    ComponentStories,
}

impl TddParityGate {
    /// Canonical compact token for deterministic cache hashing.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CompanionTest => "companion",
            Self::ComponentStories => "stories",
        }
    }
}

fn default_test_dirs() -> Vec<String> {
    vec![String::from("tests/unit"), String::from("tests")]
}

/// `[tdd]` configuration governing assertion integrity and companion parity (`GF076`).
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TddConfig {
    /// Block tests with zero assertions, tautologies, or weak-only existence checks.
    pub forbid_assertion_free_tests: bool,
    /// Active 1:1 companion test and `.stories` gates.
    pub parity_gates: BTreeSet<TddParityGate>,
    /// Directories searched for non-colocated companion tests (e.g. `tests/unit/<name>.test.tsx`).
    #[serde(default = "default_test_dirs")]
    pub test_dirs: Vec<String>,
}

impl TddConfig {
    /// Strict default TDD configuration (`forbid_assertion_free_tests = true`).
    #[must_use]
    pub fn strict_defaults() -> Self {
        Self {
            forbid_assertion_free_tests: true,
            parity_gates: BTreeSet::new(),
            test_dirs: default_test_dirs(),
        }
    }

    /// Returns `true` when 1:1 companion test files are required (`GF076`).
    #[must_use]
    pub fn require_companion(&self) -> bool {
        self.parity_gates.contains(&TddParityGate::CompanionTest)
    }

    /// Returns `true` when 1:1 `.stories` files are required for UI components (`GF076`).
    #[must_use]
    pub fn require_stories(&self) -> bool {
        self.parity_gates.contains(&TddParityGate::ComponentStories)
    }

    /// Deterministic fragment for `BLAKE3` cache keys.
    #[must_use]
    pub fn canonical_fragment(&self) -> String {
        let gates: Vec<&str> = self.parity_gates.iter().map(|g| g.as_str()).collect();
        format!(
            "tdd(af={},pg={},td={})",
            self.forbid_assertion_free_tests,
            gates.join(","),
            self.test_dirs.join(","),
        )
    }
}

impl Default for TddConfig {
    fn default() -> Self {
        Self::strict_defaults()
    }
}

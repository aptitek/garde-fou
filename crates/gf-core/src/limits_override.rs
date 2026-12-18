//! Scoped limit and rule override profiles (`[limits.overrides."<glob>"]`).

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

use crate::glob::glob_matches;
pub(crate) use crate::path::RepoPath;

/// Quantitative SRP, complexity, struct-boolean, and DRY clone thresholds.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LimitsConfig {
    /// Maximum number of lines allowed in a single source file (`GF001`).
    pub max_file_lines: u32,
    /// Maximum number of effective (non-blank) lines allowed per function or method (`GF002`).
    pub max_function_lines: u32,
    /// Maximum parameter count allowed per callable signature (`GF003`).
    pub max_parameters: u32,
    /// Maximum `McCabe` cyclomatic complexity allowed per callable (`GF005`).
    pub max_cyclomatic_complexity: u32,
    /// Maximum cognitive complexity (including nesting penalty) allowed per callable (`GF004`).
    pub max_cognitive_complexity: u32,
    /// Maximum control-flow nesting depth allowed per callable (`GF006`).
    pub max_nesting_depth: u32,
    /// Maximum import declarations allowed in a single file (`GF007`).
    pub max_imports_per_file: u32,
    /// Maximum methods allowed on a single class, trait, or `impl` block (`GF008`).
    pub max_methods_per_type: u32,
    /// Maximum direct `bool` fields allowed on a single `struct` / `class` (`GF009`).
    pub max_struct_bools: u32,
    /// Minimum effective lines before AST clone detection triggers (`GF020`).
    pub min_clone_lines: u32,
    /// Minimum AST node count before AST clone detection triggers (`GF020`).
    pub min_clone_nodes: u32,
    /// Minimum `MinHash` Jaccard similarity percentage (`0..=100`) for Type-3 clones (`GF020`).
    pub min_clone_similarity_pct: u32,
}

impl LimitsConfig {
    /// Returns Garde-fou's strict zero-debt dogfooding limits.
    #[must_use]
    pub const fn strict_defaults() -> Self {
        Self {
            max_file_lines: 250,
            max_function_lines: 50,
            max_parameters: 4,
            max_cyclomatic_complexity: 10,
            max_cognitive_complexity: 10,
            max_nesting_depth: 4,
            max_imports_per_file: 15,
            max_methods_per_type: 10,
            max_struct_bools: 2,
            min_clone_lines: 15,
            min_clone_nodes: 40,
            min_clone_similarity_pct: 85,
        }
    }
}

impl Default for LimitsConfig {
    fn default() -> Self {
        Self::strict_defaults()
    }
}

/// Per-scope limit relaxation and optional rule suppression (`[limits.overrides."<glob>"]`).
#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LimitOverride {
    /// Override `max_file_lines` (`GF001`) for matching paths.
    #[serde(default)]
    pub max_file_lines: Option<u32>,
    /// Override `max_function_lines` (`GF002`) for matching paths.
    #[serde(default)]
    pub max_function_lines: Option<u32>,
    /// Override `max_parameters` (`GF003`) for matching paths.
    #[serde(default)]
    pub max_parameters: Option<u32>,
    /// Override `max_cyclomatic_complexity` (`GF005`) for matching paths.
    #[serde(default)]
    pub max_cyclomatic_complexity: Option<u32>,
    /// Override `max_cognitive_complexity` (`GF004`) for matching paths.
    #[serde(default)]
    pub max_cognitive_complexity: Option<u32>,
    /// Override `max_nesting_depth` (`GF006`) for matching paths.
    #[serde(default)]
    pub max_nesting_depth: Option<u32>,
    /// Override `max_imports_per_file` (`GF007`) for matching paths.
    #[serde(default)]
    pub max_imports_per_file: Option<u32>,
    /// Override `max_methods_per_type` (`GF008`) for matching paths.
    #[serde(default)]
    pub max_methods_per_type: Option<u32>,
    /// Override `max_struct_bools` (`GF009`) for matching paths.
    #[serde(default)]
    pub max_struct_bools: Option<u32>,
    /// Rule IDs (e.g. `["GF064", "GF073"]`) disabled on matching paths.
    #[serde(default, alias = "allow_rules")]
    pub disabled_rules: Vec<String>,
}

impl LimitOverride {
    /// Applies any configured numeric threshold overrides onto `base`.
    #[must_use]
    pub const fn apply_to(&self, base: LimitsConfig) -> LimitsConfig {
        LimitsConfig {
            max_file_lines: match self.max_file_lines {
                Some(v) => v,
                None => base.max_file_lines,
            },
            max_function_lines: match self.max_function_lines {
                Some(v) => v,
                None => base.max_function_lines,
            },
            max_parameters: match self.max_parameters {
                Some(v) => v,
                None => base.max_parameters,
            },
            max_cyclomatic_complexity: match self.max_cyclomatic_complexity {
                Some(v) => v,
                None => base.max_cyclomatic_complexity,
            },
            max_cognitive_complexity: match self.max_cognitive_complexity {
                Some(v) => v,
                None => base.max_cognitive_complexity,
            },
            max_nesting_depth: match self.max_nesting_depth {
                Some(v) => v,
                None => base.max_nesting_depth,
            },
            max_imports_per_file: match self.max_imports_per_file {
                Some(v) => v,
                None => base.max_imports_per_file,
            },
            max_methods_per_type: match self.max_methods_per_type {
                Some(v) => v,
                None => base.max_methods_per_type,
            },
            max_struct_bools: match self.max_struct_bools {
                Some(v) => v,
                None => base.max_struct_bools,
            },
            ..base
        }
    }

    /// Deterministic fragment for `BLAKE3` cache keys.
    #[must_use]
    pub fn canonical_fragment(&self) -> String {
        let mut rules = self.disabled_rules.clone();
        rules.sort();
        let vals: [Option<u32>; 9] = [
            self.max_file_lines,
            self.max_function_lines,
            self.max_parameters,
            self.max_cyclomatic_complexity,
            self.max_cognitive_complexity,
            self.max_nesting_depth,
            self.max_imports_per_file,
            self.max_methods_per_type,
            self.max_struct_bools,
        ];
        let parts: Vec<String> = vals
            .iter()
            .map(|v| v.map_or_else(|| String::from("-"), |n| format!("{n}")))
            .collect();
        format!("{}/[{}]", parts.join("/"), rules.join(","))
    }
}

/// Returns `true` when `pattern` matches `path` (full path, or basename if `pattern` has no `/`).
fn scope_pattern_matches(pattern: &str, path: &RepoPath) -> bool {
    if glob_matches(pattern, path.as_str()) {
        return true;
    }
    !pattern.contains('/') && glob_matches(pattern, path.file_name())
}

/// Resolves effective [`LimitsConfig`] for `path` by overlaying all matching scope overrides.
#[must_use]
pub fn resolve_limits_for_path(
    base: LimitsConfig,
    overrides: &BTreeMap<String, LimitOverride>,
    path: &RepoPath,
) -> LimitsConfig {
    let mut effective = base;
    for (pattern, ov) in overrides {
        if scope_pattern_matches(pattern, path) {
            effective = ov.apply_to(effective);
        }
    }
    effective
}

/// Returns `true` when `rule_id` is explicitly relaxed in a matching `[limits.overrides]` profile.
#[must_use]
pub fn is_rule_disabled_for_path(
    overrides: &BTreeMap<String, LimitOverride>,
    path: &RepoPath,
    rule_id: &str,
) -> bool {
    overrides.iter().any(|(pattern, ov)| {
        scope_pattern_matches(pattern, path)
            && ov
                .disabled_rules
                .iter()
                .any(|r| r.eq_ignore_ascii_case(rule_id))
    })
}

/// Deterministic canonical string fragment for all `[limits.overrides]` entries.
#[must_use]
pub fn overrides_canonical_fragment(overrides: &BTreeMap<String, LimitOverride>) -> String {
    let parts: Vec<String> = overrides
        .iter()
        .map(|(pat, ov)| format!("{pat}={}", ov.canonical_fragment()))
        .collect();
    format!("lov[{}]", parts.join(";"))
}

//! Strict `serde` TOML sections and merge helpers for fortress rules:
//! `[integrity]`, `[[boundaries]]`, `[clean_code]`, `[tdd]`, `[commit]`, `[agents]`, and `[tools]`.

use std::collections::BTreeSet;

use gf_core::{
    AgentsConfig, BoundaryRule, CleanCodeConfig, CommitConfig, IntegrityConfig, ScannerPolicy,
    TddConfig, TddParityGate, YagniRule, parse_extra_skill_spec,
};
use serde::Deserialize;

pub use crate::config_gates::{
    CoverageSection, MutationSection, SqlSection, parse_coverage_section, parse_mutation_section,
};
pub use crate::config_tools::{ToolsSection, merge_tools};
use crate::types::EngineError;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IntegritySection {
    pub require_lock: Option<bool>,
    pub locked_paths: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BoundarySection {
    pub from: String,
    #[serde(default)]
    pub allow: Vec<String>,
    #[serde(default)]
    pub deny: Vec<String>,
    pub reason: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CleanCodeSection {
    pub max_nested_ternaries: Option<u32>,
    pub max_property_chain: Option<u32>,
    pub max_bool_parameters: Option<u32>,
    pub max_tuple_arity: Option<u32>,
    pub forbid_wildcard_exports: Option<bool>,
    pub forbid_todos: Option<bool>,
    pub forbid_global_tuple_unpacking: Option<bool>,
    pub forbid_single_impl_traits: Option<bool>,
    pub exempt_react_props: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TddSection {
    pub forbid_assertion_free_tests: Option<bool>,
    pub require_companion: Option<bool>,
    pub require_stories: Option<bool>,
    pub test_dirs: Option<Vec<String>>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitSection {
    pub allowed_types: Option<Vec<String>>,
    pub allowed_scopes: Option<Vec<String>>,
    pub max_header_len: Option<usize>,
    pub require_scope: Option<bool>,
    pub min_subject_length: Option<usize>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentsSection {
    pub sync_policy: Option<String>,
    pub remote_skills: Option<bool>,
    pub extra_skills: Option<Vec<String>>,
    pub disabled_skills: Option<Vec<String>>,
}

fn toggle_set_flag<T: Ord>(set: &mut BTreeSet<T>, flag: T, opt: Option<bool>) {
    if opt == Some(true) {
        set.insert(flag);
    } else if opt == Some(false) {
        set.remove(&flag);
    }
}

pub fn merge_integrity(raw: Option<IntegritySection>) -> IntegrityConfig {
    let base = IntegrityConfig::defaults();
    let Some(s) = raw else {
        return base;
    };
    IntegrityConfig {
        require_lock: s.require_lock.unwrap_or(base.require_lock),
        locked_paths: s.locked_paths.unwrap_or(base.locked_paths),
    }
}

pub fn merge_boundaries(raw: Vec<BoundarySection>) -> Vec<BoundaryRule> {
    raw.into_iter()
        .map(|b| BoundaryRule {
            from: b.from,
            allow: b.allow,
            deny: b.deny,
            reason: b.reason,
        })
        .collect()
}

pub fn merge_clean_code(raw: Option<CleanCodeSection>) -> CleanCodeConfig {
    let mut cfg = CleanCodeConfig::strict_defaults();
    let Some(s) = raw else { return cfg };
    cfg.max_nested_ternaries = s.max_nested_ternaries.unwrap_or(cfg.max_nested_ternaries);
    cfg.max_property_chain = s.max_property_chain.unwrap_or(cfg.max_property_chain);
    cfg.max_bool_parameters = s.max_bool_parameters.unwrap_or(cfg.max_bool_parameters);
    cfg.max_tuple_arity = s.max_tuple_arity.unwrap_or(cfg.max_tuple_arity);
    cfg.forbid_todos = s.forbid_todos.unwrap_or(cfg.forbid_todos);
    cfg.forbid_global_tuple_unpacking = s
        .forbid_global_tuple_unpacking
        .unwrap_or(cfg.forbid_global_tuple_unpacking);
    toggle_set_flag(
        &mut cfg.yagni_rules,
        YagniRule::WildcardExports,
        s.forbid_wildcard_exports,
    );
    toggle_set_flag(
        &mut cfg.yagni_rules,
        YagniRule::SingleImplTraits,
        s.forbid_single_impl_traits,
    );
    if let Some(exempt) = s.exempt_react_props {
        cfg.react_props_policy = if exempt {
            gf_core::ReactPropsBoolPolicy::Exempt
        } else {
            gf_core::ReactPropsBoolPolicy::Enforce
        };
    }
    cfg
}

pub fn merge_tdd(raw: Option<TddSection>) -> TddConfig {
    let mut cfg = TddConfig::strict_defaults();
    let Some(s) = raw else {
        return cfg;
    };
    cfg.forbid_assertion_free_tests = s
        .forbid_assertion_free_tests
        .unwrap_or(cfg.forbid_assertion_free_tests);
    toggle_set_flag(
        &mut cfg.parity_gates,
        TddParityGate::CompanionTest,
        s.require_companion,
    );
    toggle_set_flag(
        &mut cfg.parity_gates,
        TddParityGate::ComponentStories,
        s.require_stories,
    );
    if let Some(dirs) = s.test_dirs {
        cfg.test_dirs = dirs;
    }
    cfg
}

pub fn merge_commit(raw: Option<CommitSection>) -> CommitConfig {
    let base = CommitConfig::strict_defaults();
    let Some(s) = raw else {
        return base;
    };
    CommitConfig {
        allowed_types: s.allowed_types.unwrap_or(base.allowed_types),
        allowed_scopes: s.allowed_scopes.unwrap_or(base.allowed_scopes),
        max_header_len: s.max_header_len.unwrap_or(base.max_header_len),
        require_scope: s.require_scope.unwrap_or(base.require_scope),
        min_subject_length: s.min_subject_length.unwrap_or(base.min_subject_length),
    }
}

pub fn merge_agents(raw: Option<AgentsSection>) -> Result<AgentsConfig, EngineError> {
    let base = AgentsConfig::defaults();
    let Some(s) = raw else {
        return Ok(base);
    };
    let sync_policy = match s.sync_policy {
        None => base.sync_policy,
        Some(val) => ScannerPolicy::from_config_str(&val).ok_or_else(|| {
            EngineError::InvalidConfig(format!(
                "invalid `agents.sync_policy` `{val}` (expected `auto`, `required`, or `off`)"
            ))
        })?,
    };
    let extra_skills = s.extra_skills.unwrap_or(base.extra_skills);
    for spec in &extra_skills {
        parse_extra_skill_spec(spec)
            .map_err(|msg| EngineError::InvalidConfig(format!("{msg}: `{spec}`")))?;
    }
    Ok(AgentsConfig {
        sync_policy,
        remote_skills: s.remote_skills.unwrap_or(base.remote_skills),
        extra_skills,
        disabled_skills: s.disabled_skills.unwrap_or(base.disabled_skills),
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArchitectureSection {
    #[serde(rename = "no_std_crates", default)]
    pub no_std: Vec<String>,
    #[serde(rename = "io_allowed_crates", default)]
    pub io_allowed: Vec<String>,
    #[serde(rename = "console_allowed_crates", default)]
    pub console_allowed: Vec<String>,
    #[serde(rename = "process_allowed_globs", default)]
    pub process_allowed: Vec<String>,
}

impl ArchitectureSection {
    #[must_use]
    pub fn into_config(self) -> gf_core::ArchitectureConfig {
        gf_core::ArchitectureConfig {
            no_std_crates: self.no_std.into_iter().collect(),
            io_allowed_crates: self.io_allowed.into_iter().collect(),
            console_allowed_crates: self.console_allowed.into_iter().collect(),
            process_allowed_globs: self.process_allowed,
        }
    }
}

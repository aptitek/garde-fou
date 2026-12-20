//! Pure `#![no_std]` local, workspace-wide, 6-domain, security, governance, and coverage rule engine.
//!
//! Depends exclusively on [`gf_core`] and transforms [`UastDocument`] values,
//! [`ProjectContext`], [`LcovSummary`], and [`Config`] into deterministic [`Diagnostic`]s.

#![no_std]

extern crate alloc;

#[cfg(test)]
extern crate std;

mod academic_workspace_checks;
mod anti_evasion_checks;
mod asset_and_script_checks;
mod atomic_rust_checks;
mod boundary_checks;
mod checks;
mod clone_checks;
mod compiled_import_resolver;
mod docker_checks;
mod docker_instr_checks;
mod domain_checks;
mod format_workspace_checks;
mod governance_checks;
mod i18n_checks;
mod i18n_entropy;
mod import_resolver;
mod kiss_yagni_checks;
mod local_asset_checks;
mod module_naming_checks;
mod mutation_checks;
mod panda_ratchet_checks;
mod process_adapter_checks;
mod rust_arch_bans;
mod rust_import_resolver;
mod security_checks;
mod sql_rls_plsql_checks;
mod sql_workspace_checks;
mod tarjan;
mod tdd_checks;
mod tdd_parity;
mod tool_checks;
mod toolchain_checks;
mod ts_import_resolver;
mod type_and_uast_checks;
mod unity_asmdef_checks;
mod unity_checks;
mod unity_manifest_checks;
mod unity_meta_asmdef;
mod web_edge_workspace_checks;
mod workspace_checks;

use alloc::vec::Vec;
use gf_core::{Config, Diagnostic, ProjectContext, UastDocument, Validation};

use {
    academic_workspace_checks::{check_local_notebook_rules, check_workspace_academic},
    anti_evasion_checks::check_literal_obfuscations,
    asset_and_script_checks::check_workspace_assets_and_scripts,
    boundary_checks::check_architecture_boundaries,
    checks::{check_callables, check_file_metrics, check_syntax_errors},
    clone_checks::check_type2_clones,
    docker_checks::check_docker_feature,
    domain_checks::check_single_file_domains,
    format_workspace_checks::check_workspace_formats,
    i18n_checks::check_workspace_i18n,
    kiss_yagni_checks::{check_local_kiss_yagni_and_bypass, check_single_impl_contracts},
    module_naming_checks::{
        check_file_line_caps, check_flat_prefix_sharding, check_module_naming_hygiene,
    },
    process_adapter_checks::check_local_process_commands,
    security_checks::check_native_secrets,
    sql_workspace_checks::{check_local_sql_destructive_ddl, check_workspace_sql_migrations},
    tarjan::check_dependency_cycles,
    tdd_checks::check_local_test_assertions,
    tdd_parity::check_workspace_tdd,
    tool_checks::{check_local_tool_and_lang_rules, check_workspace_tsconfigs},
    type_and_uast_checks::{check_root_uast, check_types},
    web_edge_workspace_checks::check_workspace_web_edge,
    workspace_checks::check_dead_exports,
};
pub use {
    anti_evasion_checks::check_stale_config_globs,
    checks::SourceLoc,
    governance_checks::{
        check_agentic_governance, check_architecture_purity, check_lock_integrity,
    },
    mutation_checks::evaluate_mutation_summary,
    rust_arch_bans::check_rust_arch_bans,
    security_checks::{evaluate_crap_scores, evaluate_lcov_coverage},
    tarjan::find_scc_cycles,
    tool_checks::convert_external_tool_findings,
};

fn check_local_srp_and_uast(doc: &UastDocument, config: &Config) -> Validation<(), Diagnostic> {
    Validation::<(), Diagnostic>::collect_all([
        check_syntax_errors(doc),
        check_file_line_caps(doc, config),
        check_file_metrics(doc, config),
        check_module_naming_hygiene(doc, config),
        check_callables(doc, config),
        check_types(doc, config),
        check_root_uast(doc, config),
    ])
}

fn check_local_domains_and_fortress(
    doc: &UastDocument,
    config: &Config,
) -> Validation<(), Diagnostic> {
    Validation::<(), Diagnostic>::collect_all([
        check_native_secrets(doc),
        check_single_file_domains(doc, config),
        check_local_kiss_yagni_and_bypass(doc, config),
        check_literal_obfuscations(doc),
        check_local_test_assertions(doc, config),
        check_local_tool_and_lang_rules(doc, config),
        check_local_process_commands(doc, config),
        check_local_notebook_rules(doc, config),
        check_local_sql_destructive_ddl(doc, config),
    ])
}

fn into_sorted_diagnostics(validation: Validation<(), Diagnostic>) -> Vec<Diagnostic> {
    match validation {
        Validation::Valid(()) => Vec::new(),
        Validation::Invalid(mut diagnostics) => {
            diagnostics.sort();
            diagnostics
        }
    }
}

fn filter_disabled_rules(
    validation: Validation<(), Diagnostic>,
    config: &Config,
) -> Validation<(), Diagnostic> {
    if config.limit_overrides.is_empty() {
        return validation;
    }
    match validation {
        Validation::Valid(()) => Validation::Valid(()),
        Validation::Invalid(diags) => Validation::<(), Diagnostic>::from_errors(
            diags
                .into_iter()
                .filter(|d| !config.is_rule_disabled_for(&d.path, &d.rule_id))
                .collect(),
        ),
    }
}

/// Evaluates all pure single-file rules applicatively without short-circuiting.
#[must_use]
pub fn evaluate_document_validated(
    doc: &UastDocument,
    config: &Config,
) -> Validation<(), Diagnostic> {
    let raw = Validation::<(), Diagnostic>::collect_all([
        check_local_srp_and_uast(doc, config),
        check_local_domains_and_fortress(doc, config),
    ]);
    filter_disabled_rules(raw, config)
}

/// Evaluates all pure single-file rules and returns deterministically sorted diagnostics.
#[must_use]
pub fn evaluate_document(doc: &UastDocument, config: &Config) -> Vec<Diagnostic> {
    into_sorted_diagnostics(evaluate_document_validated(doc, config))
}

/// Evaluates all cross-file workspace rules applicatively (`GF020`–`GF021`, `GF030`–`GF034`,
/// `GF062`–`GF065`, `GF071`–`GF072`, `GF075`–`GF076`, `GF078`).
#[must_use]
pub fn evaluate_workspace(
    docs: &[UastDocument],
    ctx: &ProjectContext,
    config: &Config,
) -> Validation<(), Diagnostic> {
    let raw = Validation::<(), Diagnostic>::collect_all([
        check_type2_clones(docs, config),
        check_dead_exports(docs, ctx, config),
        check_docker_feature(docs, ctx),
        check_workspace_i18n(docs, ctx, config),
        check_workspace_assets_and_scripts(docs, ctx, config),
        check_dependency_cycles(docs),
        check_architecture_boundaries(docs, ctx, config),
        check_single_impl_contracts(docs, ctx, config),
        check_workspace_tdd(docs, ctx, config),
        check_workspace_tsconfigs(docs),
        check_workspace_formats(docs),
        check_workspace_sql_migrations(docs),
        check_workspace_web_edge(docs, config),
        panda_ratchet_checks::check_legacy_css_sunset(docs, config),
        panda_ratchet_checks::check_workspace_duplicate_panda_bases(docs),
        check_workspace_academic(docs),
        toolchain_checks::check_workspace_toolchains_and_mern(docs, ctx),
        unity_checks::check_workspace_unity_and_3d(docs, ctx),
        check_flat_prefix_sharding(docs, config),
        check_architecture_purity(docs, config),
    ]);
    filter_disabled_rules(raw, config)
}

/// Convenience wrapper returning sorted workspace-level diagnostics.
#[must_use]
pub fn evaluate_workspace_sorted(
    docs: &[UastDocument],
    ctx: &ProjectContext,
    config: &Config,
) -> Vec<Diagnostic> {
    into_sorted_diagnostics(evaluate_workspace(docs, ctx, config))
}

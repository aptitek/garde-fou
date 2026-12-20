//! Imperative shell orchestrating strict `TOML` config, `garde lock`, `uv`-style `init`,
//! parallel `rayon` analysis, `.garde-fou-cache/v9/` caching, and `SARIF` / `LCOV` gates.

pub mod adapters;
pub mod agents;
mod archetype_detector;
pub mod cache;
pub mod cache_ops;
mod config_fortress;
mod config_gates;
pub mod config_loader;
pub mod config_patcher;
mod config_schema;
mod config_tools;
mod config_tools_compiled;
pub mod context_detector;
pub mod discovery;
mod file_loader;
mod ignored_graph;
pub mod init;
pub mod lockfile;
mod lockfile_paths;
mod runner;
pub mod scaffold;
pub mod scanners;
pub mod sql_context;
mod stale_globs;
pub mod types;
pub mod uninstall;
pub mod unity_dep_graph;
pub mod watch;

use std::path::Path;

use gf_core::{Config, LockStatus, ScannerPolicy};

pub use crate::{
    adapters::{
        AdapterCtx, ExternalAdapter, ResolvedPythonTool, ToolParseError, parse_actionlint_json,
        parse_astro_check_output, parse_biome_json, parse_dclint_json, parse_go_vet_json,
        parse_golangci_lint_json, parse_hadolint_json, parse_html_validate_json, parse_ktlint_json,
        parse_msbuild_diagnostics, parse_mypy_ndjson, parse_oxlint_json,
        parse_psscriptanalyzer_json, parse_pyright_json, parse_ruff_json,
        parse_rumdl_or_markdownlint_json, parse_shellcheck_json, parse_sqlfluff_json,
        parse_sqruff_json, parse_squawk_json, parse_stylelint_json, parse_taplo_output,
        parse_tsc_output, parse_xmllint_output, parse_yamllint_parsable, parse_zizmor_sarif,
        resolve_node_tool, resolve_python_tool, resolve_python_tool_with_uv,
    },
    agents::{
        FileSyncAction, SyncOptions, SyncReport, collect_installed_skill_entries,
        fetcher::SkillsFetchMode, run_sync, verify_agentic_state,
    },
    cache::{ACTIVE_CACHE_SCHEMA, CacheKey, CachedFileArtifact, DiskCache},
    cache_ops::{CacheCleanSummary, CacheReport, cache_clean, cache_prune, cache_status},
    config_loader::{LoadedWorkspaceConfig, load_workspace_config},
    config_patcher::{apply_project_settings, load_project_settings, patch_garde_fou_toml_str},
    context_detector::detect_project_context,
    discovery::discover_files,
    init::{InitReport, InitRequest, run_init, run_init_with_sync_mode},
    lockfile::{
        compute_manifest_blake3_hex, compute_skills_merkle_blake3_hex, verify_garde_lock,
        write_garde_lock,
    },
    scaffold::{InitOutcome, scaffold_config},
    scanners::{
        mutation_ingest::ingest_mutation_json,
        sarif_ingest::{SarifMapping, ingest_sarif_json},
    },
    types::{
        CheckOptions, CheckReport, DEFAULT_CONFIG_FILENAME, EngineError, LOCK_FILENAME, ScanScope,
    },
    uninstall::{
        UninstallAction, UninstallExecReport, UninstallPlan, detect_mise_tool_slug,
        execute_project_eject, execute_self_uninstall, find_secondary_garde_binaries,
        plan_project_eject, plan_self_uninstall,
    },
    watch::{FileStamp, WatchDelta, WorkspaceSnapshot, capture_snapshot, diff_snapshots},
};
use runner::{PipelineEnv, execute_pipeline};

/// Validates `garde-fou.toml` in `root` and writes a cryptographically matching `garde.lock`.
///
/// # Errors
///
/// Returns [`EngineError`] if `garde-fou.toml` is missing, malformed, or `garde.lock` cannot be written.
pub fn run_lock(root: &Path) -> Result<String, EngineError> {
    load_workspace_config(root)?;
    write_garde_lock(root)
}

/// Loads `garde-fou.toml` from `root` and executes parallel + workspace + security analysis.
///
/// # Errors
///
/// Returns [`EngineError`] if configuration loading, discovery, I/O, or parsing fails.
pub fn run_check_with_options(
    root: &Path,
    options: &CheckOptions,
) -> Result<CheckReport, EngineError> {
    let loaded = load_workspace_config(root)?;
    let lock_status = verify_garde_lock(root, loaded.analyzer.integrity.require_lock)?;
    let cache = loaded
        .cache_enabled
        .then(|| DiskCache::new(root, &loaded.cache_dir));
    let env = PipelineEnv {
        root,
        options,
        config: &loaded.analyzer,
        disk_cache: cache.as_ref(),
        lock_status: &lock_status,
        enforce_agentic: true,
    };
    execute_pipeline(&env)
}

/// Runs analysis on `root` using an explicit in-memory [`Config`] without disk caching.
///
/// # Errors
///
/// Returns [`EngineError`] if file discovery, I/O, or parsing fails.
pub fn run_check(
    root: &Path,
    scope: ScanScope,
    config: &Config,
) -> Result<CheckReport, EngineError> {
    let lock_status = if config.integrity.require_lock {
        verify_garde_lock(root, true)?
    } else {
        LockStatus::NotRequired
    };
    let options = CheckOptions::new(scope, true);
    let env = PipelineEnv {
        root,
        options: &options,
        config,
        disk_cache: None,
        lock_status: &lock_status,
        enforce_agentic: config.agents.sync_policy == ScannerPolicy::Required,
    };
    execute_pipeline(&env)
}

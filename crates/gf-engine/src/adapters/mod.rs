//! Tier 3 language ecosystem tool ingestion orchestrator (`GF082` & `GF043`).

mod adapter_table;
mod cargo_metadata_runner;
mod compiled_runners;
pub mod python_runners;
mod tool_resolvers;
pub mod ts_runners;
mod yaml_targets;

use std::collections::BTreeSet;
use std::path::Path;

use gf_core::{
    Config, Diagnostic, FeatureId, Language, LanguageId, ProjectContext, RepoPath, ScannerPolicy,
    UastDocument,
};
pub use gf_parsers::{
    ToolParseError, parse_actionlint_json, parse_astro_check_output, parse_biome_json,
    parse_dclint_json, parse_go_vet_json, parse_golangci_lint_json, parse_hadolint_json,
    parse_html_validate_json, parse_ktlint_json, parse_msbuild_diagnostics, parse_mypy_ndjson,
    parse_oxlint_json, parse_psscriptanalyzer_json, parse_pyright_json, parse_ruff_json,
    parse_rumdl_or_markdownlint_json, parse_shellcheck_json, parse_sqlfluff_json,
    parse_sqruff_json, parse_squawk_json, parse_stylelint_json, parse_taplo_output,
    parse_tsc_output, parse_xmllint_output, parse_yamllint_parsable, parse_zizmor_sarif,
};
use gf_rules::convert_external_tool_findings;
use rayon::prelude::*;

pub use python_runners::{
    ExternalAdapter, ResolvedPythonTool, resolve_pwsh_analyzer, resolve_python_tool,
    resolve_python_tool_with_uv, resolve_system_binary,
};
use tool_resolvers::{
    is_hadolint_config_name, is_pssa_config_name, is_python_config_name, is_shellcheck_config_name,
    is_ts_config_name, resolve_explicit_doc_targets, resolve_staged_targets,
};
pub use ts_runners::resolve_node_tool;
use yaml_targets::{push_format_jobs, push_yaml_compose_ci_jobs};

use crate::scanners::gitleaks::missing_tool_diagnostic;
use crate::types::{CheckOptions, EngineError};

const TS_EXTENSIONS: &[&str] = &["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"];

/// Execution context for Tier 3 language tool adapters (zero tuple-packing).
pub struct AdapterCtx<'a> {
    /// Repository root directory.
    pub root: &'a Path,
    /// Detected + configured project context.
    pub context: &'a ProjectContext,
    /// Optional staged file set when running `garde check --staged`.
    pub staged_filter: Option<&'a BTreeSet<RepoPath>>,
    /// Parsed workspace documents (enabling exact target lists for `shellcheck`/`hadolint`/`pwsh`).
    pub docs: &'a [UastDocument],
    /// CLI check options (`strict_tools`, etc.).
    pub options: &'a CheckOptions,
    /// Validated pure analyzer configuration.
    pub config: &'a Config,
}

fn adapter_strict_eligible(adapter: ExternalAdapter, config: &Config) -> bool {
    if config.project.languages.is_empty() {
        return true;
    }
    let required_lang = match adapter {
        ExternalAdapter::Rumdl | ExternalAdapter::Markdownlint => Some(LanguageId::Markdown),
        ExternalAdapter::Yamllint
        | ExternalAdapter::Dclint
        | ExternalAdapter::Actionlint
        | ExternalAdapter::Zizmor => Some(LanguageId::Yaml),
        ExternalAdapter::Taplo => Some(LanguageId::Toml),
        ExternalAdapter::Stylelint => Some(LanguageId::Css),
        ExternalAdapter::Xmllint => Some(LanguageId::Xml),
        _ => None,
    };
    required_lang.is_none_or(|lang| config.project.languages.contains(&lang))
}

fn effective_policy(configured: ScannerPolicy, strict_tools: bool) -> ScannerPolicy {
    if strict_tools && configured == ScannerPolicy::Auto {
        ScannerPolicy::Required
    } else {
        configured
    }
}

fn resolve_adapter_launcher(
    adapter: ExternalAdapter,
    policy: ScannerPolicy,
    root: &Path,
) -> Option<ResolvedPythonTool> {
    let bin_name = adapter.binary_name();
    if adapter.is_python() {
        return resolve_python_tool(root, bin_name);
    }
    if adapter.is_typescript() {
        if matches!(adapter, ExternalAdapter::Tsc | ExternalAdapter::AstroCheck)
            && policy == ScannerPolicy::Auto
            && root.join("package.json").is_file()
            && !root.join("node_modules").is_dir()
        {
            return None;
        }
        return resolve_node_tool(root, bin_name).map(ResolvedPythonTool::Direct);
    }
    if adapter == ExternalAdapter::PsScriptAnalyzer {
        return resolve_pwsh_analyzer().map(ResolvedPythonTool::Direct);
    }
    resolve_system_binary(bin_name).map(ResolvedPythonTool::Direct)
}

fn run_single_adapter(
    adapter: ExternalAdapter,
    ctx: &AdapterCtx<'_>,
    targets: &[String],
) -> Result<Vec<Diagnostic>, EngineError> {
    let strict = ctx.options.strict_tools && adapter_strict_eligible(adapter, ctx.config);
    let policy = effective_policy(adapter.configured_policy(ctx.config), strict);
    if policy == ScannerPolicy::Off {
        return Ok(Vec::new());
    }
    let tool_name = adapter.tool_kind().as_str();
    let Some(launcher) = resolve_adapter_launcher(adapter, policy, ctx.root) else {
        return if policy == ScannerPolicy::Required {
            Ok(vec![missing_tool_diagnostic(
                tool_name,
                adapter.install_hint(),
            )?])
        } else {
            Ok(Vec::new())
        };
    };

    let args = adapter.build_args(targets);
    let output = launcher.execute(ctx.root, &args)?;
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let payload: &str = if !stdout.trim().is_empty() {
        &stdout
    } else if adapter.reads_stderr_when_stdout_empty() && !stderr.trim().is_empty() {
        &stderr
    } else {
        if !output.status.success() {
            let stderr_summary = stderr
                .lines()
                .find(|l| !l.trim().is_empty())
                .unwrap_or("empty stdout and stderr")
                .trim();
            return Err(EngineError::InvalidConfig(format!(
                "{tool_name} crashed (status {:?}): {stderr_summary}",
                output.status.code()
            )));
        }
        return Ok(Vec::new());
    };
    let findings = adapter
        .parse_output(payload, ctx.root)
        .map_err(|e| EngineError::InvalidConfig(e.to_string()))?;
    Ok(convert_external_tool_findings(&findings))
}

fn push_script_and_docker_jobs(
    ctx: &AdapterCtx<'_>,
    jobs: &mut Vec<(ExternalAdapter, Vec<String>)>,
) {
    if ctx.context.languages.contains(&LanguageId::Shell)
        && let Some(sh_targets) = resolve_explicit_doc_targets(
            ctx.docs,
            ctx.staged_filter,
            Language::Shell,
            is_shellcheck_config_name,
        )
    {
        jobs.push((ExternalAdapter::Shellcheck, sh_targets));
    }
    if ctx.context.languages.contains(&LanguageId::PowerShell)
        && let Some(ps_targets) = resolve_explicit_doc_targets(
            ctx.docs,
            ctx.staged_filter,
            Language::PowerShell,
            is_pssa_config_name,
        )
    {
        jobs.push((ExternalAdapter::PsScriptAnalyzer, ps_targets));
    }
    if ctx.context.features.contains(&FeatureId::Docker)
        && let Some(dk_targets) = resolve_explicit_doc_targets(
            ctx.docs,
            ctx.staged_filter,
            Language::Dockerfile,
            is_hadolint_config_name,
        )
    {
        jobs.push((ExternalAdapter::Hadolint, dk_targets));
    }
}

/// Runs active Tier 3 language tool adapters in parallel, converting findings to `GF082`.
///
/// # Errors
///
/// Returns [`EngineError`] on unexpected process spawn failure, tool crash, or malformed JSON output.
pub fn run_language_tool_adapters(ctx: &AdapterCtx<'_>) -> Result<Vec<Diagnostic>, EngineError> {
    let mut active_jobs: Vec<(ExternalAdapter, Vec<String>)> = Vec::new();
    if ctx.context.languages.contains(&LanguageId::Python)
        && let Some(py_targets) =
            resolve_staged_targets(ctx.staged_filter, &["py"], is_python_config_name)
    {
        for adapter in ExternalAdapter::PYTHON_ALL {
            active_jobs.push((adapter, py_targets.clone()));
        }
    }
    if ctx.context.languages.contains(&LanguageId::TypeScript)
        && let Some(ts_targets) =
            resolve_staged_targets(ctx.staged_filter, TS_EXTENSIONS, is_ts_config_name)
    {
        for adapter in ExternalAdapter::TYPESCRIPT_ALL {
            active_jobs.push((adapter, ts_targets.clone()));
        }
    }
    push_script_and_docker_jobs(ctx, &mut active_jobs);
    if ctx.context.languages.contains(&LanguageId::Yaml) {
        push_yaml_compose_ci_jobs(ctx.docs, ctx.staged_filter, &mut active_jobs);
    }
    push_format_jobs(ctx.docs, ctx.staged_filter, &mut active_jobs);
    let mut all_diags = compiled_runners::run_compiled_language_adapters(ctx)?;
    all_diags.extend(cargo_metadata_runner::run_rust_arch_bans(ctx)?);
    all_diags.extend(crate::stale_globs::audit_stale_config_globs(
        ctx.root, ctx.config,
    )?);
    if active_jobs.is_empty() {
        return Ok(all_diags);
    }

    let batches: Vec<Vec<Diagnostic>> = active_jobs
        .par_iter()
        .map(|(adapter, targets)| run_single_adapter(*adapter, ctx, targets))
        .collect::<Result<Vec<_>, _>>()?;

    all_diags.extend(batches.into_iter().flatten());
    Ok(all_diags)
}

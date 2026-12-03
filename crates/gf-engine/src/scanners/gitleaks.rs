//! External `gitleaks` runner producing unified `GF041` (and `GF043` missing-tool) diagnostics.

use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use gf_core::{Diagnostic, RepoPath, ScannerPolicy, Severity, Span};

use super::gitleaks_ignore::{filter_ignored_gitleaks_diagnostics, render_gitleaks_config_toml};
use super::sarif_ingest::{SarifMapping, ingest_sarif_json};
use crate::types::{EngineError, ScanScope};

static GITLEAKS_SEQ: AtomicU64 = AtomicU64::new(0);

/// Builds a blocking `GF043` diagnostic when a required external scanner binary is missing.
///
/// # Errors
///
/// Returns [`EngineError::InvalidPath`] only if the static fallback path is invalid.
pub fn missing_tool_diagnostic(
    tool_name: &str,
    install_hint: &str,
) -> Result<Diagnostic, EngineError> {
    Ok(Diagnostic {
        rule_id: String::from("GF043"),
        severity: Severity::Error,
        message: format!(
            "required security scanner `{tool_name}` is missing from PATH (policy = `required`)"
        ),
        remediation: String::from(install_hint),
        measured: 1,
        threshold: 0,
        path: RepoPath::new("garde-fou.toml")?,
        span: Span::FIRST,
    })
}

fn probe_gitleaks_installed() -> bool {
    Command::new("gitleaks")
        .arg("version")
        .output()
        .is_ok_and(|out| out.status.success())
}

fn spawn_gitleaks(
    root: &Path,
    scope: ScanScope,
    report_str: &str,
    config_str: Option<&str>,
) -> std::io::Result<Output> {
    let mut cmd = Command::new("gitleaks");
    if scope == ScanScope::StagedOnly {
        cmd.args([
            "git",
            "--pre-commit",
            "--staged",
            "--redact",
            "--no-banner",
            "--report-format",
            "sarif",
            "--report-path",
            report_str,
        ]);
    } else {
        cmd.args([
            "dir",
            ".",
            "--redact",
            "--no-banner",
            "--report-format",
            "sarif",
            "--report-path",
            report_str,
        ]);
    }
    if let Some(cfg) = config_str {
        cmd.args(["--config", cfg]);
    }
    cmd.current_dir(root).output()
}

fn read_and_cleanup_gitleaks_sarif(
    out: &Output,
    report_path: &Path,
) -> Result<Option<String>, EngineError> {
    let status_code = out.status.code();
    let stderr_trimmed = String::from_utf8_lossy(&out.stderr);
    let stderr_msg = stderr_trimmed.trim();

    if !matches!(status_code, Some(0 | 1)) {
        if report_path.is_file() {
            fs::remove_file(report_path)?;
        }
        return Err(EngineError::InvalidConfig(format!(
            "gitleaks failed (status {status_code:?}): {stderr_msg}"
        )));
    }
    if !report_path.is_file() {
        if status_code == Some(1) {
            return Err(EngineError::InvalidConfig(format!(
                "gitleaks exited with status 1 without writing SARIF report: {stderr_msg}"
            )));
        }
        return Ok(None);
    }
    let sarif_text = fs::read_to_string(report_path)?;
    fs::remove_file(report_path)?;
    if sarif_text.trim().is_empty() {
        if status_code == Some(1) {
            return Err(EngineError::InvalidConfig(format!(
                "gitleaks exited with status 1 with an empty SARIF report: {stderr_msg}"
            )));
        }
        return Ok(None);
    }
    Ok(Some(sarif_text))
}

fn invoke_gitleaks_with_ignores(
    root: &Path,
    scope: ScanScope,
    report_path: &Path,
    ignore_paths: &[String],
) -> Result<Output, EngineError> {
    let report_str = report_path.to_string_lossy().into_owned();
    let seq = GITLEAKS_SEQ.fetch_add(1, Ordering::Relaxed);
    let temp_cfg_path = (!root.join(".gitleaks.toml").is_file()).then(|| {
        std::env::temp_dir().join(format!("gf-gitleaks-cfg-{}-{seq}.toml", std::process::id()))
    });
    let cfg_str = if let Some(ref cfg_path) = temp_cfg_path {
        fs::write(cfg_path, render_gitleaks_config_toml(ignore_paths))?;
        Some(cfg_path.to_string_lossy().into_owned())
    } else {
        None
    };
    let out = spawn_gitleaks(root, scope, &report_str, cfg_str.as_deref());
    if let Some(ref cfg_path) = temp_cfg_path
        && cfg_path.is_file()
    {
        fs::remove_file(cfg_path)?;
    }
    Ok(out?)
}

/// Runs `gitleaks` according to `policy` and `scope`, failing closed on crash or missing SARIF.
///
/// # Errors
///
/// Returns [`EngineError`] if spawning `gitleaks` fails, exits outside `0|1`, or writes corrupt SARIF.
pub fn run_gitleaks(
    root: &Path,
    scope: ScanScope,
    policy: ScannerPolicy,
    ignore_paths: &[String],
) -> Result<Vec<Diagnostic>, EngineError> {
    if policy == ScannerPolicy::Off {
        return Ok(Vec::new());
    }
    if !probe_gitleaks_installed() {
        return if policy == ScannerPolicy::Required {
            Ok(vec![missing_tool_diagnostic(
                "gitleaks",
                "Install `gitleaks` via `mise install` (`task setup`) or set `[scanners] secrets = \"auto\"` only in untrusted sandboxes.",
            )?])
        } else {
            Ok(Vec::new())
        };
    }
    if scope == ScanScope::StagedOnly && !root.join(".git").exists() {
        return Ok(Vec::new());
    }
    let seq = GITLEAKS_SEQ.fetch_add(1, Ordering::Relaxed);
    let report_path =
        std::env::temp_dir().join(format!("gf-gitleaks-{}-{seq}.sarif", std::process::id()));
    let out = invoke_gitleaks_with_ignores(root, scope, &report_path, ignore_paths)?;
    let Some(sarif_text) = read_and_cleanup_gitleaks_sarif(&out, &report_path)? else {
        return Ok(Vec::new());
    };
    let diags = ingest_sarif_json(
        &sarif_text,
        root,
        SarifMapping {
            target_rule_id: "GF041",
            fallback_path: "garde-fou.toml",
            remediation: "Revoke the leaked secret immediately, purge it from Git index/history, and load credentials via environment variables.",
        },
    )?;
    Ok(filter_ignored_gitleaks_diagnostics(
        root,
        ignore_paths,
        diags,
    ))
}

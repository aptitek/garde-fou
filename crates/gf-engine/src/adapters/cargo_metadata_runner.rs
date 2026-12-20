//! Imperative shell runner invoking `cargo metadata --format-version 1` for `[rust.arch_bans]` (`GF072`).

use std::process::Command;

use gf_core::{CargoMetadata, Diagnostic, Validation};
use gf_rules::check_rust_arch_bans;

use super::AdapterCtx;
use crate::types::EngineError;

/// Runs `cargo metadata --format-version 1` when `[rust.arch_bans]` is configured and evaluates
/// transitive normal-dependency bans via pure [`check_rust_arch_bans`].
///
/// # Errors
///
/// Returns [`EngineError`] if spawning `cargo` fails or if `cargo metadata` returns invalid JSON.
pub fn run_rust_arch_bans(ctx: &AdapterCtx<'_>) -> Result<Vec<Diagnostic>, EngineError> {
    if ctx.config.rust.is_empty() || !ctx.root.join("Cargo.toml").is_file() {
        return Ok(Vec::new());
    }
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1"])
        .current_dir(ctx.root)
        .output()
        .map_err(EngineError::Io)?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let first_line = stderr
            .lines()
            .find(|l| !l.trim().is_empty())
            .unwrap_or("cargo metadata failed")
            .trim();
        return Err(EngineError::InvalidConfig(format!(
            "cargo metadata failed while evaluating [rust.arch_bans]: {first_line}"
        )));
    }
    let metadata: CargoMetadata = serde_json::from_slice(&output.stdout).map_err(|err| {
        EngineError::InvalidConfig(format!(
            "failed to parse `cargo metadata --format-version 1` JSON: {err}"
        ))
    })?;
    Ok(
        match check_rust_arch_bans(&metadata, &ctx.config.rust.arch_bans) {
            Validation::Valid(()) => Vec::new(),
            Validation::Invalid(diags) => diags,
        },
    )
}

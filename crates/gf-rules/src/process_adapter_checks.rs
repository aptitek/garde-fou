//! Pure `#![no_std]` runtime subprocess adapter authorization evaluator (`GF080` `RUST-UNSCOPED-COMMAND`)
//! and shared I/O adapter path classifier (`GF070` justified `#[mutants::skip]`).

use alloc::format;

use gf_core::{
    Config, Diagnostic, DomainKind, EffectSightingKind, Language, RepoPath, RustViolation,
    UastDocument, Validation, classify_path, glob_matches,
};

use crate::checks::{SourceLoc, rule_error};

fn resolve_src_crate_name(raw_path: &str) -> Option<&str> {
    if let Some(after_crates) = raw_path.strip_prefix("crates/") {
        let (crate_name, rest) = after_crates.split_once('/')?;
        return rest.starts_with("src/").then_some(crate_name);
    }
    raw_path.starts_with("src/").then_some("root")
}

/// Returns `true` when a Rust file is exempt from `FORME-RUST-TOKEN-LEAK` (`*-tokens`, `*-theme`, `forme_adapter_globs`).
#[must_use]
pub fn is_rust_forme_exempt(doc: &UastDocument, config: &Config) -> bool {
    let raw = doc.path.as_str();
    gf_core::is_forme_token_path(&doc.path, &config.domains)
        || glob_matches("crates/*-tokens/**", raw)
        || glob_matches("crates/*-theme/**", raw)
        || glob_matches("**/tokens/**", raw)
        || glob_matches("**/theme/**", raw)
        || config
            .domains
            .forme_adapter_globs
            .iter()
            .any(|g| glob_matches(g, raw))
}

/// Returns `true` when `path` belongs to an authorized I/O or subprocess adapter.
#[must_use]
pub fn is_authorized_io_adapter(path: &RepoPath, config: &Config) -> bool {
    let arch = &config.architecture;
    if !arch.process_allowed_globs.is_empty() {
        return arch
            .process_allowed_globs
            .iter()
            .any(|g| glob_matches(g, path.as_str()));
    }
    if !arch.io_allowed_crates.is_empty() {
        return resolve_src_crate_name(path.as_str())
            .is_some_and(|name| arch.io_allowed_crates.contains(name));
    }
    false
}

/// Evaluates runtime `std::process::Command` / `tokio::process::Command` scoping in Rust `Code` (`GF080`).
#[must_use]
pub fn check_local_process_commands(
    doc: &UastDocument,
    config: &Config,
) -> Validation<(), Diagnostic> {
    if doc.language != Language::Rust
        || classify_path(&doc.path, &config.domains) != DomainKind::Code
        || is_authorized_io_adapter(&doc.path, config)
    {
        return Validation::Valid(());
    }
    let diags = doc
        .effect_sightings
        .iter()
        .filter(|e| e.kind == EffectSightingKind::ProcessCommand)
        .map(|eff| {
            rule_error(
                "GF080",
                format!(
                    "[{}] runtime subprocess `{}` in `{}` is outside authorized adapter globs",
                    RustViolation::UnscopedCommand.code(),
                    eff.detail,
                    doc.path
                ),
                RustViolation::UnscopedCommand.remediation(),
                SourceLoc::new(&doc.path, eff.span),
            )
        })
        .collect();
    Validation::<(), Diagnostic>::from_errors(diags)
}

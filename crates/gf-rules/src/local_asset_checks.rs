//! Pure `#![no_std]` single-file `Asset` domain placement, byte-size ceiling (with Git LFS
//! exemption), and SVG hazard evaluator (`GF064`).

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use gf_core::{Config, Diagnostic, DomainKind, Severity, Span, UastDocument};

use crate::checks::{SourceLoc, rule_error as domain_diag};
use crate::format_workspace_checks::emit_svg_hazards;

/// Evaluates single-file `Asset` placement, `max_asset_bytes` (exempting Git LFS), and SVG hazards (`GF064`).
pub fn check_local_asset(
    doc: &UastDocument,
    domain: DomainKind,
    config: &Config,
    out: &mut Vec<Diagnostic>,
) {
    let Some(asset) = &doc.asset else {
        return;
    };
    if domain != DomainKind::Asset
        && !doc.path.as_str().starts_with(".agents/")
        && !crate::unity_checks::is_unity_3d_asset_dir(doc.path.as_str())
    {
        out.push(domain_diag(
            "GF064",
            format!("static asset `{}` placed outside `Asset` domain", doc.path),
            "Move static media, icons, and fonts into `assets/`, `public/`, or `static/` (`asset_globs`).",
            SourceLoc::new(&doc.path, Span::FIRST),
        ));
    }
    if asset.byte_size > config.domains.max_asset_bytes && !asset.lfs_tracked {
        let kb = u32::try_from(asset.byte_size / 1024)
            .unwrap_or(u32::MAX)
            .max(1);
        let max_kb = u32::try_from(config.domains.max_asset_bytes / 1024).unwrap_or(u32::MAX);
        out.push(Diagnostic {
            rule_id: String::from("GF064"),
            severity: Severity::Error,
            message: format!(
                "asset `{}` is {} bytes (max {}) and is not tracked by Git LFS",
                doc.path, asset.byte_size, config.domains.max_asset_bytes
            ),
            remediation: String::from(
                "Compress/optimize the asset, track it via Git LFS in `.gitattributes`, or raise `domains.max_asset_bytes` explicitly.",
            ),
            measured: kb,
            threshold: max_kb,
            path: doc.path.clone(),
            span: Span::FIRST,
        });
    }
    emit_svg_hazards(&doc.path, &asset.hazards, out);
}

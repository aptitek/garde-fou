//! Reconciles workspace companion (`GF076`) and orphan-asset (`GF064`) diagnostics against
//! files on disk that were excluded from lint analysis by `[paths].ignore_paths`.

use std::fs;
use std::path::Path;

use gf_core::{Config, Diagnostic, ProjectContext, UastDocument};
use gf_rules::evaluate_workspace_sorted;
use globset::{Glob, GlobSet, GlobSetBuilder};
use ignore::WalkBuilder;

const MAX_IGNORED_SCAN_BYTES: u64 = 512 * 1024;

const STORY_EXTS: &[&str] = &["stories.tsx", "stories.ts", "stories.jsx", "stories.js"];

const TEST_EXTS: &[&str] = &[
    "test.ts", "test.tsx", "test.js", "test.jsx", "test.mts", "test.mjs", "spec.ts", "spec.tsx",
    "spec.js", "spec.jsx",
];

fn split_dir_stem(path: &str) -> (&str, &str) {
    let (dir, file) = path.rsplit_once('/').unwrap_or(("", path));
    let stem = file.rsplit_once('.').map_or(file, |(s, _)| s);
    (dir, stem)
}

fn story_exists_in_ignored(root: &Path, comp_path: &str, ignore_set: &GlobSet) -> bool {
    let (dir, stem) = split_dir_stem(comp_path);
    STORY_EXTS.iter().any(|ext| {
        let rel = if dir.is_empty() {
            format!("{stem}.{ext}")
        } else {
            format!("{dir}/{stem}.{ext}")
        };
        ignore_set.is_match(&rel) && root.join(rel).is_file()
    })
}

fn companion_test_exists_in_ignored(
    root: &Path,
    mod_path: &str,
    test_dirs: &[String],
    ignore_set: &GlobSet,
) -> bool {
    let (dir, stem) = split_dir_stem(mod_path);
    let colocated = TEST_EXTS.iter().any(|ext| {
        let rel = if dir.is_empty() {
            format!("{stem}.{ext}")
        } else {
            format!("{dir}/{stem}.{ext}")
        };
        ignore_set.is_match(&rel) && root.join(rel).is_file()
    });
    if colocated {
        return true;
    }
    test_dirs.iter().any(|td| {
        let base = td.trim_end_matches('/');
        TEST_EXTS.iter().any(|ext| {
            let rel = format!("{base}/{stem}.{ext}");
            ignore_set.is_match(&rel) && root.join(rel).is_file()
        }) || {
            let py = format!("{base}/test_{stem}.py");
            ignore_set.is_match(&py) && root.join(py).is_file()
        } || {
            let rs = format!("{base}/{stem}.rs");
            ignore_set.is_match(&rs) && root.join(rs).is_file()
        }
    })
}

fn build_ignore_set(patterns: &[String]) -> Option<GlobSet> {
    if patterns.is_empty() {
        return None;
    }
    let mut builder = GlobSetBuilder::new();
    for pat in patterns {
        if let Ok(glob) = Glob::new(pat) {
            builder.add(glob);
        }
    }
    builder.build().ok()
}

fn collect_ignored_text_blobs(root: &Path, ignore_set: &GlobSet) -> Vec<String> {
    let mut blobs = Vec::new();
    let walker = WalkBuilder::new(root)
        .hidden(false)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(true)
        .build();
    for entry in walker.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Ok(rel) = path.strip_prefix(root) else {
            continue;
        };
        let rel_str = rel.to_string_lossy().replace('\\', "/");
        if !ignore_set.is_match(&rel_str) {
            continue;
        }
        let Ok(meta) = fs::metadata(path) else {
            continue;
        };
        if meta.len() > MAX_IGNORED_SCAN_BYTES {
            continue;
        }
        if let Ok(content) = fs::read_to_string(path) {
            blobs.push(content);
        }
    }
    blobs
}

fn asset_referenced_in_blobs(asset_path: &str, blobs: &[String]) -> bool {
    let stripped = asset_path
        .strip_prefix("public/")
        .or_else(|| asset_path.strip_prefix("static/"))
        .or_else(|| asset_path.strip_prefix("assets/"))
        .unwrap_or(asset_path);
    let basename = asset_path.rsplit('/').next().unwrap_or(asset_path);
    blobs.iter().any(|body| {
        body.contains(asset_path)
            || body.contains(stripped)
            || (basename.len() >= 4 && body.contains(basename))
    })
}

struct IgnoredFilterCtx<'a> {
    root: &'a Path,
    config: &'a Config,
    ignore_set: &'a GlobSet,
    ignored_blobs: &'a [String],
}

fn is_suppressed_by_ignored(d: &Diagnostic, ctx: &IgnoredFilterCtx<'_>) -> bool {
    if d.rule_id == "GF076" && d.message.contains("missing its companion") {
        return story_exists_in_ignored(ctx.root, d.path.as_str(), ctx.ignore_set);
    }
    if d.rule_id == "GF076" && d.message.contains("companion test file") {
        return companion_test_exists_in_ignored(
            ctx.root,
            d.path.as_str(),
            &ctx.config.tdd.test_dirs,
            ctx.ignore_set,
        );
    }
    d.rule_id == "GF064"
        && d.message.starts_with("orphan asset")
        && asset_referenced_in_blobs(d.path.as_str(), ctx.ignored_blobs)
}

/// Evaluates workspace rules and drops false-positive `GF076`/`GF064` diagnostics whose
/// companions or asset references live in `[paths].ignore_paths`.
#[must_use]
pub fn evaluate_workspace_filtered(
    root: &Path,
    docs: &[UastDocument],
    context: &ProjectContext,
    config: &Config,
) -> Vec<Diagnostic> {
    let diags: Vec<Diagnostic> = evaluate_workspace_sorted(docs, context, config)
        .into_iter()
        .chain(crate::unity_dep_graph::check_interproject_unity_deps(
            root, docs,
        ))
        .collect();
    let Some(ignore_set) = build_ignore_set(&config.ignore_paths) else {
        return diags;
    };
    let needs_asset_scan = diags
        .iter()
        .any(|d| d.rule_id == "GF064" && d.message.starts_with("orphan asset"));
    let ignored_blobs = if needs_asset_scan {
        collect_ignored_text_blobs(root, &ignore_set)
    } else {
        Vec::new()
    };
    let ctx = IgnoredFilterCtx {
        root,
        config,
        ignore_set: &ignore_set,
        ignored_blobs: &ignored_blobs,
    };
    diags
        .into_iter()
        .filter(|d| !is_suppressed_by_ignored(d, &ctx))
        .collect()
}

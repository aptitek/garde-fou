//! Pure `#![no_std]` transitive Cargo dependency ban evaluator (`[rust.arch_bans]`, `GF072`).

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use gf_core::{CargoMetadata, CargoNodeDep, CargoPackage, Diagnostic, RepoPath, Span, Validation};

use crate::checks::{SourceLoc, rule_error};

fn is_normal_dep(dep: &CargoNodeDep) -> bool {
    dep.dep_kinds.is_empty() || dep.dep_kinds.iter().any(|dk| dk.kind.is_none())
}

fn manifest_repo_path(pkg: &CargoPackage, workspace_root: &str) -> RepoPath {
    let norm_manifest = pkg.manifest_path.replace('\\', "/");
    let norm_root = workspace_root.replace('\\', "/");
    let trimmed_root = norm_root.trim_end_matches('/');
    let rel = if !trimmed_root.is_empty()
        && let Some(after) = norm_manifest.strip_prefix(trimmed_root)
    {
        after.trim_start_matches('/')
    } else {
        norm_manifest.trim_start_matches('/')
    };
    RepoPath::new(rel)
        .ok()
        .or_else(|| RepoPath::new("Cargo.toml").ok())
        .unwrap_or_else(RepoPath::manifest)
}

fn build_normal_adjacency<'a>(
    metadata: &'a CargoMetadata,
    names: &BTreeMap<&'a str, &'a str>,
) -> BTreeMap<&'a str, Vec<&'a str>> {
    let mut adj: BTreeMap<&'a str, Vec<&'a str>> = BTreeMap::new();
    let Some(resolve) = &metadata.resolve else {
        return adj;
    };
    for node in &resolve.nodes {
        let mut nexts: Vec<&'a str> = node
            .deps
            .iter()
            .filter(|d| is_normal_dep(d))
            .map(|d| d.pkg.as_str())
            .collect();
        nexts.sort_by_key(|id| names.get(id).copied().unwrap_or(*id));
        nexts.dedup();
        adj.insert(node.id.as_str(), nexts);
    }
    adj
}

fn reconstruct_chain<'a>(
    start_id: &'a str,
    target_id: &'a str,
    parent: &BTreeMap<&'a str, &'a str>,
    names: &BTreeMap<&'a str, &'a str>,
) -> String {
    let mut chain = Vec::new();
    let mut cur = target_id;
    chain.push(names.get(cur).copied().unwrap_or(cur));
    while cur != start_id {
        let Some(&prev) = parent.get(cur) else {
            break;
        };
        chain.push(names.get(prev).copied().unwrap_or(prev));
        cur = prev;
    }
    chain.reverse();
    chain.join(" -> ")
}

fn find_banned_chain<'a>(
    start_id: &'a str,
    banned_name: &str,
    adj: &BTreeMap<&'a str, Vec<&'a str>>,
    names: &BTreeMap<&'a str, &'a str>,
) -> Option<String> {
    let mut visited: BTreeSet<&'a str> = BTreeSet::new();
    let mut parent: BTreeMap<&'a str, &'a str> = BTreeMap::new();
    let mut queue: VecDeque<&'a str> = VecDeque::new();
    visited.insert(start_id);
    queue.push_back(start_id);

    while let Some(cur) = queue.pop_front() {
        let Some(neighbors) = adj.get(cur) else {
            continue;
        };
        for &next in neighbors {
            if !visited.insert(next) {
                continue;
            }
            parent.insert(next, cur);
            if names.get(next).copied() == Some(banned_name) {
                return Some(reconstruct_chain(start_id, next, &parent, names));
            }
            queue.push_back(next);
        }
    }
    None
}

/// Evaluates `[rust.arch_bans]` over a deserialized `cargo metadata --format-version 1` graph (`GF072`).
#[must_use]
pub fn check_rust_arch_bans(
    metadata: &CargoMetadata,
    arch_bans: &BTreeMap<String, Vec<String>>,
) -> Validation<(), Diagnostic> {
    if arch_bans.is_empty() || metadata.resolve.is_none() {
        return Validation::Valid(());
    }
    let pkg_by_id: BTreeMap<&str, &CargoPackage> = metadata
        .packages
        .iter()
        .map(|p| (p.id.as_str(), p))
        .collect();
    let names: BTreeMap<&str, &str> = metadata
        .packages
        .iter()
        .map(|p| (p.id.as_str(), p.name.as_str()))
        .collect();
    let adj = build_normal_adjacency(metadata, &names);
    let member_ids: BTreeSet<&str> = metadata
        .workspace_members
        .iter()
        .map(String::as_str)
        .collect();

    let mut diags = Vec::new();
    for (member_name, banned_list) in arch_bans {
        let Some(&member_pkg) = pkg_by_id
            .values()
            .find(|p| p.name == *member_name && member_ids.contains(p.id.as_str()))
        else {
            continue;
        };
        let manifest_path = manifest_repo_path(member_pkg, &metadata.workspace_root);
        let mut sorted_bans: Vec<&str> = banned_list.iter().map(String::as_str).collect();
        sorted_bans.sort_unstable();
        sorted_bans.dedup();

        for banned in sorted_bans {
            if let Some(chain) = find_banned_chain(member_pkg.id.as_str(), banned, &adj, &names) {
                diags.push(rule_error(
                    "GF072",
                    format!(
                        "[rust.arch_bans] crate `{member_name}` transitively depends on banned crate `{banned}` via `{chain}`"
                    ),
                    "Eliminate the banned crate from the transitive normal dependency graph: split monolithic adapter crates, gate optional backends behind Cargo features, or invert the dependency via a pure trait crate.",
                    SourceLoc::new(&manifest_path, Span::FIRST),
                ));
            }
        }
    }
    Validation::<(), Diagnostic>::from_errors(diags)
}

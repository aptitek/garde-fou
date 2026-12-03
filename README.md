# Garde-fou (`garde`)

[![CI](https://github.com/ArchiPiXL/garde-fou/actions/workflows/ci.yml/badge.svg)](https://github.com/ArchiPiXL/garde-fou/actions/workflows/ci.yml)
[![Release](https://github.com/ArchiPiXL/garde-fou/actions/workflows/release.yml/badge.svg)](https://github.com/ArchiPiXL/garde-fou/actions/workflows/release.yml)
[![Latest Release](https://img.shields.io/github/v/release/ArchiPiXL/garde-fou?style=flat-square&color=6fc7d4)](https://github.com/ArchiPiXL/garde-fou/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/ArchiPiXL/garde-fou/total?style=flat-square&color=2ecc71)](https://github.com/ArchiPiXL/garde-fou/releases)
[![MSRV 1.100+](https://img.shields.io/badge/MSRV-1.100%2B-e2bc8c?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-a0a0b1?style=flat-square)](Cargo.toml)

> **English** | [Français](README.fr.md)

**Garde-fou** is an ultra-strict polyglot static analyzer and governance orchestrator built in Safe Rust (`0 unsafe`, `#![no_std]` rule core). It unifies `Tree-sitter` AST analysis, six-domain architectural segregation, anti-bypass sealing (`BLAKE3`), and external `SARIF` 2.1.0 / `LCOV` verifiers behind a single fast CLI binary (`garde`).

[![Garde-fou architecture and ecosystem overview](assets/overview.svg)](assets/overview.svg)

## How it works

Garde-fou compiles every supported language into a single `#![no_std]` Universal AST (`UAST`) and evaluates deterministic rules across three layers:

- **Tier 1 — Native AST (`GF000`–`GF080`):** structural SRP metrics (with explicit SRP/DRY/KISS/Parameter Object remediations), Type-2 clone detection, dead exports, Tarjan DAG cycles, KISS/YAGNI/TDD checks (including `tdd.test_dirs` companions & anonymous tuple arity), six-domain segregation (i18n copy-paste entropy, Panda CSS legacy sunset ratchet, MD3 tonal pairing, commutative `cva`/`sva` recipe `base` deduplication), React Error Boundary stack hygiene, and scoped framework rules across 24 languages (including Unity C#, ShaderLab/HLSL VR, and VRChat Udon).
- **Tier 2 — Config hardening (`GF081`):** blocks weakening of `pyproject.toml`, `ruff.toml`, `tsconfig.json`, `mutants.toml`, `stryker*.json`, `infection.json5`, `.hadolint.yaml`, `.shellcheckrc`, `phpstan.neon`, and toolchains (`pnpm`/`uv`/Gradle `.kts`).
- **Tier 3 — Ecosystem, Mutation & SARIF (`GF041`–`GF082`):** enforces 100% mutation testing (`cargo-mutants`, `Stryker`, `mutmut`, `gremlins`, `PITest`, `Stryker.NET`, `Infection`, `mutation_test`) and ingests `gitleaks` (honoring `paths.ignore_paths` and `.gitignore`), `osv-scanner`, `ruff`, `mypy`, `oxlint`, `tsc`, `shellcheck`, `hadolint`, `yamllint`, `golangci-lint`, `phpstan`, and `dart analyze`.
- **Agentic governance (`GF070` / `GF077`):** seals `garde-fou.toml`, `.agents/skills/`, and arbitrary `[integrity] locked_paths` in `garde.lock` (`BLAKE3`), enforces `[commits]` scopes/subject length, and synchronizes `AGENTS.md` via `garde sync`.

[Supported stack](https://github.com/ArchiPiXL/garde-fou/wiki/Supported-Stack) · [Six domains](https://github.com/ArchiPiXL/garde-fou/wiki/Six-Domains) · [Rule catalog (`GF000`–`GF082`)](https://github.com/ArchiPiXL/garde-fou/wiki/Rule-Catalog)

## Installation

Install via `mise` (recommended):

```bash
mise use -g github:ArchiPiXL/garde-fou
```

Or via verified `SHA256SUMS` one-liners:

```bash
# Linux & macOS
curl -fsSL https://github.com/ArchiPiXL/garde-fou/releases/latest/download/install.sh | sh
```

```powershell
# Windows PowerShell 5.1+ / pwsh 7+
irm https://github.com/ArchiPiXL/garde-fou/releases/latest/download/install.ps1 | iex
```

## Quick start

```bash
garde init                              # Interactive setup wizard (or --lang/--feature flags)
garde check --staged --format agent     # Fast incremental check for pre-commit & AI agents
garde check --watch                     # Real-time watch mode on save
garde tui                               # 3-tab interactive cockpit (Diagnostics, Config, Cache)
garde sync                              # Sync AGENTS.md, .agents/skills/, and garde.lock
```

## Advanced configuration (`garde-fou.toml`)

```toml
[limits.overrides."*.stories.tsx"]
max_file_lines = 500
disabled_rules = ["GF064", "GF073"]

[limits.overrides."tests/**"]
max_file_lines = 400
disabled_rules = ["GF073"]

[tdd]
require_companion = true
test_dirs = ["tests/unit", "tests"]

[commits]
allowed_scopes = ["tokens", "button", "ci"]
require_scope = true
min_subject_length = 15

[integrity]
require_lock = true
locked_paths = ["eslint.config.js", "Taskfile.yml", "mise.toml", ".husky/**"]

[domains]
legacy_css_sunset = ["styles/legacy-reset.css"]
```

## Documentation (Wiki)

- [Supported Languages, Features & Frameworks](https://github.com/ArchiPiXL/garde-fou/wiki/Supported-Stack): 24 `LanguageId`, 14 features, 31 frameworks, and 7 proportional archetypes
- [Six-Domain Architectural Segregation](https://github.com/ArchiPiXL/garde-fou/wiki/Six-Domains): `Code`, `Scripts`, `Forme`, `Texte`, `Contenus`, and `Asset`
- [Rule Catalog (`GF000`–`GF082`)](https://github.com/ArchiPiXL/garde-fou/wiki/Rule-Catalog): complete reference with default thresholds
- [CLI & Workflows Reference](https://github.com/ArchiPiXL/garde-fou/wiki/CLI-Reference): `init`, `check`, `tui`, `config`, `cache`, `sync`, `lock`, `commit-msg`, `uninstall`
- [Internal Architecture](https://github.com/ArchiPiXL/garde-fou/wiki/Architecture): 5-crate Functional Core / Imperative Shell boundaries
- [Changelogs](CHANGELOGS.md) · [AGENTS.md](AGENTS.md)

## License

Dual-licensed under **MIT** or **Apache-2.0** (see [Cargo.toml](Cargo.toml)).

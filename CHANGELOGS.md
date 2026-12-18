# Changelogs

> **English** | [Français](CHANGELOGS.fr.md)

All notable changes to **Garde-fou** (`garde`) are documented in this file.

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.7.0] - 2026-12-18

### Added

- **Rust AST Anti-Evasion Rules (`GF080`, `RUST-TEXTUAL-NUMERIC-CAST`, `RUST-DEBUG-FORMAT-SERIALIZATION`)**:
  - Blocked `format!(...).parse::<Num>()` and `.to_string().parse::<Num>()` textual numeric casts across all Rust primitive numeric types.
  - Blocked production `format!("{x:?}")` / `format!("{:?}", x)` debug serialization outside `tracing::*`, `log::*`, `#[error(...)]`, `Err(...)`, and tests.
- **Hardened `GF076` Rust Tautology Detection**:
  - Rejected `#[test]` / `#[tokio::test]` functions that invoke no non-trivial domain function, method, or macro (catching `std::mem::size_of`, constant arithmetic, and struct-literal field-echo tests).
- **Module Naming Hygiene (`GF001`)**:
  - Blocked non-semantic catch-all module names (`*_aux.*`, `*_helper.*`, `*_helpers.*`, `*_util.*`, `*_utils.*`, `*_misc.*`, `*_tmp.*`, `*_temp.*`, `*_batch_[a-z0-9]*.*`) in `Code`, exempting `tests/**` and `tests/common/mod.rs`.
- **Rust UI Design-Token Leak Detection (`GF060`, `FORME-RUST-TOKEN-LEAK`)**:
  - Blocked raw `Color32::from_*`, `Color::Rgb`/`srgb`, `wgpu::Color`, and UI `#RRGGBB` literals in Rust `Code` when `ui` is active, outside `*-tokens`, `*-theme`, and configured `domains.forme_adapter_globs`.
- **Rust Atomic Design, Storybook Isolation & Cargo DAG Boundaries (`GF072`)**:
  - Enforced `atoms -> molecules -> organisms -> templates -> pages` on flat Rust modules, blocked production imports of `storybook` and `pages*`/`templates*` inside `storybook/`, and evaluated `[[boundaries]]` against member `Cargo.toml` `[dependencies]`.
- **Runtime Subprocess & Task Runner `TOOLCHAIN-PNPM-ONLY` Hardening (`GF080`, `GF081`)**:
  - Blocked `Command::new("curl"|"wget")` (`RUST-FORBIDDEN-SUBPROCESS`) and scoped `std::process::Command` / `tokio::process::Command` to `[architecture].process_allowed_globs` or `io_allowed_crates` (`RUST-UNSCOPED-COMMAND`).
  - Extended `TOOLCHAIN-PNPM-ONLY` scanning to `Taskfile.yml`, `Justfile`, `Makefile`, and GitHub Actions `run:`/`cmds:` blocks.
- **Mutation Bypass & Repo-Wide Binary Asset LFS Guard (`GF070`, `GF064`)**:
  - Restricted `#[mutants::skip]` to authorized I/O adapters with `// mutants-skip-reason:` justification (`GF070`).
  - Enforced `domains.max_asset_bytes` on all binary media assets across the entire repository (including `.agents/**` and `docs/**`) unless tracked by Git LFS in `.gitattributes`.
- **`garde sync` & `SKILL.md`**:
  - Updated `lang-rust.md`, `core.md`, `domains.md`, `feat-ui.md`, `fw-cargo-workspace.md`, and `skill-garde-fou.md` with all new guardrails.

## [0.6.2] - 2026-12-17

### Fixed

- **Unity/3D Asset Domain & `GF001`/`GF002` Architecture Hygiene (`gf-rules`, `gf-engine`)**:
  - Exempted Unity/3D asset directories (`Assets/`, `Sources/`, `Sources~/`, `Samples~/`, `Packages/`) from `GF064` `placed outside Asset domain` when `archetype = "auto"`.
  - Supported `domains.lfs_threshold_bytes` fallback alongside `domains.max_asset_bytes` and extracted `read_utf8_source` to satisfy `GF001`/`GF002`/`GF052`.

## [0.6.1] - 2026-12-17

### Fixed

- **Unity & VRChat False Positives (`gf-core`, `gf-rules`, `gf-engine`)**:
  - Exempted `Language::UnityYaml` (`.unity`, `.prefab`, `.mat`, `.asset`, `.controller`, `.anim`) from `GF001` line limits.
  - Added graceful binary-asset fallback in `file_loader` when `Language::UnityYaml` or text-like assets contain non-UTF-8 binary data.
  - Exempted standalone root `package.json` (`com.stock.*` off-repo directories) from `UNITY-STOCK-PKG-COMMITTED` and `<root_gov>.meta` (`garde.lock.meta`, `AGENTS.md.meta`, etc.) from `UNITY-ORPHAN-META`.
  - Added `lfs_threshold_bytes` serde alias for `domains.max_asset_bytes` in `garde-fou.toml`.

## [0.6.0] - 2026-12-17

### Added

- **Blender → ALCOM/VPM → Unity → VRChat Skills & Embedded Offline Sync (`gf-core`, `gf-engine`)**:
  - Embedded `alcom-vpm-packager`, `blender-visual-groundtruth`, `unity-instrumented-parity`, and `vrcfury-quest-ux` skill packs for offline installation via `garde sync` and `garde init`.
- **Extended Context (`LanguageId::UnityYaml`, `FrameworkId::Blender`, `FeatureId::VisualParity`, `FeatureId::VrcQuest`)**:
  - Added Unity YAML language detection (`.unity`, `.prefab`, `.mat`, `.asset`, `.controller`, `.anim`), Blender framework auto-detection (`.blend`, `visual_manifest.json`), and Visual Parity / VRC Quest features across core, engine, and TUI catalogs.
- **Unity, VRChat & 3D Parity Validation (`GF064`, `GF080`, `GF081`)**:
  - Added `UNITY-STOCK-PKG-COMMITTED`, `UNITY-YAML-MISSING-SCRIPT`, `VRCHAT-MIXED-WRITE-DEFAULTS`, `PARITY-INVALID-VISUAL-MANIFEST`, `allowUnsafeCode: true` `.asmdef` checks, and `**/com.stock.*/` / `Temp/AgentDiagnostics/` `.gitignore` rules.

## [0.5.3] - 2026-12-16

### Fixed

- **PL/pgSQL `$tag$` Extractor UTF-8 Boundary (`gf-parsers`)**:
  - Sliced the 120-character post-tag trailer by `char_indices()` instead of raw byte offsets so arbitrary multi-byte UTF-8 input never panics on non-char boundaries.

### Changed

- **Dependencies & CI/CD**:
  - Updated `serde`, `serde_core`, and `serde_derive` to `1.0.230` and `serde_json` to `1.0.157`.
  - Removed broken macOS runners from the `ci` and `release` GitHub Actions workflows (Linux and Windows targets remain).

## [0.5.2] - 2026-12-03

### Added

- **Existing-Repository Adoption Mode & `--scaffold` (`garde init`)**:
  - Detected existing repositories (`src/` or manifest files) to avoid writing intrusive starter components, stylesheets, locales, assets, hooks, or workflows unless `--scaffold` is explicitly passed; filtered `lefthook.yml` when `.husky/` exists and `garde-fou.yml` when a workflow already invokes `garde`.
- **Storybook `Taskfile.yml` Tasks (`garde init`)**:
  - Emitted `storybook` and `storybook:build` tasks in generated `Taskfile.yml` when the `storybook` feature is active.
- **React `*Props` Boolean Policy (`[clean_code] exempt_react_props`, `GF009`)**:
  - Added `exempt_react_props` (default auto-exempt for TypeScript/TSX `*Props` interfaces when `frameworks = ["react"]` is active).

### Fixed

- **Storybook Starter Template (`GF021`)**:
  - Made `ActionButtonProps` module-private in `ActionButton.tsx` so generated templates pass `garde check` with zero `GF021` violations even when `**/*.stories.tsx` is ignored.
- **TypeScript Tuple Parameter Arity (`GF003`)**:
  - Stopped unpacking `tuple_type` inside TypeScript parameter type annotations (e.g. `kv: [string, string]`) while preserving destructuring `array_pattern` arity checks.
- **React Delegating Components (`REACT-RULES-OF-HOOKS`)**:
  - Recognized exported PascalCase function declarations and functions explicitly typed as `ReactElement` / `ReactNode` / `JSX.Element` / `ReactPortal` as valid React Hook hosts even when delegating JSX to helpers.
- **Companion & Asset Graphs with `ignore_paths` (`GF076`, `GF064`)**:
  - Reconciled ignored `.stories.*`/test companions on disk for `GF076` and scanned ignored text files for asset references in `GF064` without linting ignored files.
- **GLSL Shaders & `IntersectionObserver.rootMargin` (`GF060`)**:
  - Required word boundaries before CSS color functions (`rgb(`, etc.), exempted GLSL shader strings, and exempted `rootMargin` from CSS unit leak detection.
- **Panda CSS & M3E Recipe Precision (`PANDA-ARBITRARY-OR-PRIMITIVE`, `M3E-*`)**:
  - Exempted CSS custom property keys (`--*`) and `forme_token_globs` from `PANDA-ARBITRARY-OR-PRIMITIVE`, scoped `_hover` opacity checks to direct `< 1.0` values, and accepted `elevation0`–`elevation5` shadow tokens.
- **Explicit Entrypoint & Barrel Re-Exports (`GF007` vs `GF074`)**:
  - Exempted declared `entrypoints` and pure `index.{ts,tsx,js,jsx,mts,mjs}` re-export barrels from `GF007` import limits.
- **Named TypeScript Tuple Type Aliases (`GF073`)**:
  - Exempted `type Name = [T1, T2, T3]` and `readonly [...]` type alias declarations from anonymous tuple diagnostics.
- **Strict Tools Language Gating (`GF043`)**:
  - Prevented `--strict-tools` from requiring external formatters (`rumdl`, `yamllint`, `taplo`, `stylelint`, `xmllint`) when their language is omitted from explicit `[project].languages`.
- **Composite React JSX Keys (`REACT-JSX-KEY`)**:
  - Allowed composite keys combining a stable dynamic identifier with the iterator index (e.g. `` `${entry.id}-${ci}` ``) while continuing to block raw index keys.

## [0.5.1] - 2026-12-03

### Added

- **Scoped Limit Profiles (`[limits.overrides]`)**:
  - Added `[limits.overrides."<glob>"]` in `garde-fou.toml` to relax numeric thresholds (`GF001`–`GF009`) or disable specific rules (`disabled_rules` / `allow_rules`, e.g. `GF064`, `GF073`) on `*.stories.tsx` and `tests/**` without excluding `tests/**` from `GF076` companion discovery.
- **TDD Companion Directories (`[tdd] test_dirs`)**:
  - Added configurable `tdd.test_dirs` (default `["tests/unit", "tests"]`) resolving `tests/unit/<name>.test.{ts,tsx}` companions alongside colocated tests (`GF076`).
- **Configurable Commit Policy (`[commits]`, `GF077`)**:
  - Added `[commits]` alias for `[commit]` plus `require_scope` and `min_subject_length` options alongside `allowed_scopes`.
- **Cryptographic Locking of Arbitrary Paths (`[integrity] locked_paths`, `GF070`)**:
  - Added `[integrity] locked_paths` sealed with `BLAKE3` digests inside `garde.lock` (`[locked_files]`) for arbitrary files and globs (`eslint.config.js`, `Taskfile.yml`, `mise.toml`, `.husky/**`).
- **i18n Copy-Paste Entropy (`GF062`)**:
  - Added cross-locale detection of untranslated alphabetic values (`/[a-zA-Z]{3,}/`) duplicated verbatim between `en` and `fr` dictionaries.
- **Panda CSS Legacy Sunset Ratchet (`[domains] legacy_css_sunset`, `GF061`)**:
  - Added a monotonically decreasing `legacy_css_sunset` list blocking new raw CSS files while requiring migrated entries to be pruned once removed.
- **MD3 Color Algebra & Commutative Recipe Deduplication (`M3E-TONAL-PAIRING`, `PANDA-DUPLICATE-RECIPE-BASE`)**:
  - Extended MD3 tonal pair checking (`surfaceContainer`, `primaryFixed`, kebab-case, `var(--colors-*)`) across `css`/`cva`/`sva`/`defineRecipe`/`defineSlotRecipe` in both `Code` and `Forme`, and added intra-file and cross-file commutative deduplication of recipe `base` blocks.
- **React Error Boundary Stack Hygiene (`REACT-ERROR-BOUNDARY-STACK-LEAK`)**:
  - Blocked unguarded `error.stack` rendering in JSX without a dev-mode check (`import.meta.env.DEV` / `NODE_ENV !== 'production'`).

### Changed

- Enriched `GF001`–`GF008` remediation messages to explicitly state the violated principle (`SRP`, `Parameter Object`, `DRY`, `KISS`) and concrete refactoring action.

### Fixed

- **Scoped Framework Rules (`GF080`)**:
  - Scoped `MONGO-SCHEMA-STRICTNESS` to projects with `mongoose` enabled or files importing `mongoose`/`mongodb`, and scoped `CF-FORBIDDEN-NODE-API` to projects with `cloudflare-workers` active.
- **React Hooks AST Precision (`REACT-RULES-OF-HOOKS`)**:
  - Recognized Storybook CSF3 `render: () => ...` / `render() { ... }` and exported arrow components (`export const Foo = ...`) while ignoring non-React method calls (`gl.useProgram`, `i18n.use`, `app.use`).
- **`gitleaks` Exclusions (`GF041`)**:
  - Passed `paths.ignore_paths` and default build/skill exclusions (`.wireit/`, `.task/`, `storybook-static/`, `dist/`, `.agents/skills/`) plus `.gitignore` filtering to `gitleaks`.

## [0.5.0] - 2026-11-29

### Added

- **Unity, VRChat VPM, ShaderLab/HLSL VR & 3D Asset Packs (`GF064`, `GF071`, `GF080`–`GF081`)**:
  - Added the `asset-3d` workspace archetype, `shaderlab` language, and `unity` / `upm` / `vrchat` framework profiles across `garde init`, the interactive TUI wizard, `garde sync` agent fragments, and `.gitignore` templates.
  - Added native parsers and rules for Unity C# (`Update` allocations, `FindObjectOfType`, `Camera.main`, serialization/lifecycle hazards), Unity `.meta` / `.asmdef` integrity and inter-assembly dependency cycle graphs (`GF071`), VRChat Udon / VPM manifest validation, ShaderLab/HLSL VR single-pass instanced stereo safety, and 3D asset pack budgets.
- **Live Crucible Real-Toolchain E2E Suite**:
  - Added the `e2e_real_builds` integration suite (`task test:e2e*`) and `.github/workflows/e2e-ecosystems.yml` verifying real builds, codegen, and post-build `garde check` across Web/Edge, PHP/Symfony, Kotlin/Gradle, Python/`uv`, Rust/Go/C#, Dart/Flutter, and Infra/Academic ecosystems.

### Changed

- Upgraded `BLAKE3` incremental cache schema to `v23` for Unity, VRChat, and ShaderLab metadata.

### Fixed

- **Dart & Flutter Scaffolding**:
  - Switched generated Flutter starter imports to `package:` URIs, ignored generated `l10n` outputs during discovery, and ensured generated starters pass `dart analyze`.
- **CI & Init Hardening**:
  - Skipped `yamllint` on lockfiles, added PHP/Dart starter templates, quoted `#![no_std]` descriptions in `Taskfile.yml` for YAML 1.2 compliance, upgraded GitHub Actions to Node 24, and reached 100% mutation kill rate across `gf-core` and `gf-rules`.

## [0.4.0] - 2026-11-28

### Added

- **Anonymous Tuple & Unsafe Global Tuple Unpacking Guardrails (`GF073`)**:
  - Added configurable `[clean_code]` controls `max_tuple_arity` (default `2`, allowing pairs like `(k, v)` and blocking 3+ element anonymous tuples; set `0` to forbid all anonymous tuples) and `forbid_global_tuple_unpacking` (default `true`).
  - Implemented native AST/record extractors across **Rust**, **Python** (exempting `except (...)`), **TypeScript/JavaScript**, **C#** (including top-level statements), and **Dart 3+** records.
- **Polyglot 100% Mutation Testing Enforcement (`GF052` / `GF081`)**:
  - Added canonical mutation-testing stack descriptors (`MutationStackSpec`), `Taskfile.yml` `mutate` scaffolding, `.gitignore` rules, and `AGENTS.md` stack tables for all 8 programming languages: **Rust** (`cargo-mutants`), **TypeScript/JS** (`Stryker`), **Python** (`mutmut`), **Go** (`gremlins`), **Kotlin/JVM** (`PITest`), **C#/.NET** (`Stryker.NET`), **PHP** (`Infection`), and **Dart** (`mutation_test`).
  - Added native report ingestion for Go `gremlins` JSON, Python `mutmut` JSON, and Kotlin/JVM `PITest` XML alongside `cargo-mutants` and `mutation-testing-elements` (`Stryker` / `Stryker.NET` / `Infection`), plus `GF081` config hardening for `stryker-config.json` and `infection.json`/`infection.json5`.
  - Raised default enforced mutation kill rate (`DEFAULT_MIN_MUTATION_SCORE` and `--mutants` CLI default) to **100%**.

### Changed

- Refactored all pre-existing 3+ element anonymous tuples across the Garde-fou workspace into named domain structs and nested pairs for 100% self-dogfooding under `GF073` (`max_tuple_arity = 2`).
- Raised Garde-fou's own `[mutation] min_mutation_score` gate in `garde-fou.toml` from `95%` to `100%`.

## [0.3.0] - 2026-11-26

### Added

- **TUI Charm-style, Live Watch & Pilotage CLI (`gf-cli`)**:
  - Pure Safe Rust terminal renderer inspired by Lipgloss and Miette source snippets with strict `NO_COLOR` and `--format agent|sarif` isolation.
  - Real-time watch mode (`garde check --watch`) and multi-tab interactive dashboard (`garde tui` / `garde check -i`) with OSC 52 clipboard copy.
  - Lossless interactive checkbox configurator (`garde config`) powered by `toml_edit` to toggle archetypes, languages, frameworks, features, and policies without losing TOML comments.
  - Cache management subcommands (`garde cache status|prune|clean`) and surgical uninstaller (`garde uninstall --project|--self`, `garde eject`).
  - Native FR/EN CLI localization (`--locale auto|fr|en`, `locales/fr.toml`, `locales/en.toml`) dogfooded under `GF062`.
- **Exclusive Modern Toolchains Doctrine (`GF081`)**:
  - Enforces `pnpm` for JS/TS/Node (forbidding `npm`/`yarn`), `uv` for Python (forbidding `pip`/`poetry`/`pipenv`/`setup.py`), and Gradle Kotlin DSL (`build.gradle.kts` + `libs.versions.toml`, forbidding Groovy `build.gradle`).
- **Compiled Languages — Go, Kotlin & C# 12/13 (`GF071`, `GF075`, `GF080`–`GF082`)**:
  - Native `Tree-sitter` AST analyzers for Go (`staticcheck` quirks, implicit structural interface satisfaction), Kotlin (coroutines, `runCatching`, Gradle `.kts`), and C# 12/13 (primary constructors `CS9124`, `async`/`CancellationToken`), plus `golangci-lint`, `go vet`, `detekt`, `ktlint`, and `dotnet build` ingestion.
- **Node.js ESM & MERN TypeScript Stack**:
  - Guardrails for `node:` protocol imports, Express 5 middleware/security, and MongoDB/Mongoose anti-NoSQL injection.
- **Python Industrial Ecosystems (`uv` exclusive)**:
  - Native rules for **Django 5.2/6.0**, **NiceGUI** (`io_bound`/`cpu_bound`/`app.storage`), **PyTorch / TensorFlow / Keras 3** (anti-pickle/HDF5, VRAM autograd, anti-data leakage), and **LangChain / LangGraph** (`StateGraph` `END`, `recursion_limit`, anti-RCE/SSTI).
- **Advanced SQL & Procedural Databases (`GF080`–`GF082`)**:
  - **MariaDB** (`utf8mb4`, Online DDL, implicit `COMMIT`), **PostgreSQL Advanced** (cross-table RLS, `SECURITY DEFINER`, PL/pgSQL `INTO STRICT`), **Oracle PL/SQL** (`AUTHID CURRENT_USER`, `FORALL`, `BULK COLLECT LIMIT`, `utPLSQL`), and `zpa-cli` JSON ingestion.
- **Diagrams-as-Code & Universal `i18n` v2 (`GF062`, `GF080`)**:
  - Pure Safe Rust **Mermaid v11** and **PlantUML** structural/anti-XSS/anti-SSRF analyzers for standalone files and Markdown/Quarto fenced code blocks.
  - Universal `i18n` v2 engine supporting **ICU MessageFormat**, placeholder parity (`I18N-PLACEHOLDER-MISMATCH`), Gettext `.po`/`.pot`, Flutter `.arb`, Fluent `.ftl`, and Symfony XLIFF `.xlf`/`.xliff`.
- **PHP 8.4, Symfony 7, Doctrine ORM 3 & Twig 3**:
  - Pure Safe Rust PHP 8.4 (`declare(strict_types=1)`, anti-`eval`/`unserialize`, superglobals, loose equality), Symfony 7 & Doctrine ORM 3 (service locator, DQL/SQL injection, `flush()` in loops, `#[IsGranted]`, non-`final` entities), Twig 3 (`|raw`, inline style/script, `|trans`), PSR-4 workspace cycle graph (`GF071`), and `PHPStan`/`Psalm` JSON parsers.
- **Dart 3.6+ & Flutter 3.x**:
  - Nested `/* /* */ */` block-comment lexer, `use_build_context_synchronously` (`FLUTTER-BUILD-CONTEXT-ASYNC`), `dispose()` lifecycle checks, Material 3 theme token enforcement, `IconButton` a11y tooltips, generated `*.g.dart`/`*.freezed.dart` exemptions, `package:` import graph (`GF071`), and `dart analyze` JSON parser.
- **Minecraft Modding (Kilt / Fabric / Quilt / NeoForge / Mixin) & `.mcfunction` 1.21+ Data Packs**:
  - Mixin `@Overwrite` / `@Redirect` / client-in-common / tick-thread `Thread.sleep` guardrails, Brigadier 1.21+ `.mcfunction` syntax (`$` / `$(param)` macros, singular `data/<ns>/function/`, unbounded `@e` lag selectors, mutual recursion cycles `GF071`), `pack.mcmeta` / `fabric.mod.json` / `*.mixins.json` Tier 2 audit, and `Spyglass` JSON parser.

### Changed

- Upgraded `BLAKE3` incremental cache schema to `v22` to cover all new language extractors and workspace metadata.
- Grouped extended Tier 1 ecosystem violations in `gf-core` (`extended_violations.rs` + `lang_rule_from.rs`) to preserve strict acyclic DAG (`GF071`) and fan-out (`GF007`) invariants.
- Recognized `CHANGELOGS.md` alongside `CHANGELOG.md` as a root governance document under `GF063`.

## [0.2.1] - 2026-11-26

### Added

- **Proportional Arsenal & 6 Workspace Archetypes**:
  - Redesigned `garde init` with zero default languages on empty invocation and topological adaptation for `minimal`, `scripts` (PEP 723, root scripts), `infra` (Docker Compose without Rust), `knowledge` (Obsidian OFM `[[WikiLinks]]`, `![[embeds]]`, `.canvas`), `academic` (Jupyter `.ipynb` cells/magics/tracebacks & Quarto `.qmd` divs/shortcodes/crossrefs), and `software`.

### Changed

- Raised MSRV (`rust-version`) to `1.100` and pinned `garde-fou` in `mise.toml`.

## [0.2.0] - 2026-11-26

### Added

- **Six-Domain Architectural Segregation (`GF060`–`GF066`)**:
  - Hermetic separation of `Code`, `Scripts`, `Forme`, `Texte`, `Contenus`, and `Asset` domains with cross-domain leak, design-token, `i18n` symmetry, Markdown purity, asset integrity, and static `a11y` enforcement.
- **Anti-Bypass, Tarjan DAG, Boundaries, KISS/YAGNI & TDD/Mutation Fortresses (`GF052`, `GF070`–`GF077`)**:
  - Universal AST suppression/bypass detector and cryptographic `BLAKE3` governance seal `garde.lock` (`garde lock`, `GF070`).
  - Deterministic `#![no_std]` Tarjan circular-dependency detector (`GF071`) and `[[boundaries]]` / Atomic Design layer constraints (`GF072`).
  - KISS/YAGNI smell detectors (`GF073`–`GF075`), TDD assertion/parity fortress (`GF076`), Conventional Commits hook (`garde commit-msg`, `GF077`), and mutation testing gate (`GF052`).
- **Agentic Core (`garde sync`)**:
  - Modular `AGENTS.md` assembly from embedded fragments plus `skills.sh` installation and supply-chain verification.
- **3-Tier Ecosystem Ingestion Pipeline (`GF080`–`GF082`)**:
  - Native AST analyzers, Tier 2 config hardening, and Tier 3 external tool output parsers for Python (`ruff`, `mypy`, `pyright`), TypeScript & React 19 (`oxlint`, `biome`, `tsc`, JSONC `tsconfig`), POSIX Shell / Bash / PowerShell & `Dockerfile RUN` AST bridge (`shellcheck`, `hadolint`, `PSScriptAnalyzer`), YAML 1.2 / Docker Compose / GitHub Actions (`yamllint`, `dclint`, `actionlint`, `zizmor`), CSS / XML / SVG / TOML / Markdown (`stylelint`, `xmllint`, `taplo`, `rumdl`, `markdownlint`), SQL & PostgreSQL zero-downtime migrations (`squawk`, `sqruff`, `sqlfluff`), and Web/Edge stacks (Astro, React Router v7, Panda CSS, Material 3 Expressive, W3C HTML5 / WCAG 2.2 AA, Cloudflare Workers / Wrangler, Drizzle ORM).

## [0.1.0] - 2026-11-23

### Added

- **Functional Core / Imperative Shell Architecture**:
  - `#![no_std]` + `alloc` core (`gf-core`, `gf-rules`), I/O-free `Tree-sitter` -> `UAST` parsers (`gf-parsers`), `BLAKE3` incremental cache engine (`gf-engine`), and `garde` CLI binary (`gf-cli`) with `human`, `agent`, and `sarif` reporters.
- **Foundational Governance Rules (`GF000`–`GF050`)**:
  - SRP structural metrics (`GF000`–`GF009`), Type-2 AST clone detection (`GF020`), dead export detection (`GF021`), Docker security (`GF030`–`GF034`), native secret & `.gitignore` / Gitleaks / OSV-Scanner gates (`GF040`–`GF043`), and LCOV coverage gate (`GF050`).
- **Distribution & Multi-OS Release Pipeline**:
  - `garde init` scaffolding, `mise` integration, verified `SHA256SUMS` one-liner installers (`scripts/install.sh`, `scripts/install.ps1`), and multi-OS GitHub Actions release workflow (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`).

[0.5.0]: https://github.com/ArchiPiXL/garde-fou/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/ArchiPiXL/garde-fou/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/ArchiPiXL/garde-fou/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/ArchiPiXL/garde-fou/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/ArchiPiXL/garde-fou/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ArchiPiXL/garde-fou/releases/tag/v0.1.0

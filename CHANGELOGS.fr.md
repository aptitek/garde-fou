# Journal des Modifications (Changelogs)

> [English](CHANGELOGS.md) | **Français**

Tous les changements notables apportés à **Garde-fou** (`garde`) sont documentés dans ce fichier.

Le format suit [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/) et [Semantic Versioning](https://semver.org/lang/fr/).

## [0.7.0] - 2026-12-18

### Ajouté

- **Règles AST Rust anti-contournement (`GF080`, `RUST-TEXTUAL-NUMERIC-CAST`, `RUST-DEBUG-FORMAT-SERIALIZATION`)** :
  - Blocage de `format!(...).parse::<Num>()` et `.to_string().parse::<Num>()` visant des types numériques primitifs.
  - Blocage de `format!("{x:?}")` / `format!("{:?}", x)` en production hors `tracing::*`, `log::*`, `#[error(...)]`, `Err(...)` et tests.
- **Durcissement AST de `GF076` (tests tautologiques)** :
  - Rejet des `#[test]` / `#[tokio::test]` n'appelant aucune fonction/méthode/macro métier (`std::mem::size_of`, arithmétique sur constantes, écho de champs de struct littérale).
- **Hygiène de nommage des modules (`GF001`)** :
  - Blocage des modules fourre-tout (`*_aux.*`, `*_helper.*`, `*_helpers.*`, `*_util.*`, `*_utils.*`, `*_misc.*`, `*_tmp.*`, `*_temp.*`, `*_batch_[a-z0-9]*.*`) dans `Code`, avec exemption pour `tests/**` et `tests/common/mod.rs`.
- **Fuite de couleurs brutes en Rust UI (`GF060`, `FORME-RUST-TOKEN-LEAK`)** :
  - Blocage de `Color32::from_*`, `Color::Rgb`/`srgb`, `wgpu::Color` et `#RRGGBB` dans `Code` lorsque `ui` est actif, hors `*-tokens`, `*-theme` et `domains.forme_adapter_globs`.
- **Atomic Design Rust, isolation Storybook & DAG `Cargo.toml` (`GF072`)** :
  - Contrôle `atoms -> molecules -> organisms -> templates -> pages` en Rust, interdiction d'importer `storybook` en production ou de placer `pages*`/`templates*` dans `storybook/`, et évaluation de `[[boundaries]]` sur les `[dependencies]` `Cargo.toml`.
- **Sous-processus runtime & `TOOLCHAIN-PNPM-ONLY` dans les Task Runners (`GF080`, `GF081`)** :
  - Blocage de `Command::new("curl"|"wget")` (`RUST-FORBIDDEN-SUBPROCESS`) et confinement de `std::process::Command` / `tokio::process::Command` via `[architecture].process_allowed_globs` ou `io_allowed_crates` (`RUST-UNSCOPED-COMMAND`).
  - Extension de `TOOLCHAIN-PNPM-ONLY` aux blocs `cmds:`/`run:` de `Taskfile.yml`, `Justfile`, `Makefile` et GitHub Actions.
- **Verrouillage `#[mutants::skip]` & binaires hors Git LFS (`GF070`, `GF064`)** :
  - Restriction de `#[mutants::skip]` aux adaptateurs I/O autorisés avec justification `// mutants-skip-reason:`.
  - Application de `domains.max_asset_bytes` sur tous les médias binaires du dépôt (y compris `.agents/**` et `docs/**`) sauf suivi Git LFS dans `.gitattributes`.
- **`garde sync` & `SKILL.md`** :
  - Mise à jour des fragments `AGENTS.md` et de la skill `garde-fou/SKILL.md`.

## [0.6.2] - 2026-12-17

### Corrigé

- **Domaine Asset Unity/3D & Hygiène Architecturale `GF001`/`GF002` (`gf-rules`, `gf-engine`)** :
  - Exemption des répertoires Unity/3D (`Assets/`, `Sources/`, `Sources~/`, `Samples~/`, `Packages/`) de `GF064` (`placed outside Asset domain`) lorsque `archetype = "auto"`.
  - Prise en charge de `domains.lfs_threshold_bytes` en secours de `domains.max_asset_bytes` et extraction de `read_utf8_source` (`GF001`/`GF002`/`GF052`).

## [0.6.1] - 2026-12-17

### Corrigé

- **Faux Positifs Unity & VRChat (`gf-core`, `gf-rules`, `gf-engine`)** :
  - Exemption de `Language::UnityYaml` (`.unity`, `.prefab`, `.mat`, `.asset`, `.controller`, `.anim`) de la limite de lignes `GF001`.
  - Repli binaire gracieux dans `file_loader` lorsque des assets Unity contiennent des données non-UTF-8.
  - Exemption de `package.json` racine autonome (`com.stock.*` hors dépôt) pour `UNITY-STOCK-PKG-COMMITTED` et de `<root_gov>.meta` (`garde.lock.meta`, `AGENTS.md.meta`, etc.) pour `UNITY-ORPHAN-META`.
  - Ajout de l'alias serde `lfs_threshold_bytes` vers `domains.max_asset_bytes` dans `garde-fou.toml`.

## [0.6.0] - 2026-12-17

### Ajouté

- **Skills & Synchronisation Hors-Ligne Blender → ALCOM/VPM → Unity → VRChat (`gf-core`, `gf-engine`)** :
  - Intégration embarquée des 4 packs de skills (`alcom-vpm-packager`, `blender-visual-groundtruth`, `unity-instrumented-parity`, `vrcfury-quest-ux`) installés automatiquement hors-ligne par `garde sync` et `garde init`.
- **Contexte Étendu (`LanguageId::UnityYaml`, `FrameworkId::Blender`, `FeatureId::VisualParity`, `FeatureId::VrcQuest`)** :
  - Détection automatique des fichiers YAML Unity (`.unity`, `.prefab`, `.mat`, `.asset`, `.controller`, `.anim`), de Blender (`.blend`, `visual_manifest.json`) et des fonctionnalités `visual-parity` / `vrc-quest` dans le moteur et la TUI.
- **Validations Unity, VRChat & Parité 3D (`GF064`, `GF080`, `GF081`)** :
  - Ajout des règles `UNITY-STOCK-PKG-COMMITTED`, `UNITY-YAML-MISSING-SCRIPT`, `VRCHAT-MIXED-WRITE-DEFAULTS`, `PARITY-INVALID-VISUAL-MANIFEST`, du contrôle `allowUnsafeCode: true` dans `.asmdef`, et des exclusions `.gitignore` (`**/com.stock.*/`, `Temp/AgentDiagnostics/`).

## [0.5.3] - 2026-12-16

### Corrigé

- **Frontière UTF-8 de l'extracteur PL/pgSQL `$tag$` (`gf-parsers`)** :
  - Découpage du suffixe de 120 caractères via `char_indices()` au lieu d'un décalage d'octets brut afin d'éviter toute panique sur des caractères multi-octets.

### Modifié

- **Dépendances & CI/CD** :
  - Mise à jour de `serde`, `serde_core` et `serde_derive` vers `1.0.230` et `serde_json` vers `1.0.157`.
  - Suppression des runners macOS défaillants des workflows GitHub Actions `ci` et `release` (cibles Linux et Windows conservées).

## [0.5.2] - 2026-12-03

### Ajouté

- **Mode adoption sur dépôt existant & `--scaffold` (`garde init`)** :
  - Détection automatique des dépôts existants (`src/` ou manifestes) pour ne plus générer de fichiers d'exemple (composants, styles, locales, assets, hooks, workflows) sauf avec `--scaffold` ; filtrage de `lefthook.yml` si `.husky/` existe et de `garde-fou.yml` si un workflow appelle déjà `garde`.
- **Tâches Storybook dans `Taskfile.yml` (`garde init`)** :
  - Génération des tâches `storybook` et `storybook:build` dans `Taskfile.yml` lorsque la feature `storybook` est activée.
- **Politique booléenne `*Props` React (`[clean_code] exempt_react_props`, `GF009`)** :
  - Ajout de `exempt_react_props` (exemption automatique par défaut des interfaces `*Props` TypeScript/TSX lorsque `frameworks = ["react"]` est actif).

### Corrigé

- **Template Storybook (`GF021`)** :
  - Passage de `ActionButtonProps` en privé de module dans `ActionButton.tsx` pour passer `garde check` avec zéro violation `GF021` même si `**/*.stories.tsx` est ignoré.
- **Comptage des paramètres tuples TypeScript (`GF003`)** :
  - Arrêt du dépliage de `tuple_type` dans les annotations de type (`kv: [string, string]`) tout en conservant le comptage des motifs `array_pattern` déstructurés.
- **Composants React déléguant leur JSX (`REACT-RULES-OF-HOOKS`)** :
  - Reconnaissance des fonctions `export function PascalCase(...)` et des fonctions typées `ReactElement` / `ReactNode` / `JSX.Element` / `ReactPortal` comme hôtes de Hooks valides même sans JSX direct dans le corps.
- **Graphes de compagnons et d'assets avec `ignore_paths` (`GF076`, `GF064`)** :
  - Vérification sur disque des compagnons `.stories.*`/tests ignorés pour `GF076` et détection des références d'assets dans les fichiers texte de `ignore_paths` pour `GF064` sans linter ces fichiers.
- **Shaders GLSL & `IntersectionObserver.rootMargin` (`GF060`)** :
  - Frontière de mot exigée avant les fonctions couleur CSS (`rgb(`, etc.), exemption des shaders GLSL et exemption de `rootMargin` pour les unités `px`.
- **Précision Panda CSS & M3E (`PANDA-ARBITRARY-OR-PRIMITIVE`, `M3E-*`)** :
  - Exemption des custom properties CSS (`--*`) et des fichiers `forme_token_globs` pour `PANDA-ARBITRARY-OR-PRIMITIVE`, ciblage strict de `opacity < 1` directement sous `_hover`, et acceptation des tokens `elevation0`–`elevation5`.
- **Barrels et entrypoints explicites (`GF007` vs `GF074`)** :
  - Exemption des `entrypoints` déclarés et des barrels purs `index.{ts,tsx,js,jsx,mts,mjs}` de la limite `GF007`.
- **Alias de types tuples nommés (`GF073`)** :
  - Exemption des déclarations `type Name = [T1, T2, T3]` et `readonly [...]` des diagnostics de tuples anonymes.
- **Filtrage des outils par langage sous `--strict-tools` (`GF043`)** :
  - Suppression des `GF043` pour les outils de formats (`rumdl`, `yamllint`, `taplo`, `stylelint`, `xmllint`) lorsque leur langage n'est pas déclaré dans `[project].languages`.
- **Clés JSX composées React (`REACT-JSX-KEY`)** :
  - Autorisation des clés composées associant un identifiant dynamique stable à l'index (ex. `` `${entry.id}-${ci}` ``) tout en bloquant toujours `key={index}` brut.

## [0.5.1] - 2026-12-03

### Ajouté

- **Profils de limites par scope (`[limits.overrides]`)** :
  - Ajout de `[limits.overrides."<glob>"]` dans `garde-fou.toml` pour relaxer les seuils (`GF001`–`GF009`) ou désactiver des règles (`disabled_rules` / `allow_rules`, ex. `GF064`, `GF073`) sur `*.stories.tsx` et `tests/**` sans exclure `tests/**` de la découverte `GF076`.
- **Répertoires compagnons TDD (`[tdd] test_dirs`)** :
  - Ajout de `tdd.test_dirs` (défaut `["tests/unit", "tests"]`) résolvant les compagnons `tests/unit/<name>.test.{ts,tsx}` en plus des tests colocalisés (`GF076`).
- **Validation de commits configurable (`[commits]`, `GF077`)** :
  - Support de l'alias `[commits]` avec `require_scope` et `min_subject_length` en complément de `allowed_scopes`.
- **Verrouillage cryptographique de fichiers arbitraires (`[integrity] locked_paths`, `GF070`)** :
  - Scellement `BLAKE3` dans `garde.lock` (`[locked_files]`) pour des fichiers et globs arbitraires (`eslint.config.js`, `Taskfile.yml`, `mise.toml`, `.husky/**`).
- **Entropie i18n `en` ↔ `fr` (`GF062`)** :
  - Détection inter-locales des valeurs alphabétiques (`/[a-zA-Z]{3,}/`) copiées-collées à l'identique entre `en` et `fr`.
- **Ratchet de migration CSS legacy (`[domains] legacy_css_sunset`, `GF061`)** :
  - Liste décroissante `legacy_css_sunset` interdisant tout nouveau fichier CSS brut et imposant le retrait des fichiers déjà migrés vers Panda CSS.
- **Algèbre de couleurs MD3 & déduplication commutative de recipes (`M3E-TONAL-PAIRING`, `PANDA-DUPLICATE-RECIPE-BASE`)** :
  - Extension de la vérification des paires tonales MD3 (`surfaceContainer`, `primaryFixed`, kebab-case, `var(--colors-*)`) sur `css`/`cva`/`sva`/`defineRecipe`/`defineSlotRecipe` (`Code` et `Forme`), et déduplication commutative intra/inter-fichiers des blocs `base`.
- **Hygiène des Error Boundaries React (`REACT-ERROR-BOUNDARY-STACK-LEAK`)** :
  - Interdiction du rendu JSX de `error.stack` sans garde `import.meta.env.DEV` ou `NODE_ENV !== 'production'`.

### Modifié

- Enrichissement des messages de remédiation `GF001`–`GF008` pour nommer explicitement le principe violé (`SRP`, `Parameter Object`, `DRY`, `KISS`) et l'action de refactorisation attendue.

### Corrigé

- **Règles frameworks scopées (`GF080`)** :
  - Activation de `MONGO-SCHEMA-STRICTNESS` uniquement si `mongoose` est actif ou importé, et de `CF-FORBIDDEN-NODE-API` uniquement si `cloudflare-workers` est actif.
- **Précision AST de `REACT-RULES-OF-HOOKS`** :
  - Reconnaissance des fonctions `render` CSF3 Storybook et des composants fléchés exportés (`export const Foo = ...`) tout en ignorant les méthodes non-React (`gl.useProgram`, `i18n.use`, `app.use`).
- **Exclusions `gitleaks` (`GF041`)** :
  - Prise en compte de `paths.ignore_paths`, des dossiers de build/skills par défaut (`.wireit/`, `.task/`, `storybook-static/`, `dist/`, `.agents/skills/`) et de `.gitignore`.

## [0.5.0] - 2026-11-29

### Ajouté

- **Unity, VRChat VPM, ShaderLab/HLSL VR & Packs d'Assets 3D (`GF064`, `GF071`, `GF080`–`GF081`)** :
  - Ajout de l'archétype de workspace `asset-3d`, du langage `shaderlab` et des profils de frameworks `unity` / `upm` / `vrchat` dans `garde init`, l'assistant TUI interactif, les fragments `garde sync` et les modèles `.gitignore`.
  - Ajout d'analyseurs et de règles natifs pour Unity C# (allocations dans `Update`, `FindObjectOfType`, `Camera.main`, sérialisation/cycle de vie), l'intégrité `.meta` / `.asmdef` et le graphe de cycles inter-assemblages (`GF071`), la validation VRChat Udon / VPM, la sûreté stéréo single-pass instanced ShaderLab/HLSL VR, et les budgets d'assets 3D.
- **Suite E2E Live Crucible avec Chaînes d'Outils Réelles** :
  - Ajout de la suite d'intégration `e2e_real_builds` (`task test:e2e*`) et du workflow `.github/workflows/e2e-ecosystems.yml` validant les builds réels, la génération de code et `garde check` post-build sur les écosystèmes Web/Edge, PHP/Symfony, Kotlin/Gradle, Python/`uv`, Rust/Go/C#, Dart/Flutter et Infra/Académique.

### Modifié

- Mise à niveau du schéma de cache incrémental `BLAKE3` vers `v23` pour les métadonnées Unity, VRChat et ShaderLab.

### Corrigé

- **Scaffolding Dart & Flutter** :
  - Passage des imports générés Flutter en URIs `package:`, exclusion des fichiers `l10n` générés lors de la découverte et conformité complète avec `dart analyze`.
- **Durcissement CI & Init** :
  - Exclusion des lockfiles de `yamllint`, ajout des modèles de démarrage PHP/Dart, mise entre guillemets de la description `#![no_std]` dans `Taskfile.yml` pour la conformité YAML 1.2, migration des GitHub Actions vers Node 24 et atteinte d'un taux de destruction de mutants de 100% sur `gf-core` et `gf-rules`.

## [0.4.0] - 2026-11-28

### Ajouté

- **Garde-fous Tuples Anonymes & Dépaquetage Global Dangereux (`GF073`)** :
  - Ajout des paramètres configurables `[clean_code]` `max_tuple_arity` (défaut `2`, autorisant les paires `(k, v)` et bloquant les tuples anonymes de 3+ éléments ; `0` pour tout interdire) et `forbid_global_tuple_unpacking` (défaut `true`).
  - Extracteurs AST/records natifs pour **Rust**, **Python** (avec exemption `except (...)`), **TypeScript/JavaScript**, **C#** (instructions top-level incluses) et **Dart 3+**.
- **Forteresse de Tests de Mutation Polyglotte à 100% (`GF052` / `GF081`)** :
  - Ajout du registre canonique `MutationStackSpec`, des tâches `Taskfile.yml` `mutate`, des entrées `.gitignore` et du tableau `AGENTS.md` pour les 8 langages de programmation : **Rust** (`cargo-mutants`), **TypeScript/JS** (`Stryker`), **Python** (`mutmut`), **Go** (`gremlins`), **Kotlin/JVM** (`PITest`), **C#/.NET** (`Stryker.NET`), **PHP** (`Infection`) et **Dart** (`mutation_test`).
  - Ajout de l'ingestion native des rapports Go `gremlins` JSON, Python `mutmut` JSON et Kotlin/JVM `PITest` XML en complément de `cargo-mutants` et `mutation-testing-elements` (`Stryker` / `Stryker.NET` / `Infection`), plus durcissement `GF081` de `stryker-config.json` et `infection.json`/`infection.json5`.
  - Relèvement du taux de destruction de mutants par défaut (`DEFAULT_MIN_MUTATION_SCORE` et défaut CLI `--mutants`) à **100%**.

### Modifié

- Refactorisation de tous les tuples anonymes de 3+ éléments du workspace Garde-fou en structures nommées et paires imbriquées pour un dogfooding à 100% sous `GF073` (`max_tuple_arity = 2`).
- Relèvement du seuil `[mutation] min_mutation_score` dans `garde-fou.toml` de `95%` à `100%`.

## [0.3.0] - 2026-11-26

### Ajouté

- **TUI style Charm, Live Watch & Pilotage CLI (`gf-cli`)** :
  - Moteur de rendu terminal pur Rust sûr inspiré de Lipgloss et Miette avec isolation stricte `NO_COLOR` et `--format agent|sarif`.
  - Mode surveillance temps réel (`garde check --watch`) et tableau de bord interactif multi-onglets (`garde tui` / `garde check -i`) avec copie presse-papiers OSC 52.
  - Configurateur interactif sans perte par cases à cocher (`garde config`) propulsé par `toml_edit` pour activer/désactiver archétypes, langages, frameworks, fonctionnalités et politiques sans perdre les commentaires TOML.
  - Sous-commandes de gestion du cache (`garde cache status|prune|clean`) et désinstalleur chirurgical (`garde uninstall --project|--self`, `garde eject`).
  - Localisation native FR/EN du CLI (`--locale auto|fr|en`, `locales/fr.toml`, `locales/en.toml`) vérifiée en dogfooding sous `GF062`.
- **Doctrine Exclusive des Chaînes d'Outils Modernes (`GF081`)** :
  - Impose `pnpm` pour JS/TS/Node (interdisant `npm`/`yarn`), `uv` pour Python (interdisant `pip`/`poetry`/`pipenv`/`setup.py`) et Gradle Kotlin DSL (`build.gradle.kts` + `libs.versions.toml`, interdisant Groovy `build.gradle`).
- **Langages Compilés — Go, Kotlin & C# 12/13 (`GF071`, `GF075`, `GF080`–`GF082`)** :
  - Analyseurs AST natifs `Tree-sitter` pour Go (`staticcheck`, satisfaction structurelle implicite d'interfaces), Kotlin (coroutines, `runCatching`, Gradle `.kts`) et C# 12/13 (constructeurs primaires `CS9124`, `async`/`CancellationToken`), plus ingestion `golangci-lint`, `go vet`, `detekt`, `ktlint` et `dotnet build`.
- **Node.js ESM & Stack MERN TypeScript** :
  - Garde-fous pour les imports protocole `node:`, middlewares/sécurité Express 5 et anti-injection NoSQL MongoDB/Mongoose.
- **Écosystèmes Industriels Python (`uv` exclusif)** :
  - Règles natives pour **Django 5.2/6.0**, **NiceGUI** (`io_bound`/`cpu_bound`/`app.storage`), **PyTorch / TensorFlow / Keras 3** (anti-pickle/HDF5, autograd VRAM, anti-fuite de données) et **LangChain / LangGraph** (`StateGraph` `END`, `recursion_limit`, anti-RCE/SSTI).
- **SQL Avancé & Bases de Données Procédurales (`GF080`–`GF082`)** :
  - **MariaDB** (`utf8mb4`, Online DDL, `COMMIT` implicite), **PostgreSQL Avancé** (RLS multi-tables, `SECURITY DEFINER`, PL/pgSQL `INTO STRICT`), **Oracle PL/SQL** (`AUTHID CURRENT_USER`, `FORALL`, `BULK COLLECT LIMIT`, `utPLSQL`) et ingestion JSON `zpa-cli`.
- **Diagrammes-as-Code & `i18n` Universel v2 (`GF062`, `GF080`)** :
  - Analyseurs pur Rust sûr **Mermaid v11** et **PlantUML** (structure, anti-XSS/anti-SSRF) pour fichiers autonomes et blocs de code fencés Markdown/Quarto.
  - Moteur `i18n` universel v2 supportant **ICU MessageFormat**, parité des variables (`I18N-PLACEHOLDER-MISMATCH`), Gettext `.po`/`.pot`, Flutter `.arb`, Fluent `.ftl` et Symfony XLIFF `.xlf`/`.xliff`.
- **PHP 8.4, Symfony 7, Doctrine ORM 3 & Twig 3** :
  - Analyseurs pur Rust sûr PHP 8.4 (`declare(strict_types=1)`, anti-`eval`/`unserialize`, superglobales, égalité lâche), Symfony 7 & Doctrine ORM 3 (service locator, injection DQL/SQL, `flush()` en boucle, `#[IsGranted]`, entités non-`final`), Twig 3 (`|raw`, style/script inline, `|trans`), graphe de cycles PSR-4 (`GF071`) et parseurs JSON `PHPStan`/`Psalm`.
- **Dart 3.6+ & Flutter 3.x** :
  - Lexer de commentaires imbriqués `/* /* */ */`, `use_build_context_synchronously` (`FLUTTER-BUILD-CONTEXT-ASYNC`), vérifications de cycle de vie `dispose()`, tokens de thème Material 3, tooltips a11y `IconButton`, exemptions `*.g.dart`/`*.freezed.dart`, graphe d'imports `package:` (`GF071`) et parseur JSON `dart analyze`.
- **Modding Minecraft (Kilt / Fabric / Quilt / NeoForge / Mixin) & Data Packs `.mcfunction` 1.21+** :
  - Garde-fous Mixin (`@Overwrite`, `@Redirect`, client-en-commun, `Thread.sleep` sur le thread tick), syntaxe Brigadier 1.21+ `.mcfunction` (macros `$` / `$(param)`, dossier singulier `data/<ns>/function/`, sélecteurs `@e` non bornés, cycles de récursion mutuelle `GF071`), audit Tier 2 (`pack.mcmeta`, `fabric.mod.json`, `*.mixins.json`) et parseur JSON `Spyglass`.

### Modifié

- Mise à niveau du schéma de cache incrémental `BLAKE3` vers `v22` pour couvrir tous les nouveaux extracteurs et métadonnées de workspace.
- Regroupement des violations d'écosystèmes Tier 1 dans `gf-core` (`extended_violations.rs` + `lang_rule_from.rs`) afin de préserver les invariants DAG acyclique (`GF071`) et fan-out (`GF007`).
- Reconnaissance de `CHANGELOGS.md` et des variantes localisées (`README.<lang>.md`, `CHANGELOGS.<lang>.md`) comme documents de gouvernance racine sous `GF063`.

## [0.2.1] - 2026-11-26

### Ajouté

- **Arsenal Proportionnel & 6 Archétypes de Workspace** :
  - Refonte de `garde init` avec zéro langage par défaut sur invocation vide et adaptation topologique pour `minimal`, `scripts` (PEP 723, scripts racine), `infra` (Docker Compose sans Rust), `knowledge` (Obsidian OFM `[[WikiLinks]]`, `![[embeds]]`, `.canvas`), `academic` (Jupyter `.ipynb` & Quarto `.qmd`) et `software`.

### Modifié

- Relèvement de la MSRV (`rust-version`) à `1.100` et épinglage de `garde-fou` dans `mise.toml`.

## [0.2.0] - 2026-11-26

### Ajouté

- **Ségrégation Architecturale des 6 Domaines (`GF060`–`GF066`)** :
  - Séparation hermétique des domaines `Code`, `Scripts`, `Forme`, `Texte`, `Contenus` et `Asset` avec détection de fuites inter-domaines, design tokens, symétrie `i18n`, pureté Markdown, intégrité des assets et `a11y` statique.
- **Forteresses Anti-Bypass, Tarjan DAG, Boundaries, KISS/YAGNI & TDD/Mutations (`GF052`, `GF070`–`GF077`)** :
  - Détecteur AST universel de contournements/suppressions et sceau cryptographique `BLAKE3` `garde.lock` (`garde lock`, `GF070`).
  - Détecteur déterministe `#![no_std]` de cycles de dépendances Tarjan (`GF071`) et contraintes `[[boundaries]]` / Atomic Design (`GF072`).
  - Détecteurs KISS/YAGNI (`GF073`–`GF075`), forteresse TDD d'assertions/parité (`GF076`), hook Conventional Commits (`garde commit-msg`, `GF077`) et porte de mutation (`GF052`).
- **Cœur Agentique (`garde sync`)** :
  - Assemblage modulaire de `AGENTS.md` à partir de fragments embarqués, installation `skills.sh` et vérification supply-chain.
- **Pipeline d'Ingestion d'Écosystèmes 3 Niveaux (`GF080`–`GF082`)** :
  - Analyseurs AST natifs, durcissement de configurations Tier 2 et parseurs d'outils externes Tier 3 pour Python (`ruff`, `mypy`, `pyright`), TypeScript & React 19 (`oxlint`, `biome`, `tsc`, JSONC `tsconfig`), POSIX Shell / Bash / PowerShell & pont AST `Dockerfile RUN` (`shellcheck`, `hadolint`, `PSScriptAnalyzer`), YAML 1.2 / Docker Compose / GitHub Actions (`yamllint`, `dclint`, `actionlint`, `zizmor`), CSS / XML / SVG / TOML / Markdown (`stylelint`, `xmllint`, `taplo`, `rumdl`, `markdownlint`), SQL & migrations PostgreSQL sans coupure (`squawk`, `sqruff`, `sqlfluff`), et stacks Web/Edge (Astro, React Router v7, Panda CSS, Material 3 Expressive, W3C HTML5 / WCAG 2.2 AA, Cloudflare Workers / Wrangler, Drizzle ORM).

## [0.1.0] - 2026-11-23

### Ajouté

- **Architecture Functional Core / Imperative Shell** :
  - Cœur `#![no_std]` + `alloc` (`gf-core`, `gf-rules`), parseurs `Tree-sitter` -> `UAST` sans E/S (`gf-parsers`), moteur de cache incrémental `BLAKE3` (`gf-engine`) et binaire CLI `garde` (`gf-cli`) avec formateurs `human`, `agent` et `sarif`.
- **Règles Fondamentales de Gouvernance (`GF000`–`GF050`)** :
  - Métriques structurelles SRP (`GF000`–`GF009`), détection de clones AST Type-2 (`GF020`), exports publics morts (`GF021`), sécurité Docker (`GF030`–`GF034`), détection native de secrets & portes `.gitignore` / Gitleaks / OSV-Scanner (`GF040`–`GF043`), et porte de couverture LCOV (`GF050`).
- **Distribution & Pipeline de Release Multi-OS** :
  - Scaffolding `garde init`, intégration `mise`, installeurs one-liner vérifiés par `SHA256SUMS` (`scripts/install.sh`, `scripts/install.ps1`) et workflow GitHub Actions multi-OS (`x86_64-unknown-linux-musl`, `aarch64-unknown-linux-gnu`, `x86_64-apple-darwin`, `aarch64-apple-darwin`, `x86_64-pc-windows-msvc`).

[0.5.0]: https://github.com/ArchiPiXL/garde-fou/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/ArchiPiXL/garde-fou/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/ArchiPiXL/garde-fou/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/ArchiPiXL/garde-fou/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/ArchiPiXL/garde-fou/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/ArchiPiXL/garde-fou/releases/tag/v0.1.0

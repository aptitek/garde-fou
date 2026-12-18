# Rust Quality Standards (Edition 2024)

## Safety, Error Handling & Idioms

- Forbid `unsafe`, `.unwrap()`, `.expect()`, `panic!()`, `todo!()`, `unimplemented!()`, and `dbg!()` in both production modules and tests (`GF010`).
- Forbid textual numeric casts (`format!(...).parse::<Num>()`, `.to_string().parse::<Num>()`, `RUST-TEXTUAL-NUMERIC-CAST`) and production Debug serialization (`format!("{x:?}")` outside `tracing::*`, `log::*`, `#[error(...)]`, `Err(...)`, and tests, `RUST-DEBUG-FORMAT-SERIALIZATION`, `GF080`).
- Never spawn `Command::new("curl")` or `Command::new("wget")` in production `Code` (`RUST-FORBIDDEN-SUBPROCESS`), and isolate all `std::process::Command` / `tokio::process::Command` invocations inside adapters declared in `[architecture].process_allowed_globs` or `io_allowed_crates` (`RUST-UNSCOPED-COMMAND`, `GF080`).
- Never neutralize mutation testing with `#[mutants::skip]` in pure crates (`GF070`; allowed only in authorized I/O adapters with an explicit `// mutants-skip-reason:` justification).
- Propagate recoverable failures algebraically via `Result<T, E>` (or applicative `Validation<T, E>`) using `?`, and document `# Errors` on every fallible public item.
- Prefer borrowed slices (`&str`, `&[T]`) over premature `.clone()`, deterministic `BTreeMap`/`BTreeSet` when output ordering matters, and small structs (`<= 2` booleans).
- Keep `cargo clippy --workspace --all-targets --all-features -- -D warnings` at zero warnings without `#[allow(...)]`.

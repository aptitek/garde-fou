//! Pure `#![no_std]` Tier 1 Rust AST red-team violations (`GF080`, `RUST-*`).

use serde::{Deserialize, Serialize};

/// Native Rust AST anti-evasion and runtime-safety violations (`GF080`, `RUST-*`).
#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub enum RustViolation {
    /// Textual numeric conversion via `format!(...).parse::<Num>()` or `.to_string().parse::<Num>()`.
    TextualNumericCast,
    /// Debug formatting `format!("{x:?}")` / `format!("{:?}", x)` in production code outside diagnostics/errors.
    DebugFormatSerialization,
    /// Hardcoded runtime `Command::new("curl")` or `Command::new("wget")` in production `Code`.
    ForbiddenSubprocess,
    /// `std::process::Command` / `tokio::process::Command` in `Code` outside authorized adapter globs.
    UnscopedCommand,
}

impl RustViolation {
    /// Canonical rule code (`RUST-*`).
    #[must_use]
    pub const fn code(self) -> &'static str {
        const CODES: [&str; 4] = [
            "RUST-TEXTUAL-NUMERIC-CAST",
            "RUST-DEBUG-FORMAT-SERIALIZATION",
            "RUST-FORBIDDEN-SUBPROCESS",
            "RUST-UNSCOPED-COMMAND",
        ];
        CODES[self as usize]
    }

    /// Actionable root-cause remediation.
    #[must_use]
    pub const fn remediation(self) -> &'static str {
        const FIXES: [&str; 4] = [
            "Use checked numeric conversions (`TryFrom`/`TryInto`, `f64::round` + checked bounds, or `num_traits`) instead of allocating a `String` and parsing it back.",
            "Implement explicit `Display`, `as_str()`, or structured `serde` serialization instead of `format!(\"{x:?}\")` in production logic (restrict `{:?}` to `tracing::*`, `log::*`, `#[error(...)]`, `Err(...)`, or tests).",
            "Never shell out to `curl` or `wget` at runtime in production code; use an explicit HTTP client adapter crate with timeouts and TLS verification.",
            "Isolate `std::process::Command` / `tokio::process::Command` inside adapter modules explicitly declared in `[architecture].process_allowed_globs` (or `io_allowed_crates`).",
        ];
        FIXES[self as usize]
    }
}

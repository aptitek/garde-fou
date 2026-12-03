//! Unit tests for `ReactPropsBoolPolicy` canonical cache tokens (`GF009`).

use gf_core::{CleanCodeConfig, ReactPropsBoolPolicy};

#[test]
fn react_props_bool_policy_tokens_and_cache_fragment_are_distinct() {
    assert_eq!(ReactPropsBoolPolicy::Auto.as_str(), "auto");
    assert_eq!(ReactPropsBoolPolicy::Exempt.as_str(), "exempt");
    assert_eq!(ReactPropsBoolPolicy::Enforce.as_str(), "enforce");

    let mut cfg = CleanCodeConfig::strict_defaults();
    assert!(cfg.canonical_fragment().contains("rp=auto"));
    cfg.react_props_policy = ReactPropsBoolPolicy::Exempt;
    assert!(cfg.canonical_fragment().contains("rp=exempt"));
    cfg.react_props_policy = ReactPropsBoolPolicy::Enforce;
    assert!(cfg.canonical_fragment().contains("rp=enforce"));
}

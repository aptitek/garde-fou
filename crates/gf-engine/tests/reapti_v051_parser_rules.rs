//! Non-regression tests for v0.5.1 reapti parser & rule fixes (#2, #3, #5, #6, #7, #8, #10, #11).

use std::collections::BTreeSet;
use std::fmt::Write as _;

use gf_core::{
    Config, FrameworkId, LangRuleFinding, ReactPropsBoolPolicy, RepoPath, ScannerPolicy,
};
use gf_parsers::{parse_source, parse_source_with_context};
use gf_rules::evaluate_document;

type Res = Result<(), Box<dyn std::error::Error>>;

#[test]
fn issue_2_gf003_ts_tuple_param_counts_direct_parameters_only() -> Res {
    let src = "\
const setAttr = (h: AnalogClockHost, sel: string, kv: [string, string]) => {
  findEl(h, sel)?.setAttribute(kv[0], kv[1]);
};
";
    let doc = parse_source(&RepoPath::new("src/clock.ts")?, src)?;
    assert_eq!(doc.callables.len(), 1);
    assert_eq!(doc.callables[0].param_count, 3);
    let mut cfg = Config::strict_defaults();
    cfg.limits.max_parameters = 3;
    let diags = evaluate_document(&doc, &cfg);
    assert!(!diags.iter().any(|d| d.rule_id == "GF003"));
    Ok(())
}

fn assert_lang_rule(ok_path: &str, ok_src: &str, bad_src: &str, code: &str) -> Res {
    let ok_doc = parse_source(&RepoPath::new(ok_path)?, ok_src)?;
    assert!(!ok_doc.lang_rule_findings.iter().any(|f| f.code() == code));
    let bad_doc = parse_source(&RepoPath::new("src/Bad.tsx")?, bad_src)?;
    assert!(bad_doc.lang_rule_findings.iter().any(|f| f.code() == code));
    Ok(())
}

#[test]
fn issue_3_react_rules_of_hooks_allows_pascal_case_delegating_component() -> Res {
    let ok_src = "\
export function EditableImage(props: EditableImageProps): ReactElement {
  const [st, setState] = React.useState(() => createInitialState(props));
  return renderRoot(props, { st, setState });
}
";
    let bad_src = "function plainHelper() { return React.useState(0); }\n";
    assert_lang_rule(
        "src/EditableImage.tsx",
        ok_src,
        bad_src,
        "REACT-RULES-OF-HOOKS",
    )
}

#[test]
fn issue_5_gf060_exempts_glsl_shaders_and_intersection_observer_root_margin() -> Res {
    let ok_src = "\
const FRAG = `precision mediump float;
vec3 hsv2rgb(vec3 c) { return c; }
vec3 h = rgb2hsv(vec3(1.0));
void main() { gl_FragColor = vec4(h, 1.0); }`;
export function initObs(el: Element, cb: () => void) {
  observeIntersection(el, cb, { rootMargin: '160px' });
  return FRAG;
}
";
    let ok_doc = parse_source(&RepoPath::new("src/shader.ts")?, ok_src)?;
    let cfg = Config::strict_defaults();
    let ok_gf060: Vec<_> = evaluate_document(&ok_doc, &cfg)
        .into_iter()
        .filter(|d| d.rule_id == "GF060")
        .collect();
    assert!(ok_gf060.is_empty(), "unexpected GF060: {ok_gf060:?}");

    let bad_src = "export const bad = { color: 'rgb(255, 0, 0)', width: '160px' };\n";
    let bad_doc = parse_source(&RepoPath::new("src/bad.ts")?, bad_src)?;
    let bad_gf060_count = evaluate_document(&bad_doc, &cfg)
        .into_iter()
        .filter(|d| d.rule_id == "GF060")
        .count();
    assert_eq!(bad_gf060_count, 2);
    Ok(())
}

#[test]
fn issue_6_panda_and_m3e_allow_custom_props_hover_reveal_and_elevation_tokens() -> Res {
    let ok_src = "\
export const railRecipe = defineSlotRecipe({
  base: {
    root: {
      '--m3e-nav-rail-compact-width': '3.5rem',
      '--m3e-nav-rail-inline-padding': '0px',
      boxShadow: 'elevation1',
      _hover: {
        '& [data-pill=\"true\"]': { opacity: 1, pointerEvents: 'auto' },
      },
    },
  },
});
";
    let cfg = Config::strict_defaults();
    let ok_doc = parse_source_with_context(
        &RepoPath::new("src/tokens/slot-recipes.ts")?,
        ok_src,
        &cfg.domains,
        None,
    )?;
    let diags = evaluate_document(&ok_doc, &cfg);
    assert!(
        !diags.iter().any(|d| d.rule_id == "GF080"),
        "unexpected GF080: {diags:?}"
    );

    let bad_src = "\
export const badStyle = css({
  boxShadow: '0 4px 12px black',
  _hover: { opacity: 0.8 },
});
";
    let bad_doc = parse_source_with_context(
        &RepoPath::new("src/components/Bad.tsx")?,
        bad_src,
        &cfg.domains,
        None,
    )?;
    let codes: BTreeSet<&str> = bad_doc
        .lang_rule_findings
        .iter()
        .map(LangRuleFinding::code)
        .collect();
    assert!(codes.contains("M3E-RAW-ELEVATION-SHAPE-TYPO"));
    assert!(codes.contains("M3E-TOUCH-TARGET-AND-STATE-LAYER"));
    Ok(())
}

#[test]
fn issue_7_gf007_exempts_explicit_barrel_and_entrypoint_files() -> Res {
    let mut barrel = String::new();
    for i in 0..20 {
        writeln!(barrel, "export {{ Item{i} }} from './item-{i}';")?;
    }
    let cfg = Config::strict_defaults();
    let idx_doc = parse_source(&RepoPath::new("src/theme/index.ts")?, &barrel)?;
    assert!(
        !evaluate_document(&idx_doc, &cfg)
            .iter()
            .any(|d| d.rule_id == "GF007")
    );

    let mut noisy = String::new();
    for i in 0..20 {
        writeln!(noisy, "import {{ fn{i} }} from './m-{i}';")?;
    }
    noisy.push_str("export function run() { return fn0(); }\n");
    let svc_doc = parse_source(&RepoPath::new("src/service.ts")?, &noisy)?;
    assert!(
        evaluate_document(&svc_doc, &cfg)
            .iter()
            .any(|d| d.rule_id == "GF007")
    );
    Ok(())
}

#[test]
fn issue_8_gf073_allows_named_ts_tuple_type_aliases() -> Res {
    let ok_src = "export type RgbVec3 = readonly [number, number, number];\n";
    let cfg = Config::strict_defaults();
    let ok_doc = parse_source(&RepoPath::new("src/color.ts")?, ok_src)?;
    assert!(
        !evaluate_document(&ok_doc, &cfg)
            .iter()
            .any(|d| d.rule_id == "GF073")
    );

    let bad_src = "export function tri(v: [number, number, number]): number { return v[0]; }\n";
    let bad_doc = parse_source(&RepoPath::new("src/tri.ts")?, bad_src)?;
    assert!(
        evaluate_document(&bad_doc, &cfg)
            .iter()
            .any(|d| d.rule_id == "GF073")
    );
    Ok(())
}

#[test]
fn issue_10_gf009_react_props_interface_exemption_respects_policy() -> Res {
    let src = "\
export interface BadgeProps {
  disabled?: boolean;
  readOnly?: boolean;
  loading?: boolean;
  interactive?: boolean;
}
";
    let doc = parse_source(&RepoPath::new("src/Badge.tsx")?, src)?;

    let mut react_cfg = Config::strict_defaults();
    react_cfg.project.frameworks.insert(FrameworkId::React);
    assert!(
        !evaluate_document(&doc, &react_cfg)
            .iter()
            .any(|d| d.rule_id == "GF009")
    );

    react_cfg.clean_code.react_props_policy = ReactPropsBoolPolicy::Enforce;
    assert!(
        evaluate_document(&doc, &react_cfg)
            .iter()
            .any(|d| d.rule_id == "GF009")
    );

    let mut plain_cfg = Config::strict_defaults();
    plain_cfg.clean_code.react_props_policy = ReactPropsBoolPolicy::Exempt;
    assert!(
        !evaluate_document(&doc, &plain_cfg)
            .iter()
            .any(|d| d.rule_id == "GF009")
    );
    assert_eq!(plain_cfg.tools.css.stylelint, ScannerPolicy::Auto);
    Ok(())
}

#[test]
fn issue_11_react_jsx_key_allows_stable_composite_key_but_flags_raw_index() -> Res {
    let ok_src = "\
export function List({ entry }: { entry: { id: string; children: ReactNode[] } }) {
  return <div>{entry.children.map((child, ci) => <Box key={`${entry.id}-${ci}`}>{child}</Box>)}</div>;
}
";
    let bad_src = "export function BadList({ items }: { items: string[] }) { return <div>{items.map((item, idx) => <span key={idx}>{item}</span>)}</div>; }\n";
    assert_lang_rule("src/List.tsx", ok_src, bad_src, "REACT-JSX-KEY")
}

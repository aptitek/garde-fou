//! Unity `ShaderLab` & HLSL/CGINC static analyzer (`SHADER-*` under `GF080`).

use gf_core::tool_ingest::LangRuleFinding;
use gf_core::unity_summary::{ShaderFileSummary, ShaderStereoState};
use gf_core::unity_violations::ShaderViolation;

use super::diag_builder::push_lang_finding;

const BUILTIN_MULTI_COMPILE_PREFIXES: &[&str] = &[
    "multi_compile_fwdbase",
    "multi_compile_fwdadd",
    "multi_compile_fog",
    "multi_compile_instancing",
    "multi_compile_shadowcaster",
    "multi_compile_particles",
];

fn extract_include_path(trimmed: &str) -> Option<String> {
    let rest = trimmed.strip_prefix("#include")?.trim();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(String::from(&rest[..end]))
}

fn check_grabpass_and_keywords(trimmed: &str, line_no: usize, out: &mut Vec<LangRuleFinding>) {
    if let Some(idx) = trimmed.find("GrabPass") {
        let rest = trimmed[idx + 8..].trim();
        if rest.starts_with('{') && !rest.contains('"') && rest.contains('}') {
            push_lang_finding(
                out,
                ShaderViolation::UnnamedGrabPassOrKeywordBloat,
                line_no,
                String::from(
                    "Unnamed `GrabPass {}` forces per-object framebuffer copies; name it `GrabPass { \"_SharedGrabTex\" }`",
                ),
            );
        }
    }
    if let Some(rest) = trimmed.strip_prefix("#pragma ") {
        let rest = rest.trim();
        let is_global_mc = rest.starts_with("multi_compile ")
            && !rest.starts_with("multi_compile_local ")
            && !BUILTIN_MULTI_COMPILE_PREFIXES
                .iter()
                .any(|p| rest.starts_with(p));
        if is_global_mc {
            push_lang_finding(
                out,
                ShaderViolation::UnnamedGrabPassOrKeywordBloat,
                line_no,
                String::from(
                    "Global `#pragma multi_compile` consumes scarce global shader keywords; prefer `#pragma shader_feature_local`",
                ),
            );
        }
    }
}

#[derive(Default)]
struct BlockCounters {
    braces: i32,
    cg: i32,
    hlsl: i32,
    pp_if: i32,
}

impl BlockCounters {
    fn update(&mut self, trimmed: &str, line_no: usize, out: &mut Vec<LangRuleFinding>) {
        let opens = i32::try_from(trimmed.bytes().filter(|&b| b == b'{').count()).unwrap_or(0);
        let closes = i32::try_from(trimmed.bytes().filter(|&b| b == b'}').count()).unwrap_or(0);
        self.braces += opens - closes;
        if self.braces < 0 {
            push_lang_finding(
                out,
                ShaderViolation::UnbalancedBlock,
                line_no,
                String::from("Unmatched closing `}`"),
            );
            self.braces = 0;
        }
        match trimmed {
            "CGPROGRAM" | "CGINCLUDE" => self.cg += 1,
            "ENDCG" => self.cg -= 1,
            "HLSLPROGRAM" | "HLSLINCLUDE" => self.hlsl += 1,
            "ENDHLSL" => self.hlsl -= 1,
            _ if trimmed.starts_with("#if") => self.pp_if += 1,
            _ if trimmed.starts_with("#endif") => self.pp_if -= 1,
            _ => {}
        }
    }

    fn finalize(self, last_line: usize, out: &mut Vec<LangRuleFinding>) {
        if self.braces != 0 || self.cg != 0 || self.hlsl != 0 || self.pp_if != 0 {
            push_lang_finding(
                out,
                ShaderViolation::UnbalancedBlock,
                last_line,
                String::from(
                    "Unbalanced ShaderLab/HLSL block (`{}` / `CGPROGRAM`..`ENDCG` / `HLSLPROGRAM`..`ENDHLSL` / `#if`..`#endif`)",
                ),
            );
        }
    }
}

fn classify_stereo(source: &str, has_vertex_pragma: bool) -> (ShaderStereoState, bool) {
    let provides = source.contains("UNITY_VERTEX_INPUT_INSTANCE_ID")
        && (source.contains("UNITY_VERTEX_OUTPUT_STEREO")
            || source.contains("UNITY_INITIALIZE_VERTEX_OUTPUT_STEREO"));
    let inline_vert = source.contains("SV_POSITION")
        || source.contains("UnityObjectToClipPos")
        || source.contains("TransformObjectToHClip");
    let state = if !has_vertex_pragma {
        ShaderStereoState::NoVertexPragma
    } else if provides {
        ShaderStereoState::InlineStereoReady
    } else if inline_vert {
        ShaderStereoState::InlineMissingStereo
    } else {
        ShaderStereoState::DelegatedToInclude
    };
    (state, provides)
}

/// Parses a `ShaderLab` / HLSL / CGINC / Compute file and returns `(summary, local_findings)`.
#[must_use]
pub fn analyze_shader_source(source: &str) -> (ShaderFileSummary, Vec<LangRuleFinding>) {
    let mut findings = Vec::new();
    let mut includes = Vec::new();
    let mut counters = BlockCounters::default();
    let mut has_vertex_pragma = false;
    let mut line_count: usize = 0;

    for (idx, raw) in source.lines().enumerate() {
        line_count = idx + 1;
        let code = raw.split("//").next().unwrap_or("").trim();
        if code.is_empty() {
            continue;
        }
        counters.update(code, line_count, &mut findings);
        if let Some(inc) = extract_include_path(code) {
            includes.push((u32::try_from(line_count).unwrap_or(1), inc));
        }
        has_vertex_pragma |= code.starts_with("#pragma vertex ");
        check_grabpass_and_keywords(code, line_count, &mut findings);
    }
    counters.finalize(line_count.max(1), &mut findings);
    let (stereo_state, provides_stereo_macros) = classify_stereo(source, has_vertex_pragma);
    (
        ShaderFileSummary {
            includes,
            stereo_state,
            provides_stereo_macros,
        },
        findings,
    )
}

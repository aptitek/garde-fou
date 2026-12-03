//! Pure `#![no_std]` cross-locale i18n copy-paste entropy check (`GF062`).

use alloc::format;
use alloc::vec::Vec;

use gf_core::{Diagnostic, Span, TexteDocument, UastDocument};

use crate::checks::{SourceLoc, rule_error as domain_diag};

fn is_locale_family(locale: &str, prefix: &str) -> bool {
    locale.eq_ignore_ascii_case(prefix)
        || (locale
            .get(..prefix.len())
            .is_some_and(|p| p.eq_ignore_ascii_case(prefix))
            && matches!(locale.as_bytes().get(prefix.len()), Some(b'-' | b'_')))
}

fn has_alpha_run_ge_3(text: &str) -> bool {
    let (mut depth, mut run) = (0_u32, 0_u32);
    for b in text.bytes() {
        match b {
            b'{' => {
                depth = depth.saturating_add(1);
                run = 0;
            }
            b'}' => {
                depth = depth.saturating_sub(1);
                run = 0;
            }
            c if depth == 0 && c.is_ascii_alphabetic() => {
                run = run.saturating_add(1);
                if run >= 3 {
                    return true;
                }
            }
            _ => run = 0,
        }
    }
    false
}

/// Detects untranslated alphabetic values (`/[a-zA-Z]{3,}/`) copied verbatim between `en` and `fr`.
pub fn check_en_fr_copy_paste(
    locale_docs: &[(&UastDocument, &TexteDocument)],
    out: &mut Vec<Diagnostic>,
) {
    let en_docs: Vec<(&UastDocument, &TexteDocument)> = locale_docs
        .iter()
        .copied()
        .filter(|(_, t)| is_locale_family(&t.locale, "en"))
        .collect();
    let fr_docs: Vec<(&UastDocument, &TexteDocument)> = locale_docs
        .iter()
        .copied()
        .filter(|(_, t)| is_locale_family(&t.locale, "fr"))
        .collect();
    for &(_, en_t) in &en_docs {
        for &(fr_doc, fr_t) in &fr_docs {
            if en_t.domain != fr_t.domain {
                continue;
            }
            compare_locale_pair(en_t, fr_doc, fr_t, out);
        }
    }
}

fn compare_locale_pair(
    en_t: &TexteDocument,
    fr_doc: &UastDocument,
    fr_t: &TexteDocument,
    out: &mut Vec<Diagnostic>,
) {
    for (key, en_raw) in &en_t.values_by_key {
        let Some(fr_raw) = fr_t.values_by_key.get(key) else {
            continue;
        };
        let (en_val, fr_val) = (en_raw.trim(), fr_raw.trim());
        if en_val == fr_val && has_alpha_run_ge_3(en_val) {
            out.push(domain_diag(
                "GF062",
                format!(
                    "untranslated copy-paste for key `{key}`: locale `{}` duplicates `{}` value `{fr_val}`",
                    fr_t.locale, en_t.locale
                ),
                "Translate the string into the target locale instead of copying the source-locale value verbatim.",
                SourceLoc::new(&fr_doc.path, Span::FIRST),
            ));
        }
    }
}

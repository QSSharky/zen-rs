// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B263: backs queue Q3114 score — original
// `ZenUBSidebarProvider.sys.mjs:52-58`, size 7 — the score CLOSURE
// inside startQuery (the :51 capture: the mapped tokens). The
// port-unit is the STANDALONE function over the capture (the FIRST
// parameter — the closure body rides VERBATIM): text =
// text.toLowerCase() (:53 — the REASSIGNMENT: the division rides
// the LOWERCASED text length); the every/includes gate (:54 — a
// missing token -> 0); the sum (:57 — reduce sum of token.length
// over text.length). The f64 shape rides the JS number. QUIRKS
// (probe SC3/SC5/SC8 — RECORDED, NOT fixed): (1) the NaN leg —
// empty tokens + empty text -> 0/0 = NaN (IEEE division — the
// Rust f64 mirrors it without panicking); (2) CASE-SENSITIVITY —
// the tokens compare VERBATIM against the lowercased text (an
// uppercase token NEVER matches — the :51 lowerCaseValue mapping
// is what keeps the domain lowercase); (3) the score can EXCEED 1
// (the sum counts EVERY token — overlapping tokens inflate). The
// adders' truthiness use (!score(label), the match.score filter)
// is OUT of cluster. Pins from probe b263_probe.js SC1-SC8 (Node
// v24 host-language reimplementation; NOT original-code runs).
// Citation: ZenUBSidebarProvider.sys.mjs:52-58 — the queue row
// Q3114 (own line, exact).
#![forbid(unsafe_code)]

use rewritten_rust::zen::urlbar::score;

#[test]
fn unit_ratio_all_tokens_present() {
    // SC1: every token present — sum of token lengths / lowercased
    // text length: "abc" over "xabcy" -> 3/5.
    let r = score(&["abc".to_string()], "xabcy");
    assert!((r - 0.6).abs() < 1e-12, "ratio 3/5, got {r}");
}

#[test]
fn unit_missing_token_zero() {
    // SC2: one token missing from the text -> 0 (the every gate).
    assert_eq!(score(&["abc".to_string(), "xyz".to_string()], "xabcy"), 0.0);
}

#[test]
fn unit_nan_quirk_empty_tokens_empty_text() {
    // SC3: the NaN leg — empty tokens + empty text: every() is
    // vacuously true, the sum is 0, 0/0 = NaN (RECORDED quirk —
    // the IEEE division mirrors the JS 0/0; NOT fixed).
    assert!(score(&[], "").is_nan());
}

#[test]
fn unit_case_sensitivity_both_directions() {
    // SC5/SC6: the tokens compare VERBATIM against the LOWERCASED
    // text — an uppercase token never matches (0), while the text
    // itself is lowercased ("ABC" -> "abc" matches "abc" -> 3/3 = 1).
    assert_eq!(score(&["ABC".to_string()], "abc"), 0.0);
    let r = score(&["abc".to_string()], "ABC");
    assert!((r - 1.0).abs() < 1e-12, "lowercased text leg, got {r}");
}

#[test]
fn unit_sum_over_one_possible() {
    // SC8: the sum counts EVERY token — overlapping tokens inflate
    // the score above 1 ("aa" + "a" over "aa" -> 3/2 = 1.5).
    let r = score(&["aa".to_string(), "a".to_string()], "aa");
    assert!((r - 1.5).abs() < 1e-12, "sum > 1 leg, got {r}");
}

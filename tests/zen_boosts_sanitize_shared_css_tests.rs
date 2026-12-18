// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `sanitize_shared_css` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:928` (Q0567 — the
// BOTTOM-UP link of the seam-closure chain to Q0565 §9 row #144):
// the shared-CSS sanitizer (pure string/regex — NO deps). Pins from
// probe b283_probe.js F1-F8 (Node v24 host-language reimplementation
// with the VERBATIM regexes; NOT original-code runs). Citation:
// ZenBoostsManager.sys.mjs:928 — the queue row Q0567 (exact line,
// no ranges).
use rewritten_rust::zen::boosts::manager_ops::sanitize_shared_css;

// F1 nullish: String(null || "") / String(undefined || "") /
// String("" || "") — ALL → "" (the three replaces on "" → "").
#[test]
fn sanitize_nullish_empty() {
    assert_eq!(sanitize_shared_css(None), "");
    assert_eq!(sanitize_shared_css(Some("")), "");
}

// F2 backslashes: "a\b" → "ab"; "a\b\c\" → "abc" (ALL, global).
#[test]
fn sanitize_backslashes() {
    assert_eq!(sanitize_shared_css(Some("a\\b")), "ab");
    assert_eq!(sanitize_shared_css(Some("a\\b\\c\\")), "abc");
}

// F2-doc/F6 the DOC-COMMENT example: "u\72l()" → "u72l()" (the
// backslash goes FIRST — steps 2/3 see no escape); the full
// scenario "u\72l(url(1))" → step 1 "u72l(url(1))" → step 3:
// "url(1)" (\b between "(" and "u") → "u72l(none)".
#[test]
fn sanitize_doc_comment_scenario() {
    assert_eq!(sanitize_shared_css(Some("u\\72l()")), "u72l()");
    assert_eq!(sanitize_shared_css(Some("u\\72l(url(1))")), "u72l(none)");
}

// F3 @import basic: the WHOLE match → the SINGLE SPACE " " (NOT
// empty); case-insensitive («@IMPORT x» → " ").
#[test]
fn sanitize_import_basic() {
    assert_eq!(sanitize_shared_css(Some("@import url(x);")), " ");
    assert_eq!(sanitize_shared_css(Some("@IMPORT x")), " ");
}

// F3 @import boundaries: «@importfoo» SURVIVES (no \b between t|f);
// «@import{color:red}» → " {color:red}" (the greedy [^;{]*; stops
// at the {); «@import x{y}» → " {y}".
#[test]
fn sanitize_import_boundaries() {
    assert_eq!(sanitize_shared_css(Some("@importfoo")), "@importfoo");
    assert_eq!(
        sanitize_shared_css(Some("@import{color:red}")),
        " {color:red}"
    );
    assert_eq!(sanitize_shared_css(Some("@import x{y}")), " {y}");
}

// F4 resources basic: url/src/image-set/image → "none"
// (caseless; the ALTERNATION ORDER image-set BEFORE image; multiple
// matches — all non-overlapping).
#[test]
fn sanitize_resources_basic() {
    assert_eq!(sanitize_shared_css(Some("url(a)")), "none");
    assert_eq!(sanitize_shared_css(Some("URL(A)")), "none");
    assert_eq!(sanitize_shared_css(Some("src(x)")), "none");
    assert_eq!(sanitize_shared_css(Some("image-set(x)")), "none");
    assert_eq!(sanitize_shared_css(Some("image(x)")), "none");
    assert_eq!(sanitize_shared_css(Some("url(a) url(b)")), "none none");
}

// F4 resources edges: «ximage-set(y)» SURVIVES (no \b — x|i both
// word); «url(a» (no close) still matches → "none" (the OPTIONAL
// closing paren); «url((a))» → "none)" (the class [^)]* STOPS at
// the FIRST ); «src: foo» SURVIVES (no paren).
#[test]
fn sanitize_resources_edges() {
    assert_eq!(sanitize_shared_css(Some("ximage-set(y)")), "ximage-set(y)");
    assert_eq!(sanitize_shared_css(Some("url(a")), "none");
    assert_eq!(sanitize_shared_css(Some("url((a))")), "none)");
    assert_eq!(sanitize_shared_css(Some("src: foo")), "src: foo");
}

// F5/F7 CHAIN ORDER: "@import url(x);" — step 2 consumes the WHOLE
// thing (the greedy [^;{]*; up to and incl. the ;) → " "; the mixed
// case: step 2 «@import x» (to the END) → " ", step 3 «url(a)» →
// "none" — the result KEEPS the two trailing spaces (the original
// space after ; + the replacement space).
#[test]
fn sanitize_chain_order() {
    assert_eq!(sanitize_shared_css(Some("@import url(x);")), " ");
    assert_eq!(
        sanitize_shared_css(Some("background: url(a) red; @import x")),
        "background: none red;  "
    );
}

// F7b the replacement is the SINGLE SPACE (NOT empty) — «a @import
// b»: the greedy [^;{]*; consumes «@import b» (to the END — no ;
// or { after) → the match REPLACED by " " → "a " + " " = "a  ".
#[test]
fn sanitize_space_not_empty() {
    assert_eq!(sanitize_shared_css(Some("a @import b")), "a  ");
}

// F8 purity: identical input twice — identical output; ×1000 runs
// (the convention).
#[test]
fn sanitize_purity_1000_calls() {
    let out1 = sanitize_shared_css(Some("@import url(a); color: red"));
    for _ in 0..1000 {
        assert_eq!(
            sanitize_shared_css(Some("@import url(a); color: red")),
            out1,
            "purity violated"
        );
    }
}

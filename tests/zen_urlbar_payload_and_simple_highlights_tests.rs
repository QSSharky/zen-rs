// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `payloadAndSimpleHighlights(tokens, payloadInfo)` —
// `src/zen/urlbar/ZenUBActionsProvider.sys.mjs:77-135` (Q3081 — size 59,
// medium): the result-payload SHAPER — the payloadInfo entries leg (array
// unpack [value, highlightType?] / `!= undefined` skip), the title fallback
// (URL displayHostPort seam + try/catch), the displayUrl leg (prepareUrlForDisplay
// seam + the Undefined highlightType COPY), the fixed-list truncation
// (displayUrl/title/suggestion at MAX_TEXT_LENGTH=255) and the token-matching
// leg (the JS ternary: array values MAP per subval — the two-shape divergence
// rides HighlightLeg). Pins from probe b269_probe.js P1-P18+P14b (25 goldens —
// Node host-language reimplementation; NOT original-code runs). Engine-oracle
// constants VERBATIM: UrlbarShared.mjs:403 (MAX_TEXT_LENGTH 255) / :408
// (HIGHLIGHT.TYPED 1). Per-branch suite (size > 20): entries / skip legs /
// fallback guard legs / truncation / token matching / ordering.
use rewritten_rust::zen::urlbar::urlbar_providers::{
    payload_and_simple_highlights, HighlightLeg, PayloadAndSimpleHighlights, PayloadValue,
    HIGHLIGHT_TYPED, MAX_TEXT_LENGTH,
};
use std::borrow::Cow;

// --- helpers (test-side mirrors of the probe seams) -------------------------

fn s(v: &str) -> PayloadValue<'_> {
    PayloadValue::Str(Cow::Borrowed(v))
}
fn n(v: f64) -> PayloadValue<'static> {
    PayloadValue::Num(v)
}
fn b(v: bool) -> PayloadValue<'static> {
    PayloadValue::Bool(v)
}
fn a(v: Vec<PayloadValue<'static>>) -> PayloadValue<'static> {
    PayloadValue::Arr(v)
}
const NULL: PayloadValue<'static> = PayloadValue::Null;
const UNDEF: PayloadValue<'static> = PayloadValue::Undefined;
const OPAQUE: PayloadValue<'static> = PayloadValue::Opaque;

#[derive(Debug, Clone, PartialEq)]
struct Match {
    v: String,
    t: String,
}

fn num_s(v: f64) -> String {
    if v.is_finite() && v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        format!("{}", v)
    }
}

fn ser_pv(v: &PayloadValue<'_>) -> String {
    match v {
        PayloadValue::Str(cow) => cow.to_string(),
        PayloadValue::Num(x) => num_s(*x),
        PayloadValue::Bool(x) => x.to_string(),
        PayloadValue::Arr(items) => {
            let inner: Vec<String> = items.iter().map(ser_pv).collect();
            format!("[{}]", inner.join(","))
        }
        PayloadValue::Null => "null".to_string(),
        PayloadValue::Undefined => "__undefined__".to_string(),
        PayloadValue::Opaque => "__opaque__".to_string(),
    }
}

// dhp — new URL(url).URI.displayHostPort; "not a url" = the parse-failure leg.
fn dhp(url: &str) -> Option<String> {
    if url == "not a url" {
        return None;
    }
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))
        .unwrap_or(url);
    let host = rest.split('/').next().unwrap_or(rest);
    Some(host.to_string())
}

// puf — UrlbarShared.prepareUrlForDisplay (host-conducted; the typeof branch
// is visible in the recorded string).
fn puf(v: &PayloadValue<'_>) -> String {
    match v {
        PayloadValue::Str(cow) => format!("disp:{}", cow),
        _ => "disp:nonstring".to_string(),
    }
}

// gtm — UrlbarShared.getTokenMatches (empty tokens -> no matches).
fn gtm(tokens: &[String], value: &PayloadValue<'_>, ty: &PayloadValue<'_>) -> Vec<Match> {
    if tokens.is_empty() {
        return Vec::new();
    }
    vec![Match {
        v: ser_pv(value),
        t: ser_pv(ty),
    }]
}

const T1: &[&str] = &["tok1"];
fn tokens1() -> Vec<String> {
    vec!["tok1".to_string()]
}

fn get<'x>(payload: &'x [(&str, PayloadValue<'x>)], name: &str) -> Option<&'x PayloadValue<'x>> {
    payload.iter().find(|(k, _)| *k == name).map(|(_, v)| v)
}

fn run<'a>(
    tokens: Option<&[String]>,
    info: &[(&'a str, PayloadValue<'a>)],
) -> PayloadAndSimpleHighlights<'a, Match> {
    payload_and_simple_highlights(tokens, info, dhp, puf, |ts, v, t| gtm(ts, v, t))
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_p1_basic_strings() {
    // P1: plain strings — passthrough; no highlightTypes (loop empty); the
    // truthy title blocks the fallback.
    let info = [
        ("suggestion", s("hello")),
        ("title", s("World")),
        ("zenCommand", s("cmd-1")),
    ];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload,
        vec![
            ("suggestion", s("hello")),
            ("title", s("World")),
            ("zenCommand", s("cmd-1")),
        ]
    );
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn unit_p2_array_pair_value_and_type() {
    // P2: [value, highlightType] — payload gets [0], highlightTypes gets [1].
    let info = [("query", a(vec![s("search term"), n(1.0)]))];
    let r = run(Some(&tokens1()), &info);
    assert_eq!(r.payload, vec![("query", s("search term"))]);
    assert_eq!(
        r.payload_highlights,
        vec![(
            "query",
            HighlightLeg::One(vec![Match {
                v: "search term".to_string(),
                t: "1".to_string(),
            }])
        )]
    );
}

#[test]
fn unit_p3_array_single_no_type() {
    // P3: [value] only — highlightType undefined (falsy) -> NOT stored.
    let info = [("keywords", a(vec![s("toggle")]))];
    let r = run(Some(&tokens1()), &info);
    assert_eq!(r.payload, vec![("keywords", s("toggle"))]);
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn edge_p4_empty_array_skipped() {
    // P4: [] — the `.length` guard skips the entry ENTIRELY (no payload key).
    let info = [("x", a(vec![]))];
    let r = run(Some(&[]), &info);
    assert!(r.payload.is_empty());
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn edge_p5_nullish_skipped_falsy_scalars_kept() {
    // P5: `!= undefined` skips null AND undefined (JS loose equality); the
    // falsy scalars (0/""/false) are KEPT (they != undefined).
    let info = [
        ("a", NULL),
        ("b", UNDEF),
        ("c", n(0.0)),
        ("d", s("")),
        ("e", b(false)),
        ("f", n(5.0)),
    ];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload,
        vec![("c", n(0.0)), ("d", s("")), ("e", b(false)), ("f", n(5.0)),]
    );
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn unit_p6_title_fallback_and_displayurl_leg() {
    // P6: no title + string url -> the fallback sets highlightTypes.title =
    // TYPED BEFORE the seam, then the seam fills title; the displayUrl leg
    // copies the MISSING highlightTypes.url (Undefined — the quirk).
    let info = [
        ("url", s("https://example.com/path")),
        ("suggestion", s("sugg")),
    ];
    let r = run(Some(&tokens1()), &info);
    assert_eq!(
        r.payload,
        vec![
            ("url", s("https://example.com/path")),
            ("suggestion", s("sugg")),
            (
                "title",
                PayloadValue::Str(Cow::Owned("example.com".to_string()))
            ),
            (
                "displayUrl",
                PayloadValue::Str(Cow::Owned("disp:https://example.com/path".to_string()))
            ),
        ]
    );
    assert_eq!(
        r.payload_highlights,
        vec![
            (
                "title",
                HighlightLeg::One(vec![Match {
                    v: "example.com".to_string(),
                    t: "1".to_string(),
                }])
            ),
            (
                "displayUrl",
                HighlightLeg::One(vec![Match {
                    v: "disp:https://example.com/path".to_string(),
                    t: "__undefined__".to_string(),
                }])
            ),
        ]
    );
}

#[test]
fn unit_p7_parse_failure_title_unset() {
    // P7: the seam fails (parse failure) — title stays UNSET but
    // highlightTypes.title was set BEFORE the try (the quirk); the token leg
    // reads payload.title = absent -> the `value || ""` empty-string leg.
    let info = [("url", s("not a url")), ("suggestion", s("s"))];
    let r = run(Some(&tokens1()), &info);
    assert_eq!(
        r.payload,
        vec![
            ("url", s("not a url")),
            ("suggestion", s("s")),
            (
                "displayUrl",
                PayloadValue::Str(Cow::Owned("disp:not a url".to_string()))
            ),
        ]
    );
    assert_eq!(
        r.payload_highlights,
        vec![
            (
                "title",
                HighlightLeg::One(vec![Match {
                    v: String::new(),
                    t: "1".to_string(),
                }])
            ),
            (
                "displayUrl",
                HighlightLeg::One(vec![Match {
                    v: "disp:not a url".to_string(),
                    t: "__undefined__".to_string(),
                }])
            ),
        ]
    );
}

#[test]
fn unit_p8_title_present_blocks_fallback() {
    // P8: truthy title -> no fallback; the displayUrl leg still runs; the
    // empty tokens slice is TRUTHY (the loop runs, the seam yields nothing).
    let info = [("title", s("T")), ("url", s("https://x.com"))];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload,
        vec![
            ("title", s("T")),
            ("url", s("https://x.com")),
            (
                "displayUrl",
                PayloadValue::Str(Cow::Owned("disp:https://x.com".to_string()))
            ),
        ]
    );
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn unit_p9_fallback_title_blocks_guard() {
    // P9: fallbackTitle truthy -> the `!payload.fallbackTitle` leg kills the
    // fallback; the displayUrl leg still runs.
    let info = [("fallbackTitle", s("F")), ("url", s("https://x.com"))];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload,
        vec![
            ("fallbackTitle", s("F")),
            ("url", s("https://x.com")),
            (
                "displayUrl",
                PayloadValue::Str(Cow::Owned("disp:https://x.com".to_string()))
            ),
        ]
    );
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn edge_p10_empty_title_triggers_fallback() {
    // P10: "" title is FALSY — the fallback fires and REPLACES in place
    // (the key keeps its FIRST position — the JS reassignment semantics).
    let info = [("title", s("")), ("url", s("https://x.com"))];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload,
        vec![
            ("title", PayloadValue::Str(Cow::Owned("x.com".to_string()))),
            ("url", s("https://x.com")),
            (
                "displayUrl",
                PayloadValue::Str(Cow::Owned("disp:https://x.com".to_string()))
            ),
        ]
    );
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn edge_p11_nonstring_url() {
    // P11: url = 42 — truthy but NOT a string: the title-fallback typeof leg
    // blocks the fallback; the displayUrl leg (truthiness only) RUNS with the
    // non-string value (the seam sees Num).
    let info = [("url", n(42.0))];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload,
        vec![
            ("url", n(42.0)),
            (
                "displayUrl",
                PayloadValue::Str(Cow::Owned("disp:nonstring".to_string()))
            ),
        ]
    );
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn unit_p12a_truncation_list() {
    // P12a: the fixed list [displayUrl, title, suggestion] truncates at 255
    // CHARS; "other" (not in the list) keeps 300.
    let long_a = "a".repeat(300);
    let long_b = "b".repeat(260);
    let long_c = "c".repeat(260);
    let long_d = "d".repeat(300);
    let info = [
        ("suggestion", s(&long_a)),
        ("title", s(&long_b)),
        ("displayUrl", s(&long_c)),
        ("other", s(&long_d)),
    ];
    let r = run(Some(&[]), &info);
    assert_eq!(get(&r.payload, "suggestion"), Some(&s(&"a".repeat(255))));
    assert_eq!(get(&r.payload, "title"), Some(&s(&"b".repeat(255))));
    assert_eq!(get(&r.payload, "displayUrl"), Some(&s(&"c".repeat(255))));
    assert_eq!(get(&r.payload, "other"), Some(&s(&long_d)));
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn unit_p12b_truncation_runs_after_legs() {
    // P12b: the legs (fallback + displayUrl) run BEFORE the truncation — the
    // seam-produced title "x.com" stays whole; the 300-char suggestion cuts.
    let long_a = "a".repeat(300);
    let info = [("suggestion", s(&long_a)), ("url", s("https://x.com"))];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload.iter().map(|(k, _)| *k).collect::<Vec<_>>(),
        vec!["suggestion", "url", "title", "displayUrl"]
    );
    assert_eq!(get(&r.payload, "suggestion"), Some(&s(&"a".repeat(255))));
    assert_eq!(get(&r.payload, "title"), Some(&s("x.com")));
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn edge_p13_tokens_none_skips() {
    // P13: tokens = None (the JS falsy) — the matching leg is SKIPPED
    // ENTIRELY (highlightTypes exist but produce nothing).
    let info = [("query", a(vec![s("term"), n(1.0)]))];
    let r = run(None, &info);
    assert_eq!(r.payload, vec![("query", s("term"))]);
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn unit_p14_array_value_mapped() {
    // P14: the payload value is an ARRAY — the ternary MAPS per subval
    // (the Mapped shape — one seam call per element).
    let info = [("q", a(vec![a(vec![s("a"), s("b")]), n(2.0)]))];
    let r = run(Some(&tokens1()), &info);
    assert_eq!(r.payload, vec![("q", a(vec![s("a"), s("b")]))]);
    assert_eq!(
        r.payload_highlights,
        vec![(
            "q",
            HighlightLeg::Mapped(vec![
                vec![Match {
                    v: "a".to_string(),
                    t: "2".to_string(),
                }],
                vec![Match {
                    v: "b".to_string(),
                    t: "2".to_string(),
                }],
            ])
        )]
    );
}

#[test]
fn edge_p14b_mapped_length_counts_subvals() {
    // P14b (QUIRK PIN): empty tokens — every seam call yields [] but the
    // Mapped array has one slot PER SUBVAL (2) — the `.length` check counts
    // the SLOTS, so the entry EXISTS with empty inner arrays.
    let info = [("q", a(vec![a(vec![s("a"), s("b")]), n(1.0)]))];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload_highlights,
        vec![("q", HighlightLeg::Mapped(vec![Vec::new(), Vec::new()]))]
    );
}

#[test]
fn unit_p15_insertion_order() {
    // P15: the payload AND the highlights keep the Object.entries INSERTION
    // order (z, a, m — m has no highlightType, so highlights are z, a).
    let info = [
        ("z", a(vec![s("1"), n(1.0)])),
        ("a", a(vec![s("2"), n(1.0)])),
        ("m", a(vec![s("3")])),
    ];
    let r = run(Some(&tokens1()), &info);
    assert_eq!(
        r.payload.iter().map(|(k, _)| *k).collect::<Vec<_>>(),
        vec!["z", "a", "m"]
    );
    assert_eq!(
        r.payload_highlights
            .iter()
            .map(|(k, _)| *k)
            .collect::<Vec<_>>(),
        vec!["z", "a"]
    );
}

#[test]
fn unit_p16_string_highlight_type() {
    // P16: the keywords split-leg — [word1, word2] makes word2 a STRING
    // highlightType (truthy) — the seam receives it VERBATIM.
    let info = [("keywords", a(vec![s("toggle"), s("compact")]))];
    let r = run(Some(&tokens1()), &info);
    assert_eq!(r.payload, vec![("keywords", s("toggle"))]);
    assert_eq!(
        r.payload_highlights,
        vec![(
            "keywords",
            HighlightLeg::One(vec![Match {
                v: "toggle".to_string(),
                t: "compact".to_string(),
            }])
        )]
    );
}

#[test]
fn unit_p17_bool_num_opaque_passthrough() {
    // P17: true / 5 / object — all != undefined -> assigned; no truncation
    // (not strings); no highlightTypes -> no matching.
    let info = [("zenAction", b(true)), ("count", n(5.0)), ("obj", OPAQUE)];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload,
        vec![("zenAction", b(true)), ("count", n(5.0)), ("obj", OPAQUE)]
    );
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn edge_p18_falsy_highlight_type_zero() {
    // P18: [value, 0] — the highlightType 0 is FALSY -> NOT stored.
    let info = [("q", a(vec![s("term"), n(0.0)]))];
    let r = run(Some(&tokens1()), &info);
    assert_eq!(r.payload, vec![("q", s("term"))]);
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn edge_p19_nested_array_title_truthy() {
    // P19: title = [ ["a"], 1 ] — payload.title is an ARRAY (truthy — the
    // empty-or-not array is truthy) -> no fallback; the token leg MAPS it.
    let info = [("title", a(vec![a(vec![s("a")]), n(1.0)]))];
    let r = run(Some(&tokens1()), &info);
    assert_eq!(r.payload, vec![("title", a(vec![s("a")]))]);
    assert_eq!(
        r.payload_highlights,
        vec![(
            "title",
            HighlightLeg::Mapped(vec![vec![Match {
                v: "a".to_string(),
                t: "1".to_string(),
            }]])
        )]
    );
}

#[test]
fn edge_p20_opaque_url_truthy() {
    // P20: url = object — truthy (objects ALWAYS are) -> the displayUrl leg
    // RUNS (the seam sees Opaque); the fallback typeof leg blocks.
    let info = [("url", OPAQUE)];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload,
        vec![
            ("url", OPAQUE),
            (
                "displayUrl",
                PayloadValue::Str(Cow::Owned("disp:nonstring".to_string()))
            ),
        ]
    );
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn edge_p21_zero_url_falsy() {
    // P21: url = 0 — FALSY -> NEITHER the fallback NOR the displayUrl leg
    // runs (both guards read the truthiness).
    let info = [("url", n(0.0))];
    let r = run(Some(&[]), &info);
    assert_eq!(r.payload, vec![("url", n(0.0))]);
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn edge_p22_false_title_triggers_fallback() {
    // P22: title = false — FALSY -> the fallback fires and REPLACES the Bool
    // with the seam string (in place — first position).
    let info = [("title", b(false)), ("url", s("https://x.com"))];
    let r = run(Some(&[]), &info);
    assert_eq!(
        r.payload,
        vec![
            ("title", PayloadValue::Str(Cow::Owned("x.com".to_string()))),
            ("url", s("https://x.com")),
            (
                "displayUrl",
                PayloadValue::Str(Cow::Owned("disp:https://x.com".to_string()))
            ),
        ]
    );
    assert!(r.payload_highlights.is_empty());
}

#[test]
fn unit_constants_engine_verbatim() {
    // Engine oracle VERBATIM: UrlbarShared.mjs:403 MAX_TEXT_LENGTH 255 and
    // :408 HIGHLIGHT.TYPED 1 (the PROVIDER_TYPE-style engine-oracle pattern).
    assert_eq!(MAX_TEXT_LENGTH, 255);
    assert_eq!(HIGHLIGHT_TYPED, 1);
}

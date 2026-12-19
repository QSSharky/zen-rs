// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::format_url;

// Attribution: clean-room port of the History section's private `formatUrl`
// — original `src/zen/library/sections/ZenLibraryHistorySection.mjs:637`.
// The unit strips an optional `http(s)://` scheme plus one optional `www.`
// prefix and exactly one trailing slash (two static regex patterns).

/// Independent reference model: scheme and trailing-slash stripping
/// implemented with plain slice operations — a distinct code path from
/// the unit's two static regex patterns.
fn reference_format_url(url: &str) -> String {
    let mut rest = url;
    let mut had_scheme = false;
    for scheme in ["https://", "http://"] {
        if let Some(without) = rest.strip_prefix(scheme) {
            rest = without;
            had_scheme = true;
            break;
        }
    }
    if had_scheme {
        if let Some(without_www) = rest.strip_prefix("www.") {
            rest = without_www;
        }
    }
    if let Some(without_slash) = rest.strip_suffix('/') {
        rest = without_slash;
    }
    rest.to_string()
}

/// Corpus whose expected outputs were cross-checked against node's
/// `String.prototype.replace` chain at design time (independent JS
/// evaluation of the original's two literal patterns).
fn corpus() -> Vec<&'static str> {
    vec![
        "",
        "/",
        "//",
        "https://",
        "http://",
        "https://www.",
        "http://www.",
        "https://www",
        "https://www.w.com",
        "https://x/",
        "https://x//",
        "https://x///",
        "https://x",
        "https://example.com/page",
        "http://www.example.com/a/b",
        "https://xn--b1a.example:8443/p",
        "https://x/p?q=1",
        "https:///x",
        "HTTPS://X",
        "Http://x",
        "ftp://x",
        "wss://x",
        "//x",
        "example.com",
        "www.example.com",
        "https://wwww.x",
        "https:/x",
        "https://я.нет/",
        "привет",
    ]
}

#[test]
fn unit_strips_scheme_and_optional_www() {
    assert_eq!(
        format_url("https://www.example.com/page"),
        "example.com/page"
    );
    assert_eq!(
        format_url("http://www.example.com/page"),
        "example.com/page"
    );
    assert_eq!(format_url("https://example.com/page"), "example.com/page");
    assert_eq!(format_url("http://example.com/page"), "example.com/page");
}

#[test]
fn unit_strips_exactly_one_trailing_slash() {
    // `/\/$/` strips exactly one trailing slash — not a run of them.
    assert_eq!(format_url("https://x"), "x");
    assert_eq!(format_url("https://x/"), "x");
    assert_eq!(format_url("https://x//"), "x/");
    assert_eq!(format_url("https://x///"), "x//");
}

#[test]
fn behavioral_equivalence_independent_reference_over_corpus() {
    for input in corpus() {
        assert_eq!(
            format_url(input),
            reference_format_url(input),
            "input {input:?}"
        );
    }
}

#[test]
fn edge_scheme_match_is_case_sensitive_and_bounded() {
    // No `i` flag in the original: uppercase schemes survive untouched;
    // non-http(s) schemes and malformed schemes are not matched at all.
    assert_eq!(format_url("HTTPS://X"), "HTTPS://X");
    assert_eq!(format_url("Http://x"), "Http://x");
    assert_eq!(format_url("ftp://x"), "ftp://x");
    assert_eq!(format_url("wss://x"), "wss://x");
    assert_eq!(format_url("https:/x"), "https:/x");
}

#[test]
fn edge_empty_and_scheme_only_inputs() {
    // Node-verified pins: the empty string and the scheme-only forms
    // collapse to the empty string; `www.` is stripped only after a
    // scheme and only with its dot.
    assert_eq!(format_url(""), "");
    assert_eq!(format_url("/"), "");
    assert_eq!(format_url("//"), "/");
    assert_eq!(format_url("https://"), "");
    assert_eq!(format_url("http://"), "");
    assert_eq!(format_url("https://www."), "");
    assert_eq!(format_url("https://www"), "www");
}

#[test]
fn edge_input_without_scheme_or_slash_passes_through() {
    // Unicode passes through byte-identically; no scheme, no trailing
    // slash — nothing to strip.
    assert_eq!(format_url("//x"), "//x");
    assert_eq!(format_url("example.com"), "example.com");
    assert_eq!(format_url("www.example.com"), "www.example.com");
    assert_eq!(format_url("привет"), "привет");
    assert_eq!(format_url("https://я.нет/"), "я.нет");
}

#[test]
fn security_deterministic_pure_and_panic_free() {
    // Pure function over its argument: deterministic, no state between
    // calls, and no panic path (both patterns are statically valid; the
    // adversarial input below exercises the engine — anchored patterns,
    // no backtracking blowup).
    for input in corpus() {
        assert_eq!(
            format_url(input),
            format_url(input),
            "determinism: {input:?}"
        );
    }
    let long = "https://".to_string() + &"/".repeat(1000);
    assert_eq!(format_url(&long), reference_format_url(&long));
    for _ in 0..3 {
        assert_eq!(format_url("https://x/"), "x");
    }
}

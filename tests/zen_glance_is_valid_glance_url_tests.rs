// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#isValidGlanceUrl(urlSpec)` —
// `src/zen/glance/ZenGlanceManager.mjs:1746` (Q1281 — size 7): the
// ||-chain over three startsWith legs with the VERBATIM scheme
// literals (leading-`#` convention dropped, B171). Citation:
// ZenGlanceManager.mjs:1746 — the queue row Q1281 (own line, exact,
// no range). Pins from probe b201_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::is_valid_glance_url;

/// The IN-TEST reference — an independent ||-chain model.
fn ref_valid(url_spec: &str) -> bool {
    // JS: urlSpec.startsWith("http") || urlSpec.startsWith("https") ||
    //     urlSpec.startsWith("file")
    url_spec.starts_with("http") || url_spec.starts_with("https") || url_spec.starts_with("file")
}

#[test]
fn unit_http_scheme_valid() {
    // P5: an http URL is valid.
    assert!(is_valid_glance_url("http://example.com"));
}

#[test]
fn unit_https_scheme_valid() {
    // P5: an https URL is valid (also matched by the http prefix —
    // the redundancy is faithful, see unit_http_prefixes_https).
    assert!(is_valid_glance_url("https://example.com"));
}

#[test]
fn unit_file_scheme_valid() {
    // P5: a file URL is valid.
    assert!(is_valid_glance_url("file:///tmp/x"));
}

#[test]
fn unit_other_scheme_invalid() {
    // P5: ftp/data/javascript/etc. — none of the three literals
    // matches → false.
    for url in [
        "ftp://x",
        "data:text/html",
        "javascript:void(0)",
        "ws://x",
        "about:blank",
    ] {
        assert!(!is_valid_glance_url(url), "url={url}");
    }
}

#[test]
fn unit_empty_and_partial_invalid() {
    // P5: the empty string and a bare non-matching prefix → false.
    assert!(!is_valid_glance_url(""));
    assert!(!is_valid_glance_url("xyz"));
    // startsWith is a PREFIX check — "httpfoo" starts with "http":
    assert!(is_valid_glance_url("httpfoo"));
}

#[test]
fn unit_http_prefixes_https_redundancy() {
    // P5 witness: "https://x".startsWith("http") is TRUE — the
    // first leg already covers https (the second leg is redundant
    // but faithful to the original ordering).
    assert!("https://x".starts_with("http"));
    assert!(is_valid_glance_url("https://x"));
}

#[test]
fn unit_security_long_unicode_no_panic() {
    // Security pin: long/unicode strings never panic (startsWith is
    // a plain prefix check).
    let long = format!("http{}", "x".repeat(10000));
    assert!(is_valid_glance_url(&long));
    assert!(!is_valid_glance_url(&"тест".repeat(1000)));
    assert!(is_valid_glance_url("file"));
}

#[test]
fn family_pair_pure_string_predicate_shape() {
    // Family pin: the pure string-predicate family — the port
    // carries NO seams (unlike the glance FFI ports); the literals
    // live IN the port (witnessed by the prefix redundancy holding).
    assert!(is_valid_glance_url("http"));
    assert!(is_valid_glance_url("https"));
    assert!(is_valid_glance_url("file"));
    // the redundancy: http alone matches an https URL:
    assert!(is_valid_glance_url("https://only-http-leg-would-match"));
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every URL shape matches the independent
    // reference — stable answers, no drift.
    let shapes = [
        "http://a",
        "https://a",
        "file://a",
        "ftp://a",
        "",
        "HTTP://a", // case-sensitive — uppercase does NOT match
        "httpx",
        "xhttp",
    ];
    for i in 0..1000 {
        let url = shapes[i % shapes.len()];
        assert_eq!(
            is_valid_glance_url(url),
            ref_valid(url),
            "case {i} url={url}"
        );
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B367 (2026-12-20): backs queue Q3064 canCopyUrl — original
// ZenSiteDataPanel.sys.mjs:430. Ground truth: probe b367_probe.js
// 17/17 (pins N1-N9). The updateCopyUrlButton sibling (Q3051) is
// name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::urlbar::can_copy_url;

#[test]
fn behavioral_http_scheme() {
    // N1 — the http scheme: true.
    assert!(can_copy_url(true, "http://example.com"));
}

#[test]
fn behavioral_https_scheme() {
    // N2 — the https scheme: true (the "http" prefix matches).
    assert!(can_copy_url(true, "https://example.com"));
}

#[test]
fn behavioral_ftp_scheme() {
    // N3 — the ftp scheme: false.
    assert!(!can_copy_url(true, "ftp://example.com"));
}

#[test]
fn edge_guard_no_scheme_read() {
    // N4 — the missing uri: false — the guard NEVER reads the
    // scheme (a dummy scheme would still answer false — :431-433).
    assert!(!can_copy_url(false, "http://example.com"));
}

#[test]
fn behavioral_exact_http() {
    // N5 — the exact "http" scheme: true (prefix of itself).
    assert!(can_copy_url(true, "http"));
}

#[test]
fn edge_empty_scheme() {
    // N6 — the empty scheme: false.
    assert!(!can_copy_url(true, ""));
}

#[test]
fn purity_deterministic() {
    // N7 — purity: identical inputs, identical answers (x2).
    assert_eq!(
        can_copy_url(true, "https://x"),
        can_copy_url(true, "https://x")
    );
}

#[test]
fn behavioral_prefix_not_word() {
    // N8 — QUIRK prefix-not-word: "httpsfoo" STARTS WITH "http"
    // -> true (startsWith is prefix semantics, not a word
    // boundary — :435).
    assert!(can_copy_url(true, "httpsfoo"));
}

#[test]
fn behavioral_case_sensitive() {
    // N9 — QUIRK case-sensitive: "HTTP://x" does NOT start with
    // the lowercase "http" -> false (:435).
    assert!(!can_copy_url(true, "HTTP://x"));
}

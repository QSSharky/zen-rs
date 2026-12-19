// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `normalize_url` —
// `src/zen/migration/ZenMigrationUtils.sys.mjs:89` (Q1959 —
// size 14): the migration URL normalizer (the parse seam double +
// the VERBATIM scheme set). Citation: ZenMigrationUtils.sys.mjs:89
// — the queue row Q1959 (own line, exact, no range). Pins from
// probe b395_probe.js P1-P13 (Node host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::migration::utils::normalize_url;
use std::cell::{Cell, RefCell};

// The probe parse double (the REAL seam is host-side FFI — the
// WHATWG parser): "scheme://rest" form -> synthetic href
// (PARSED(...) — DISTINCT from the input); otherwise None (the
// throw leg). Mirrors the probe's regex double.
fn fake_parse(s: &str) -> Option<(String, String)> {
    let scheme_end = s.find("://")?;
    let scheme = &s[..scheme_end];
    let mut chars = scheme.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.') {
        return None;
    }
    Some((format!("{scheme}:"), format!("PARSED({s})")))
}

// P1-P4 — the four importable schemes (the VERBATIM set http:/
// https:/file:/ftp:): each -> Some(parsed href).
#[test]
fn unit_importable_schemes() {
    assert_eq!(
        normalize_url(Some("http://example.org/p"), fake_parse),
        Some("PARSED(http://example.org/p)".to_string())
    );
    assert_eq!(
        normalize_url(Some("https://example.org/p"), fake_parse),
        Some("PARSED(https://example.org/p)".to_string())
    );
    assert_eq!(
        normalize_url(Some("file:///home/u/x"), fake_parse),
        Some("PARSED(file:///home/u/x)".to_string())
    );
    assert_eq!(
        normalize_url(Some("ftp://files.org/x"), fake_parse),
        Some("PARSED(ftp://files.org/x)".to_string())
    );
}

// P5 — the scheme leg: a NON-importable protocol (chrome:) -> None.
#[test]
fn edge_non_importable_scheme() {
    assert_eq!(normalize_url(Some("chrome://settings"), fake_parse), None);
}

// P6 — the throw fold: the seam None (the JS new URL throw ->
// catch -> null) -> None.
#[test]
fn edge_throw_fold() {
    assert_eq!(normalize_url(Some("not a url"), fake_parse), None);
}

// P7/P7b — the None input leg: null -> None AND the seam is NEVER
// called (the count witness).
#[test]
fn unit_none_input_seam_uncalled() {
    let calls = Cell::new(0);
    let result = normalize_url(None, |s: &str| {
        calls.set(calls.get() + 1);
        fake_parse(s)
    });
    assert_eq!(result, None);
    assert_eq!(calls.get(), 0);
}

// P8 — the TRIM leg: the seam receives the TRIMMED string (the
// recorded argument witness).
#[test]
fn unit_trim_leg() {
    let seen = RefCell::new(String::new());
    let result = normalize_url(Some("  https://example.org/p  "), |s: &str| {
        *seen.borrow_mut() = s.to_string();
        fake_parse(s)
    });
    assert_eq!(result, Some("PARSED(https://example.org/p)".to_string()));
    assert_eq!(*seen.borrow(), "https://example.org/p");
}

// P9/P10 — the empty + whitespace-only inputs: trim -> "" -> the
// seam None -> None (the throw fold via the empty parse).
#[test]
fn edge_empty_and_whitespace() {
    assert_eq!(normalize_url(Some(""), fake_parse), None);
    assert_eq!(normalize_url(Some(" \t "), fake_parse), None);
}

// P11 — the href PASSTHROUGH: the port returns the PARSED href
// (the synthetic PARSED(...) double — DISTINCT from the input).
#[test]
fn behavioral_href_passthrough() {
    let result = normalize_url(Some("http://a"), fake_parse);
    assert_eq!(result, Some("PARSED(http://a)".to_string()));
    assert_ne!(result.unwrap_or_default(), "http://a".to_string());
}

// P12 — the seam is called EXACTLY ONCE (the 0-or-1 house rule
// witness — the FnOnce domain).
#[test]
fn unit_seam_once() {
    let calls = Cell::new(0);
    let _ = normalize_url(Some("http://x"), |s: &str| {
        calls.set(calls.get() + 1);
        fake_parse(s)
    });
    assert_eq!(calls.get(), 1);
}

// Purity: no hidden state and no mutation — repeated calls on the
// same input agree.
#[test]
fn purity_repeated_calls_stable() {
    let first = normalize_url(Some("https://a/b"), fake_parse);
    for _ in 0..1000 {
        assert_eq!(normalize_url(Some("https://a/b"), fake_parse), first);
    }
}

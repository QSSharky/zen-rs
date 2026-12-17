// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#flushStyle()` — the leading-`#`
// private convention DROPPED (B171) —
// `src/zen/split-view/ZenViewSplitter.mjs:2583` (Q2889 — size 3):
// `return window.getComputedStyle(this.tabBrowserPanel).
// transitionProperty;` — the getComputedStyle resolution is
// host-side; the port is the documented forwarding (the B201
// check_permit_unload shape, String domain). Citation:
// ZenViewSplitter.mjs:2583 — the queue row Q2889 (own line, exact,
// no range). Pins from probe b203_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::split_view::flush_style;
use std::cell::Cell;

/// The IN-TEST reference — an independent forwarding model.
fn ref_flush_style(computed_transition: String) -> String {
    // JS: window.getComputedStyle(this.tabBrowserPanel).transitionProperty
    // — the host resolves the panel + the computed style.
    computed_transition
}

#[test]
fn unit_forwards_value() {
    // P5: the seam's transitionProperty string returns unchanged.
    assert_eq!(flush_style(|| "opacity 0.2s".to_string()), "opacity 0.2s");
}

#[test]
fn unit_empty_string_forwards() {
    // P5: the empty string (no transition set) round-trips (the
    // port performs no validation).
    assert_eq!(flush_style(String::new), "");
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one computed-style read out (no caching).
    let calls = Cell::new(0);
    flush_style(|| {
        calls.set(calls.get() + 1);
        "all 0s ease".to_string()
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_seam_side_effect_runs_before_return() {
    // The witness: the seam (the host-side getComputedStyle read)
    // RUNS (the counter moved) before the value returns.
    let ran = Cell::new(false);
    let out = flush_style(|| {
        ran.set(true);
        "transform 0.3s".to_string()
    });
    assert!(ran.get());
    assert_eq!(out, "transform 0.3s");
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — repeated calls forward the seam's
    // current answer each time.
    let mut seq = vec!["a 1s", "b 2s", "c 3s"];
    for expected in seq.drain(..) {
        let out = flush_style(move || expected.to_string());
        assert_eq!(out, expected);
    }
}

#[test]
fn unit_security_long_unicode_no_panic() {
    // Security pin: long/unicode strings never panic (the port
    // forwards verbatim).
    let long = "t".repeat(10000);
    assert_eq!(flush_style(|| long.clone()), long);
    let unicode = "тест".repeat(1000);
    assert_eq!(flush_style(|| unicode.clone()), unicode);
}

#[test]
fn family_pair_string_forwarding_shape() {
    // Family pin: the FFI-forwarding family — the B201
    // check_permit_unload port forwards a BOOL domain; this port
    // forwards the STRING domain (witness: both return the seam's
    // value unchanged, distinct domains).
    let bool_port = rewritten_rust::zen::glance::check_permit_unload(|| true);
    assert!(bool_port);
    let string_port = flush_style(|| "x".to_string());
    assert_eq!(string_port, "x");
    assert_ne!(string_port, bool_port.to_string());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every seam value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let value = format!("prop-{}s", i % 100);
        let expect = ref_flush_style(value.clone());
        assert_eq!(flush_style(move || value.clone()), expect, "case {i}");
    }
}

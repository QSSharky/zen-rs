// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #isPrivate()` — the leading-`#`
// private convention DROPPED (B171) —
// `src/zen/library/ZenLibraryWidget.sys.mjs:99` (Q1461 — size 3):
// `return lazy.PrivateBrowsingUtils.isWindowPrivate(this.#window);`
// — pure bool forwarder. Citation: ZenLibraryWidget.sys.mjs:99 — the
// queue row Q1461 (own line, exact, no range). Pins from probe
// b206_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs). NOTE: Q1488/Q1493/Q1494 deferred (canons
// occupied — QUESTIONS.md #4).
use rewritten_rust::zen::library::is_private;
use std::cell::Cell;

/// The IN-TEST reference — an independent forwarding model.
fn ref_is_private(value: bool) -> bool {
    // JS: return lazy.PrivateBrowsingUtils.isWindowPrivate(window);
    value
}

#[test]
fn unit_true_forwards() {
    // P1: the seam yields true — the port returns true.
    assert!(is_private(|| true));
}

#[test]
fn unit_false_forwards() {
    // P1: the seam yields false — the port returns false.
    assert!(!is_private(|| false));
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one lazy FFI read out (no caching).
    let calls = Cell::new(0);
    is_private(|| {
        calls.set(calls.get() + 1);
        true
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_seam_side_effect_runs_before_return() {
    // The witness: the FFI leg RUNS (the counter moved) before the
    // value returns.
    let ran = Cell::new(false);
    let out = is_private(|| {
        ran.set(true);
        false
    });
    assert!(ran.get());
    assert!(!out);
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — repeated calls forward the seam's
    // current answer each time.
    let mut seq = vec![true, false, true];
    for expected in seq.drain(..) {
        let out = is_private(move || expected);
        assert_eq!(out, expected);
    }
}

#[test]
fn unit_security_seam_bool_domain() {
    // Security pin: the bool domain has exactly two values — both
    // forward cleanly (no third state to mishandle).
    assert_eq!(is_private(|| true), true);
    assert_eq!(is_private(|| false), false);
}

#[test]
fn family_pair_distinct_canon_from_space_manager() {
    // Family pin: the private-window reader family — the space
    // manager's `is_private_window` (Q2674) reads the SAME ambient
    // FFI but carries the DISTINCT canonical name (the JS name here
    // is `#isPrivate`, there `#isPrivateWindow`) — both ports coexist
    // (witness: the two functions answer independently).
    let widget = is_private(|| true);
    let space = rewritten_rust::zen::spaces::is_private_window(|| false);
    assert!(widget);
    assert!(!space);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every seam value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let value = i % 2 == 0;
        assert_eq!(is_private(|| value), ref_is_private(value), "case {i}");
    }
}

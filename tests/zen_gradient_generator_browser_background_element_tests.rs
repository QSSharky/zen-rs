// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get browserBackgroundElement()` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1990` (Q2490 — size 3):
// `return lazy.browserBackgroundElement;` — the lazy resolution is
// host-side; the port forwards. Citation: ZenGradientGenerator.mjs:1990
// — the queue row Q2490 (own line, exact, no range). Pins from probe
// b204_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs). NOTE: the isPrivateWindow sibling (Q2401) is
// DEFERRED — canonical name occupied by Q2674 (B198 precedent).
use rewritten_rust::zen::spaces::browser_background_element;
use std::cell::Cell;

/// The IN-TEST reference — an independent forwarding model.
fn ref_forward(element_handle: u64) -> u64 {
    // JS: return lazy.browserBackgroundElement; — the host resolves.
    element_handle
}

#[test]
fn unit_forwards_handle() {
    // P1: the seam's element handle returns unchanged.
    assert_eq!(browser_background_element(|| 42), 42);
}

#[test]
fn unit_zero_handle_forwards() {
    // The handle 0 (edge) passes as-is — no falsy quirk (the port
    // performs no validation).
    assert_eq!(browser_background_element(|| 0), 0);
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one lazy read out (no caching, no duplication).
    let calls = Cell::new(0);
    browser_background_element(|| {
        calls.set(calls.get() + 1);
        7
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_seam_side_effect_runs_before_return() {
    // The witness: the lazy read RUNS (the counter moved) before the
    // handle returns.
    let ran = Cell::new(false);
    let out = browser_background_element(|| {
        ran.set(true);
        9
    });
    assert!(ran.get());
    assert_eq!(out, 9);
}

#[test]
fn unit_max_handle_no_panic() {
    // Security pin: the extreme handle (u64::MAX) passes cleanly.
    assert_eq!(browser_background_element(|| u64::MAX), u64::MAX);
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — repeated calls forward the seam's
    // current answer each time.
    let mut seq = vec![1u64, 2, u64::MAX, 0];
    for expected in seq.drain(..) {
        let out = browser_background_element(move || expected);
        assert_eq!(out, expected);
    }
}

#[test]
fn family_pair_mirror_toolbar_shape() {
    // Family pin (Q2491 — toolbar_background_element): the MIRROR —
    // identical forwarding shape, DISTINCT lazy source (witness: the
    // two ports coexist and forward independently).
    assert_eq!(browser_background_element(|| 11), 11);
    let toolbar = rewritten_rust::zen::spaces::toolbar_background_element(|| 22);
    assert_eq!(toolbar, 22);
    assert_ne!(11, toolbar);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every seam value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let handle = i as u64 % 97;
        assert_eq!(
            browser_background_element(move || handle),
            ref_forward(handle),
            "case {i}"
        );
    }
}

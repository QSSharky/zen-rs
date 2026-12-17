// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get toolbarBackgroundElement()` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1994` (Q2491 — size 3):
// `return lazy.toolbarBackgroundElement;` — the EXACT MIRROR of
// browser_background_element. Citation: ZenGradientGenerator.mjs:1994
// — the queue row Q2491 (own line, exact, no range). Pins from probe
// b204_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::toolbar_background_element;
use std::cell::Cell;

/// The IN-TEST reference — an independent forwarding model.
fn ref_forward(element_handle: u64) -> u64 {
    // JS: return lazy.toolbarBackgroundElement; — the host resolves.
    element_handle
}

#[test]
fn unit_forwards_handle() {
    // P2: the seam's element handle returns unchanged.
    assert_eq!(toolbar_background_element(|| 42), 42);
}

#[test]
fn unit_zero_handle_forwards() {
    // The handle 0 (edge) passes as-is — no falsy quirk.
    assert_eq!(toolbar_background_element(|| 0), 0);
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one lazy read out (no caching).
    let calls = Cell::new(0);
    toolbar_background_element(|| {
        calls.set(calls.get() + 1);
        7
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_seam_side_effect_runs_before_return() {
    // The witness: the lazy read RUNS before the handle returns.
    let ran = Cell::new(false);
    let out = toolbar_background_element(|| {
        ran.set(true);
        9
    });
    assert!(ran.get());
    assert_eq!(out, 9);
}

#[test]
fn unit_max_handle_no_panic() {
    // Security pin: the extreme handle (u64::MAX) passes cleanly.
    assert_eq!(toolbar_background_element(|| u64::MAX), u64::MAX);
}

#[test]
fn unit_mirror_distinct_from_browser() {
    // P2 witness: the MIRROR shares the shape with
    // browser_background_element but forwards its OWN lazy source
    // (witness: two independent seams, two answers).
    let browser = rewritten_rust::zen::spaces::browser_background_element(|| 100);
    let toolbar = toolbar_background_element(|| 200);
    assert_eq!(browser, 100);
    assert_eq!(toolbar, 200);
    assert_ne!(browser, toolbar);
}

#[test]
fn family_pair_forwarding_shape() {
    // Family pin: the lazy-forwarding family — the B203 flush_style
    // port forwards a STRING domain; this port forwards the u64
    // handle domain (witness: both return the seam's value unchanged
    // in their respective domains).
    let handle = toolbar_background_element(|| 5);
    assert_eq!(handle, 5);
    let stringy = rewritten_rust::zen::split_view::flush_style(|| "x".to_string());
    assert_eq!(stringy, "x");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every seam value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let handle = i as u64 % 97;
        assert_eq!(
            toolbar_background_element(move || handle),
            ref_forward(handle),
            "case {i}"
        );
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #tabsOnRight()` —
// `src/zen/spaces/ZenSpaceAddSwipe.mjs:76-78`
// (Q2567): the vertical-tabs side getter (the swipe-add family).
// Pins from probe b322_probe.js (57/57 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::tabs_on_right;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_true_passes_through() {
    // TB1a: the field value true rides through.
    assert!(tabs_on_right(true));
}

#[test]
fn unit_false_passes_through() {
    // TB1b: the field value false rides through.
    assert!(!tabs_on_right(false));
}

#[test]
fn unit_purity_true_x1000() {
    // GE1 chain: 1000 identical true runs.
    for _ in 0..1000 {
        assert!(tabs_on_right(true));
    }
}

#[test]
fn unit_purity_false_x1000() {
    // GE1 chain: 1000 identical false runs.
    for _ in 0..1000 {
        assert!(!tabs_on_right(false));
    }
}

#[test]
fn unit_alternating_x1000() {
    // GE1 chain: the alternating sequence stays stable.
    for i in 0..1000 {
        assert_eq!(tabs_on_right(i % 2 == 0), i % 2 == 0);
    }
}

#[test]
fn unit_identity_both_values() {
    // The getter is the EXACT identity (no inversion, no coercion).
    assert_eq!(tabs_on_right(true), true);
    assert_eq!(tabs_on_right(false), false);
}

#[test]
fn unit_repeated_calls_stable() {
    // Two consecutive calls with the same input — same answer.
    assert_eq!(tabs_on_right(true), tabs_on_right(true));
    assert_eq!(tabs_on_right(false), tabs_on_right(false));
}

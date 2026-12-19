// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B361 (2026-12-19): backs queue Q2794 applySwipeThreshold —
// original src/zen/spaces/ZenSpacesSwipe.mjs:62. Ground truth:
// probe b361_probe.js 21/21 (pins S1-S8). The commit sibling
// (Q2175) is name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::spaces_swipe::{apply_swipe_threshold, SwipeThresholds};

#[test]
fn unit_add_leg() {
    // S1 — the add-space leg: 0.8 / 0 (the ZenSpaceAddSwipe
    // statics — VERBATIM literals).
    assert_eq!(
        apply_swipe_threshold(true),
        SwipeThresholds {
            threshold: 0.8,
            velocity_contribution: 0.0,
        }
    );
}

#[test]
fn unit_base_leg() {
    // S2 — the base leg: 0.25 / 0.5 (the ZenSpacesSwipe
    // statics — VERBATIM literals).
    assert_eq!(
        apply_swipe_threshold(false),
        SwipeThresholds {
            threshold: 0.25,
            velocity_contribution: 0.5,
        }
    );
}

#[test]
fn purity_deterministic() {
    // S3 — purity: identical inputs, identical outputs (x2 on
    // BOTH legs).
    let run = || [apply_swipe_threshold(true), apply_swipe_threshold(false)];
    let first = run();
    assert_eq!(first, run());
    assert_eq!(first[0], apply_swipe_threshold(true));
}

#[test]
fn unit_carrier_shape() {
    // S4 — carrier shape: both fields ride on both legs.
    let add = apply_swipe_threshold(true);
    let base = apply_swipe_threshold(false);
    assert_eq!(add.threshold, 0.8);
    assert_eq!(add.velocity_contribution, 0.0);
    assert_eq!(base.threshold, 0.25);
    assert_eq!(base.velocity_contribution, 0.5);
}

#[test]
fn behavioral_zero_velocity_explicit() {
    // S5 — the add-leg velocity 0 is EXPLICIT: the number
    // zero rides (not absence — the carrier field is always
    // present; the JSON probe pins the same).
    let add = apply_swipe_threshold(true);
    assert_eq!(add.velocity_contribution, 0.0);
    assert!(add.velocity_contribution == 0.0);
}

#[test]
fn behavioral_sequence_stability() {
    // S6 — sequence stability: add -> base -> add (the legs
    // never interfere; the add leg answers identically).
    let a = apply_swipe_threshold(true);
    let _base = apply_swipe_threshold(false);
    let c = apply_swipe_threshold(true);
    assert_eq!(a, c);
    assert_eq!(a.threshold, 0.8);
}

#[test]
fn behavioral_literal_exactness() {
    // S7 — f64 exactness: the port-side literals are EXACTLY
    // the original statics (0.25/0.5/0.8/0 — exact binary
    // fractions; the == comparison is lossless by
    // construction, the VERBATIM discipline pinned).
    let base = apply_swipe_threshold(false);
    let add = apply_swipe_threshold(true);
    assert_eq!(base.threshold, 0.25_f64);
    assert_eq!(base.velocity_contribution, 0.5_f64);
    assert_eq!(add.threshold, 0.8_f64);
    assert_eq!(add.velocity_contribution, 0.0_f64);
}

#[test]
fn behavioral_else_leg_generic() {
    // S8 — the else leg covers EVERY non-add action: the seam
    // is the bool, so false = library today, any future action
    // rides the base pair (the original ACTIONS table has
    // exactly two entries).
    assert_eq!(
        apply_swipe_threshold(false),
        SwipeThresholds {
            threshold: 0.25,
            velocity_contribution: 0.5,
        }
    );
}

#[test]
fn behavioral_zero_is_positive() {
    // S9 (contract-derived, stricter than the probe) — the
    // add-leg velocity zero is POSITIVE +0.0 (the original
    // literal `0` at ZenSpaceAddSwipe :25 — no signed-zero
    // leg exists in this domain; the port constant is the
    // +0.0 literal).
    let add = apply_swipe_threshold(true);
    assert!(add.velocity_contribution.is_sign_positive());
}

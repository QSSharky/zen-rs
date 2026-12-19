// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B369 (2026-12-20): backs queue Q0790 map — original
// ZenUIManager.mjs:213 (the nested lerp callback inside
// animateSpring). Ground truth: probe b369_probe.js 17/17
// (pins M1-M7). The animateSpring sibling (Q0789) is name-only
// (the B348 self-citation discipline). The import is the
// MODULE PATH — map is NOT common-level re-exported (the B161
// collision precedent; a `map` is already re-exported from
// folders).
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::spring_ops::map;

#[test]
fn behavioral_zero_p() {
    // M1 — p=0: the value IS the from endpoint (:214 — the lerp
    // at the zero progress sample).
    assert_eq!(map(0.0, 10.0, 20.0, false), 10.0);
}

#[test]
fn behavioral_unit_p() {
    // M2 — p=1: the value IS the to endpoint.
    assert_eq!(map(1.0, 10.0, 20.0, false), 20.0);
}

#[test]
fn behavioral_midpoint() {
    // M3 — the midpoint: from + (to - from) * 0.5 = 15 (:214
    // VERBATIM).
    assert_eq!(map(0.5, 10.0, 20.0, false), 15.0);
}

#[test]
fn behavioral_overshoot_passes() {
    // M4 — clamp=false: the overshoot PASSES THROUGH (1.5 > 1 —
    // the clamp branch is skipped entirely — :215).
    assert_eq!(map(0.75, 0.0, 2.0, false), 1.5);
}

#[test]
fn behavioral_clamp_ceiling() {
    // M5 — clamp=true ceiling: 1.5 -> 1 (the OUTER min — :215
    // Math.min(1, ...)).
    assert_eq!(map(0.75, 0.0, 2.0, true), 1.0);
}

#[test]
fn edge_clamp_floor() {
    // M6 — clamp=true floor: -1 -> 0 (the INNER max — :215
    // Math.max(0, ...) first).
    assert_eq!(map(0.5, -2.0, 0.0, true), 0.0);
}

#[test]
fn purity_deterministic() {
    // M7 — purity: identical inputs, identical answers (x2).
    assert_eq!(map(0.75, 0.0, 2.0, true), map(0.75, 0.0, 2.0, true));
}

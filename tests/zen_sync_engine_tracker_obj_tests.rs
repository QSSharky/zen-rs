// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get _trackerObj()` —
// `src/zen/sync/ZenSpacesSync.sys.mjs:132` (Q2907 — size 3): the
// class-reference getter — the host-conducted opaque u64 handle rides
// back VERBATIM (the package decision 4, 2026-12-18). Citation:
// ZenSpacesSync.sys.mjs:132 — the queue row Q2907 (own line, exact,
// no range). Pins from probe b341_probe.js SO1/SO2/SO4 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sync::engine_ops::tracker_obj;

/// The IN-TEST reference — the identity model (the getter returns the
/// injected handle unchanged).
fn ref_tracker_obj(tracker_handle: u64) -> u64 {
    tracker_handle
}

#[test]
fn unit_main_behavior() {
    // SO1b: the handle rides back unchanged.
    assert_eq!(tracker_obj(7), 7);
}

#[test]
fn unit_distinct_handles() {
    // SO2: distinct handles stay distinct — the port transforms nothing.
    assert_eq!(tracker_obj(10), 10);
    assert_eq!(tracker_obj(20), 20);
}

#[test]
fn edge_zero_handle() {
    // SO3a: 0 rides back verbatim — the port performs NO guard.
    assert_eq!(tracker_obj(0), 0);
}

#[test]
fn edge_max_handle() {
    // SO3b: the u64 max rides back verbatim — no transform, no clamp.
    assert_eq!(tracker_obj(u64::MAX), u64::MAX);
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the witness domain.
    let cases = [0u64, 1, 7, 42, 999, u64::MAX - 1, u64::MAX];
    for case in cases {
        assert_eq!(tracker_obj(case), ref_tracker_obj(case), "case {}", case);
    }
}

#[test]
fn family_contrast_with_trio() {
    // The family contrast: the three class-reference getters
    // (Q2906/Q2907/Q2908) are INDEPENDENT identities — the host
    // conducts three distinct class references through the same
    // identity contract.
    use rewritten_rust::zen::sync::engine_ops::{record_obj, store_obj};
    assert_eq!(store_obj(5), 5);
    assert_eq!(tracker_obj(5), 5);
    assert_eq!(record_obj(5), 5);
    assert_ne!(store_obj(1), tracker_obj(2));
}

#[test]
fn purity_1000_calls() {
    // SO4: x1000 — the identical answer every call (pure identity).
    for _ in 0..1000 {
        assert_eq!(tracker_obj(12345), 12345);
    }
}

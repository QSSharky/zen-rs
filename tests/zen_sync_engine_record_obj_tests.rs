// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get _recordObj()` —
// `src/zen/sync/ZenSpacesSync.sys.mjs:136` (Q2908 — size 3): the
// class-reference getter — the host-conducted opaque u64 handle rides
// back VERBATIM (the package decision 4, 2026-12-18). Citation:
// ZenSpacesSync.sys.mjs:136 — the queue row Q2908 (own line, exact,
// no range). Pins from probe b341_probe.js SO1/SO2/SO3 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sync::engine_ops::record_obj;

/// The IN-TEST reference — the identity model (the getter returns the
/// injected handle unchanged).
fn ref_record_obj(record_handle: u64) -> u64 {
    record_handle
}

#[test]
fn unit_main_behavior() {
    // SO1c: the handle rides back unchanged.
    assert_eq!(record_obj(99), 99);
}

#[test]
fn unit_distinct_handles() {
    // SO2: distinct handles stay distinct — the port transforms nothing.
    assert_eq!(record_obj(100), 100);
    assert_eq!(record_obj(200), 200);
}

#[test]
fn edge_zero_handle() {
    // SO3a: 0 rides back verbatim — the port performs NO guard.
    assert_eq!(record_obj(0), 0);
}

#[test]
fn edge_max_handle() {
    // SO3b: the u64 max rides back verbatim — no transform, no clamp.
    assert_eq!(record_obj(u64::MAX), u64::MAX);
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the witness domain.
    let cases = [0u64, 2, 99, 65535, u64::MAX / 3, u64::MAX];
    for case in cases {
        assert_eq!(record_obj(case), ref_record_obj(case), "case {}", case);
    }
}

#[test]
fn family_contrast_with_trio() {
    // The family contrast: the three class-reference getters
    // (Q2906/Q2907/Q2908) are INDEPENDENT identities — the record
    // getter answers its own host-conducted handle.
    use rewritten_rust::zen::sync::engine_ops::{store_obj, tracker_obj};
    assert_eq!(record_obj(5), 5);
    assert_eq!(store_obj(5), 5);
    assert_eq!(tracker_obj(5), 5);
    // The record handle is the host's to conduct — the port never
    // conflates the three class identities.
    assert_eq!(record_obj(3), 3);
    assert_ne!(record_obj(1), record_obj(2));
}

#[test]
fn purity_1000_calls() {
    // SO4: x1000 — the identical answer every call (pure identity).
    for _ in 0..1000 {
        assert_eq!(record_obj(54321), 54321);
    }
}

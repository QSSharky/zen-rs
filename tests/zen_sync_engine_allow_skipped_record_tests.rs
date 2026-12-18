// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get allowSkippedRecord()` —
// `src/zen/sync/ZenSpacesSync.sys.mjs:148` (Q2911 — size 5): the
// skipped-record flag getter — the VERBATIM constant true (design
// rationale: a persistently-failing record is skipped; the
// snapshot diff retries it on every following sync anyway).
// Citation: ZenSpacesSync.sys.mjs:148 — the queue row Q2911 (own
// line, exact, no range). Pins from probe b231_probe.js P1 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sync::{allow_skipped_record, sync_priority, version};

fn reference_allow_skipped_record() -> bool {
    // Independent test reference for the original getter
    // `get allowSkippedRecord() { return true; }`
    // (ZenSpacesSync.sys.mjs:148): the flag literal — true.
    true
}

#[test]
fn unit_reference_flag() {
    // The port answer equals the independent reference (true).
    assert_eq!(allow_skipped_record(), reference_allow_skipped_record());
}

#[test]
fn strict_type_bool() {
    // Strict type pin: the getter yields a BOOLEAN (no numeric
    // coercion — 1 ≠ true in Rust).
    let f: bool = allow_skipped_record();
    assert!(f);
}

#[test]
fn verbatim_literal_pin() {
    // The EXACT literal: true (the probe P1 exact-flag witness).
    assert_eq!(allow_skipped_record(), true);
    // NOT false.
    assert_ne!(allow_skipped_record(), false);
}

#[test]
fn family_pin_numeric_distinct() {
    // The family pins: the flag is DISTINCT from the two numeric
    // constants (3 / 8 — probe P1).
    assert_ne!(version(), sync_priority());
    assert_eq!(version(), 3);
    assert_eq!(sync_priority(), 8);
}

#[test]
fn design_rationale_pin() {
    // The design rationale (the JS comment paraphrased): skipped
    // records are retried by the snapshot diff — the flag stays
    // true across every sync round (no state dependence).
    for _ in 0..10 {
        assert_eq!(allow_skipped_record(), true);
    }
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the flag NEVER drifts (probe purity).
    for i in 0..1000u64 {
        assert_eq!(allow_skipped_record(), true, "iteration {i}");
        assert_eq!(
            allow_skipped_record(),
            reference_allow_skipped_record(),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // The flag is context-free: extreme surrounding values cannot
    // move it (the pin: true stays true; u64::MAX noise inert).
    let noise: u64 = u64::MAX;
    let _ = noise.wrapping_mul(2).wrapping_add(1);
    assert_eq!(allow_skipped_record(), true);
    // The flag NEVER depends on the noise magnitude (the pin
    // against reference + literal in one breath).
    assert_eq!(allow_skipped_record(), reference_allow_skipped_record());
}

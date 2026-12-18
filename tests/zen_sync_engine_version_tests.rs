// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get version()` —
// `src/zen/sync/ZenSpacesSync.sys.mjs:140` (Q2909 — size 3): the
// engine version getter — the VERBATIM constant 3. Citation:
// ZenSpacesSync.sys.mjs:140 — the queue row Q2909 (own line, exact,
// no range). Pins from probe b231_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sync::{sync_priority, version};

fn reference_version() -> u32 {
    // Independent test reference for the original getter
    // `get version() { return 3; }` (ZenSpacesSync.sys.mjs:140):
    // the SyncEngine version contract — the literal 3.
    3
}

#[test]
fn unit_reference_constant() {
    // The port answer equals the independent reference (3).
    assert_eq!(version(), reference_version());
}

#[test]
fn strict_type_u32() {
    // Strict type pin: the getter yields a u32 number (no coercion
    // into another integral form).
    let v: u32 = version();
    assert_eq!(v, 3);
}

#[test]
fn verbatim_literal_pin() {
    // The EXACT literal: 3 (the probe P1 exact-constant witness).
    assert_eq!(version(), 3);
    // NOT 8, NOT 0, NOT u32::MAX.
    assert_ne!(version(), 8);
    assert_ne!(version(), 0);
    assert_ne!(version(), u32::MAX);
}

#[test]
fn family_pin_sync_priority_distinct() {
    // The family pins: the three engine accessors carry DISTINCT
    // constants (3 / 8 / true — probe P1).
    assert_ne!(version(), sync_priority());
    assert_eq!(sync_priority(), 8);
}

#[test]
fn family_pin_not_boolean() {
    // The version is a NUMBER — not the allowSkippedRecord boolean
    // flag (the family distinction; probe P1 type pins).
    assert_eq!(version(), 3);
    assert_ne!(version() as i64, 0);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the constant NEVER drifts (probe purity).
    for i in 0..1000u64 {
        assert_eq!(version(), 3, "iteration {i}");
        assert_eq!(version(), reference_version(), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // The constant is context-free: extreme surrounding values
    // cannot move it (the pin: 3 stays 3; u32::MAX noise inert).
    let noise: u32 = u32::MAX;
    let _ = noise.wrapping_mul(2).wrapping_add(1);
    assert_eq!(version(), 3);
    assert_eq!(version().wrapping_neg(), 4294967293u32); // -3 form.
}

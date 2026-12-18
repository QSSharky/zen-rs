// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get syncPriority()` —
// `src/zen/sync/ZenSpacesSync.sys.mjs:144` (Q2910 — size 3): the
// sync priority getter — the VERBATIM constant 8. Citation:
// ZenSpacesSync.sys.mjs:144 — the queue row Q2910 (own line, exact,
// no range). Pins from probe b231_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sync::{sync_priority, version};

fn reference_sync_priority() -> u32 {
    // Independent test reference for the original getter
    // `get syncPriority() { return 8; }` (ZenSpacesSync.sys.mjs
    // :144): the SyncEngine priority contract — the literal 8.
    8
}

#[test]
fn unit_reference_constant() {
    // The port answer equals the independent reference (8).
    assert_eq!(sync_priority(), reference_sync_priority());
}

#[test]
fn strict_type_u32() {
    // Strict type pin: the getter yields a u32 number.
    let p: u32 = sync_priority();
    assert_eq!(p, 8);
}

#[test]
fn verbatim_literal_pin() {
    // The EXACT literal: 8 (the probe P1 exact-constant witness).
    assert_eq!(sync_priority(), 8);
    // NOT 3, NOT 0, NOT u32::MAX.
    assert_ne!(sync_priority(), 3);
    assert_ne!(sync_priority(), 0);
    assert_ne!(sync_priority(), u32::MAX);
}

#[test]
fn family_pin_version_distinct() {
    // The family pins: version 3 ≠ priority 8 (probe P1).
    assert_ne!(version(), sync_priority());
    assert_eq!(version(), 3);
}

#[test]
fn family_pin_not_boolean() {
    // The priority is a NUMBER — not the allowSkippedRecord flag
    // (the family distinction; probe P1 type pins).
    assert_eq!(sync_priority(), 8);
    assert_ne!(sync_priority() as i64, 0);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the constant NEVER drifts (probe purity).
    for i in 0..1000u64 {
        assert_eq!(sync_priority(), 8, "iteration {i}");
        assert_eq!(sync_priority(), reference_sync_priority(), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // The constant is context-free: extreme surrounding values
    // cannot move it (the pin: 8 stays 8; u32::MAX noise inert).
    let noise: u32 = u32::MAX;
    let _ = noise.wrapping_mul(2).wrapping_add(1);
    assert_eq!(sync_priority(), 8);
    assert_eq!(sync_priority().wrapping_neg(), 4294967288u32); // -8 form.
}

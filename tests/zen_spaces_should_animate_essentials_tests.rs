// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get shouldAnimateEssentials()` —
// `src/zen/spaces/ZenSpaceManager.mjs:330` (Q2645): the essentials
// animation gate (pref || !!creatingWorkspaceId). Pins from probe
// b118_probe.js P3 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::spaces::should_animate_essentials;

fn reference_gate(pref: bool, id: u64) -> bool {
    // Independent test reference for
    // `this.containerSpecificEssentials || !!this.creatingWorkspaceId`
    // (ZenSpaceManager.mjs:331): explicit branch instead of the
    // `||` operator chain.
    if pref {
        return true;
    }
    if id != 0 {
        return true;
    }
    false
}

#[test]
fn unit_pref_true_wins_short_circuit() {
    // P3a/P3e: the pref true → the gate is true and the second
    // operand is never consulted (|| short-circuit — the u64 value
    // is irrelevant then).
    assert!(should_animate_essentials(true, 0));
    assert!(should_animate_essentials(true, 7));
    assert!(should_animate_essentials(true, u64::MAX));
}

#[test]
fn unit_both_falsy_false() {
    // P3b: pref false + id 0 (null/"" decomposition) → false.
    assert!(!should_animate_essentials(false, 0));
}

#[test]
fn unit_id_nonzero_true() {
    // P3c: the creating-workspace id is set (non-zero uuid handle)
    // → true even with the pref off.
    assert!(should_animate_essentials(false, 7));
    assert!(should_animate_essentials(false, u64::MAX));
}

#[test]
fn unit_id_zero_is_null_witness() {
    // P3d decomposition: the JS field is string|null — `!!""` and
    // `!!null` are both false; the u64 model maps them to 0.
    assert!(!should_animate_essentials(false, 0));
    assert!(should_animate_essentials(false, 1)); // the boundary: ANY non-zero is truthy
}

#[test]
fn unit_reference_matches_full_truth_table() {
    // The port and the independent reference agree across the whole
    // 2×domain truth table.
    for &(pref, id) in &[
        (false, 0_u64),
        (false, 1),
        (false, u64::MAX),
        (true, 0),
        (true, 1),
        (true, u64::MAX),
    ] {
        assert_eq!(
            should_animate_essentials(pref, id),
            reference_gate(pref, id),
            "pref={pref} id={id}"
        );
    }
}

#[test]
fn family_shared_pref_field() {
    // P7d: containerSpecificEssentials is the SHARED pref field —
    // the same bool also gates getEssentialsSection (:389). Witness:
    // the gate flips exactly with the pref when no id is set.
    assert!(!should_animate_essentials(false, 0));
    assert!(should_animate_essentials(true, 0));
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (pure boolean expr).
    for _ in 0..1000 {
        assert!(should_animate_essentials(true, 0));
        assert!(!should_animate_essentials(false, 0));
        assert!(should_animate_essentials(false, 3));
    }
}

#[test]
fn security_no_surface() {
    // The domain is bool + u64: no injection surface; the expression
    // is total; every input pair has a defined answer.
    assert!(should_animate_essentials(false, u64::MAX));
    assert!(!should_animate_essentials(false, 0));
    assert!(should_animate_essentials(true, u64::MAX));
}

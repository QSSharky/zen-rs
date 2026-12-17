// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get privateWindowOrDisabled()` —
// `src/zen/spaces/ZenSpaceManager.mjs:786` (Q2676): the
// private/disabled gate. Pins from probe b119_probe.js P6 (Node v24
// host-language reimplementation with recording harness; NOT
// original-code runs).
use rewritten_rust::zen::spaces::private_window_or_disabled;

fn reference_gate(should_have: bool, syncing: bool) -> bool {
    // Independent test reference for
    // `!this.shouldHaveWorkspaces || !this.currentWindowIsSyncing`
    // (ZenSpaceManager.mjs:787): explicit branches instead of the
    // negated-disjunction.
    if !should_have {
        return true;
    }
    if !syncing {
        return true;
    }
    false
}

#[test]
fn unit_no_workspaces_true() {
    // P6a: !shouldHaveWorkspaces → true (the first negation fires).
    assert!(private_window_or_disabled(false, true));
}

#[test]
fn unit_not_syncing_true() {
    // P6b: !currentWindowIsSyncing → true (the second negation
    // fires).
    assert!(private_window_or_disabled(true, false));
}

#[test]
fn unit_both_good_false() {
    // P6c: the ONE false cell — workspaces present AND syncing.
    assert!(!private_window_or_disabled(true, true));
}

#[test]
fn unit_both_bad_true() {
    // P6d: neither condition → true.
    assert!(private_window_or_disabled(false, false));
}

#[test]
fn unit_truth_table_and_de_morgan() {
    // P6e: the port matches the independent reference across the
    // full 2×2 table, and the negated-disjunction is De
    // Morgan-equivalent to !(a && b).
    for &(a, b) in &[(false, false), (false, true), (true, false), (true, true)] {
        assert_eq!(
            private_window_or_disabled(a, b),
            reference_gate(a, b),
            "a={a} b={b}"
        );
        assert_eq!(private_window_or_disabled(a, b), !(a && b));
    }
}

#[test]
fn family_consumers_gated() {
    // P7b: the consumers are _handleAppCommand (:648) and the wheel
    // handler (:681) — both bail when the gate is true. Witness:
    // the gate's single false cell is the only pass-through.
    assert!(!private_window_or_disabled(true, true)); // pass
    assert!(private_window_or_disabled(false, true)); // bail
    assert!(private_window_or_disabled(true, false)); // bail
    assert!(private_window_or_disabled(false, false)); // bail
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (pure boolean expr).
    for _ in 0..1000 {
        assert!(!private_window_or_disabled(true, true));
        assert!(private_window_or_disabled(false, false));
    }
}

#[test]
fn security_no_surface() {
    // The domain is two bools: no injection surface; the gate is
    // total; every input pair has a defined answer.
    assert!(!private_window_or_disabled(true, true));
    assert!(private_window_or_disabled(false, false));
}

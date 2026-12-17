// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get canCollectSessionRestoreFragments()`
// — `src/zen/spaces/ZenSpaceManager.mjs:548` (Q2658): the
// session-restore collection gate. Pins from probe b119_probe.js P2
// (Node v24 host-language reimplementation with recording harness;
// NOT original-code runs).
use rewritten_rust::zen::spaces::can_collect_session_restore_fragments;

fn reference_gate(initialized: bool, container: Option<u64>) -> bool {
    // Independent test reference for
    // `this._hasInitializedTabsStrip && !!this.activeWorkspaceElement
    //  ?.tabsContainer` (ZenSpaceManager.mjs:550-552): explicit
    // nested branches instead of the `&&` chain.
    if !initialized {
        return false;
    }
    match container {
        Some(_) => true,
        None => false,
    }
}

#[test]
fn unit_both_conditions_true() {
    // P2a: initialized strip + present container → true.
    assert!(can_collect_session_restore_fragments(true, Some(10)));
}

#[test]
fn unit_uninitialized_false() {
    // P2b: the strip is NOT initialized → false (the && short-circuits
    // — the container is never consulted; the truth-table witness:
    // even a present container cannot rescue the gate).
    assert!(!can_collect_session_restore_fragments(false, Some(10)));
}

#[test]
fn unit_null_container_false() {
    // P2c: the optional-chained container is null/undefined → `!!`
    // falsy → false (even with an initialized strip).
    assert!(!can_collect_session_restore_fragments(true, None));
}

#[test]
fn unit_both_false() {
    // P2d: neither condition → false.
    assert!(!can_collect_session_restore_fragments(false, None));
}

#[test]
fn unit_reference_matches_full_truth_table() {
    // The port and the independent reference agree across the whole
    // 2×2 truth table.
    for &(initialized, container) in &[
        (false, None),
        (false, Some(1_u64)),
        (true, None),
        (true, Some(1)),
    ] {
        assert_eq!(
            can_collect_session_restore_fragments(initialized, container),
            reference_gate(initialized, container),
            "init={initialized} container={container:?}"
        );
    }
}

#[test]
fn family_guards_the_fragments_map() {
    // P7c: the gate guards session-restore collection — Q2659
    // (beginSessionRestoreFragments) creates the Map ONLY behind
    // this gate; Q2660/Q2661 read it. Witness: the gate's single
    // true cell opens the collection path.
    assert!(can_collect_session_restore_fragments(true, Some(7)));
    assert!(!can_collect_session_restore_fragments(true, None));
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (pure boolean expr).
    for _ in 0..1000 {
        assert!(can_collect_session_restore_fragments(true, Some(1)));
        assert!(!can_collect_session_restore_fragments(false, Some(1)));
    }
}

#[test]
fn security_no_surface() {
    // The domain is bool + Option<u64>: no injection surface; the
    // gate is total; every input pair has a defined answer.
    assert!(!can_collect_session_restore_fragments(
        false,
        Some(u64::MAX)
    ));
    assert!(can_collect_session_restore_fragments(true, Some(u64::MAX)));
}

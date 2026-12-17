// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get workspaceEnabled()` —
// `src/zen/spaces/ZenSpaceManager.mjs:790` (Q2677): the
// workspaces-enabled double conjunction. Pins from probe
// b122_probe.js P6/P7 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::spaces::{private_window_or_disabled, workspace_enabled};

#[test]
fn unit_on_open_true() {
    // P6a: feature on + window open — enabled.
    assert!(workspace_enabled(true, false));
}

#[test]
fn unit_closed_blocks() {
    // P6b: window.closed true — blocks (the second leg).
    assert!(!workspace_enabled(true, true));
}

#[test]
fn unit_disabled_blocks() {
    // P6c: feature off — blocks (the first leg).
    assert!(!workspace_enabled(false, false));
}

#[test]
fn unit_off_and_closed() {
    // P6d: both legs blocked — false.
    assert!(!workspace_enabled(false, true));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference for `return this.shouldHaveWorkspaces &&
    // !window.closed;` (ZenSpaceManager.mjs:791): explicit branch.
    let reference = |should_have: bool, closed: bool| -> bool {
        if !should_have {
            return false;
        }
        !closed
    };
    for should_have in [false, true] {
        for closed in [false, true] {
            assert_eq!(
                workspace_enabled(should_have, closed),
                reference(should_have, closed),
                "should_have={should_have} closed={closed}"
            );
        }
    }
}

#[test]
fn family_shared_should_have_fact() {
    // P7c: the shouldHaveWorkspaces fact is SHARED with
    // private_window_or_disabled (Q2676): the same false value
    // blocks BOTH gates — the witness (disabled feature → enabled
    // gate false AND private gate true regardless of syncing).
    assert!(!workspace_enabled(false, false));
    assert!(private_window_or_disabled(false, true));
    // The symmetric case: enabled + syncing → both gates good.
    assert!(workspace_enabled(true, false));
    assert!(!private_window_or_disabled(true, true));
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results for fixed legs.
    for i in 0..1000 {
        let should_have = i % 2 == 0;
        let closed = i % 3 == 0;
        assert_eq!(
            workspace_enabled(should_have, closed),
            should_have && !closed,
            "i={i}"
        );
    }
}

#[test]
fn security_no_surface() {
    // The domain is TWO bools: no injection surface whatsoever;
    // the gate is total (every input pair has a defined result).
    for should_have in [false, true] {
        for closed in [false, true] {
            let _ = workspace_enabled(should_have, closed);
        }
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `static readySwipeOpenLibrary()` —
// `src/zen/library/ZenLibrary.mjs:635-646` (Q1366 — size 12):
// the swipe readiness predicate. Citation: ZenLibrary.mjs:635 —
// the queue row Q1366 (own line, exact, no range). Pins from
// probe b323_probe.js (54/54 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::library::zen_library::ready_swipe_open_library;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_left_side_first_index_true() {
    // RS1: libraryOnRight=false — the target is index 0.
    assert!(ready_swipe_open_library(
        vec![10, 20, 30],
        10,
        false,
        true,
        true
    ));
}

#[test]
fn unit_right_side_last_index_true() {
    // RS2: libraryOnRight=true — the target is len-1.
    assert!(ready_swipe_open_library(
        vec![10, 20, 30],
        30,
        true,
        true,
        true
    ));
}

#[test]
fn unit_right_side_wrong_index_false() {
    // RS3: right side — the current is NOT the last.
    assert!(!ready_swipe_open_library(
        vec![10, 20, 30],
        10,
        true,
        true,
        true
    ));
}

#[test]
fn unit_empty_right_sentinel_quirk_true() {
    // RS4a: THE QUIRK — empty array + right side: the target
    // len-1 is -1 and the absent handle (-1) EQUALS it — TRUE
    // before the && chain (the signed-domain mirror).
    assert!(ready_swipe_open_library(vec![], 99, true, true, true));
}

#[test]
fn unit_empty_left_false() {
    // RS4b: empty array + left side: target 0, absent -1 — false.
    assert!(!ready_swipe_open_library(vec![], 99, false, true, true));
}

#[test]
fn unit_disabled_false() {
    // RS5: libraryEnabled=false — the && chain yields false.
    assert!(!ready_swipe_open_library(vec![10], 10, false, false, true));
}

#[test]
fn unit_no_swipe_false() {
    // RS6: shouldSwipeEdgeActions=false — the chain yields false.
    assert!(!ready_swipe_open_library(vec![10], 10, false, true, false));
}

#[test]
fn unit_purity_x1000() {
    // RS7: the predicate is PURE — 1000 alternating runs.
    for _ in 0..1000 {
        assert!(ready_swipe_open_library(
            vec![10, 20],
            10,
            false,
            true,
            true
        ));
        assert!(!ready_swipe_open_library(
            vec![10, 20],
            10,
            true,
            true,
            true
        ));
    }
}

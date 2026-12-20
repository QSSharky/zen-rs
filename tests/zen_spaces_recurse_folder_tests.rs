// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `recurse_folder` —
// zen/spaces/manager_getters.rs (B404); original
// src/zen/spaces/ZenSpaceManager.mjs:2115-2123 (Q2733 — the nested
// arrow inside #fixTabPositions; the queue row is UNIQUE, so the
// named free-fn port flips it). Pins from probe b404_probe.js 78/78
// (RF1-RF4; Node v24 host-language reimplementation; NOT
// original-code runs). The JS recursion is POST-ORDER: for a tab's
// chain [G, H] the H assignment fires in the recurseFolder(G) frame
// FIRST, the G assignment in the recurseFolder(tab) frame SECOND —
// OUTERMOST FIRST; usedGroups + pPos are the shared closure state.
use rewritten_rust::zen::spaces::recurse_folder;

#[test]
fn unit_outermost_first() {
    // RF1: chain [10, 20, 30] (30 = outermost) assigns I=30, H=20,
    // G=10 — the reverse of the chain order.
    let mut used: Vec<u64> = Vec::new();
    let mut p_pos: i64 = 0;
    let out = recurse_folder(&[10, 20, 30], &mut used, &mut p_pos);
    let ids: Vec<u64> = out.iter().map(|g| g.group_id).collect();
    let p: Vec<i64> = out.iter().map(|g| g.p_pos).collect();
    assert_eq!(ids, vec![30, 20, 10]);
    assert_eq!(p, vec![0, 1, 2]);
    assert_eq!(p_pos, 3);
}

#[test]
fn unit_single_chain() {
    // RF1b: chain [9] (no nesting) assigns 9 with pPos 0.
    let mut used: Vec<u64> = Vec::new();
    let mut p_pos: i64 = 0;
    let out = recurse_folder(&[9], &mut used, &mut p_pos);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].group_id, 9);
    assert_eq!(out[0].p_pos, 0);
}

#[test]
fn unit_used_groups_shared() {
    // RF2: the second call with the SAME group id skips it (the
    // first-encounter-wins semantics across tabs).
    let mut used: Vec<u64> = Vec::new();
    let mut p_pos: i64 = 0;
    let first = recurse_folder(&[7], &mut used, &mut p_pos);
    let second = recurse_folder(&[7], &mut used, &mut p_pos);
    assert_eq!(first.len(), 1);
    assert!(second.is_empty());
    assert_eq!(p_pos, 1);
}

#[test]
fn unit_p_pos_continuation() {
    // RF3: pPos continues from its current value (NOT reset).
    let mut used: Vec<u64> = Vec::new();
    let mut p_pos: i64 = 5;
    let out = recurse_folder(&[9], &mut used, &mut p_pos);
    assert_eq!(out[0].p_pos, 5);
    assert_eq!(p_pos, 6);
}

#[test]
fn unit_empty_chain() {
    // RF4: the empty chain → no assignments, pPos untouched.
    let mut used: Vec<u64> = Vec::new();
    let mut p_pos: i64 = 0;
    let out = recurse_folder(&[], &mut used, &mut p_pos);
    assert!(out.is_empty());
    assert_eq!(p_pos, 0);
    assert!(used.is_empty());
}

#[test]
fn unit_partial_overlap() {
    // The outer id already used → only the inner one assigns; the
    // order still processes outermost FIRST (the skip is silent).
    let mut used: Vec<u64> = vec![20];
    let mut p_pos: i64 = 3;
    let out = recurse_folder(&[10, 20], &mut used, &mut p_pos);
    assert_eq!(out.len(), 1);
    assert_eq!(out[0].group_id, 10);
    assert_eq!(out[0].p_pos, 3);
    assert_eq!(p_pos, 4);
}

#[test]
fn behavioral_p_pos_increment_per_assignment() {
    // pPos advances by the NUMBER OF ASSIGNMENTS (skipped ids do
    // NOT consume).
    let mut used: Vec<u64> = Vec::new();
    let mut p_pos: i64 = 0;
    recurse_folder(&[1, 2], &mut used, &mut p_pos);
    assert_eq!(p_pos, 2);
    recurse_folder(&[3], &mut used, &mut p_pos);
    assert_eq!(p_pos, 3);
    recurse_folder(&[1], &mut used, &mut p_pos); // already used
    assert_eq!(p_pos, 3);
}

#[test]
fn unit_mixed_order_two_calls() {
    // The cross-call state: call1 [A, B] → [(B,0),(A,1)]; call2
    // [B, C] → [(C,2)] (B used, C fresh).
    let mut used: Vec<u64> = Vec::new();
    let mut p_pos: i64 = 0;
    let first = recurse_folder(&[100, 200], &mut used, &mut p_pos);
    let second = recurse_folder(&[200, 300], &mut used, &mut p_pos);
    assert_eq!(first.len(), 2);
    assert_eq!(first[0].group_id, 200);
    assert_eq!(first[1].group_id, 100);
    assert_eq!(second.len(), 1);
    assert_eq!(second[0].group_id, 300);
    assert_eq!(second[0].p_pos, 2);
    // the used state accumulates across calls.
    assert_eq!(used.len(), 3);
}

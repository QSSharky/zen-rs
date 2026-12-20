// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `fix_tab_positions` —
// zen/spaces/manager_getters.rs (B404); original
// src/zen/spaces/ZenSpaceManager.mjs:2105-2131 (Q2732). Pins from
// probe b404_probe.js 78/78 (FP1-FP10; Node v24 host-language
// reimplementation; NOT original-code runs). The tabContainer gate
// fires _invalidateCachedTabs BEFORE the positions; the shared state
// (usedGroups + tPos/pPos) spans the WHOLE loop; per tab: the group
// recursion FIRST (outermost group first), then _index (every tab),
// then _pPos (only non zen-empty-tab).
use rewritten_rust::zen::spaces::fix_tab_positions;
use rewritten_rust::zen::spaces::{GroupPositionResult, TabPositionInput};
use std::cell::RefCell;

fn tab(id: u64, chain: &[u64], zen_empty: bool) -> TabPositionInput {
    TabPositionInput {
        id,
        group_chain: chain.to_vec(),
        zen_empty_tab: zen_empty,
    }
}

#[test]
fn unit_tab_container_gate_invalidate() {
    // FP1: tabContainer present → invalidate ONCE, before positions.
    let calls = RefCell::new(0);
    let outcome = fix_tab_positions(&[tab(1, &[], false)], true, || {
        *calls.borrow_mut() += 1;
    });
    assert_eq!(*calls.borrow(), 1);
    assert_eq!(outcome.tabs.len(), 1);
}

#[test]
fn unit_no_tab_container_no_invalidate() {
    // FP2: tabContainer null → invalidate NOT called.
    let calls = RefCell::new(0);
    fix_tab_positions(&[tab(1, &[], false)], false, || {
        *calls.borrow_mut() += 1;
    });
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_index_sequence() {
    // FP3: _index 0..n-1 in tab order (every tab).
    let outcome = fix_tab_positions(
        &[tab(10, &[], false), tab(20, &[], true), tab(30, &[], false)],
        false,
        || {},
    );
    let indices: Vec<i64> = outcome.tabs.iter().map(|t| t.index).collect();
    assert_eq!(indices, vec![0, 1, 2]);
}

#[test]
fn unit_p_pos_skips_zen_empty() {
    // FP4: _pPos only for the non zen-empty-tab tabs.
    let outcome = fix_tab_positions(
        &[tab(10, &[], false), tab(20, &[], true), tab(30, &[], false)],
        false,
        || {},
    );
    let p: Vec<Option<i64>> = outcome.tabs.iter().map(|t| t.p_pos).collect();
    assert_eq!(p, vec![Some(0), None, Some(1)]);
}

#[test]
fn unit_nested_chain_outermost_first() {
    // FP5: chain [100, 200] (100 = direct, 200 = outermost): the
    // 200 assignment happens FIRST (the recurseFolder(G) frame),
    // then 100; the tab's own _pPos consumes the NEXT slot.
    let outcome = fix_tab_positions(&[tab(1, &[100, 200], false)], false, || {});
    assert_eq!(
        outcome.groups,
        vec![
            GroupPositionResult {
                group_id: 200,
                p_pos: 0
            },
            GroupPositionResult {
                group_id: 100,
                p_pos: 1
            },
        ]
    );
    assert_eq!(outcome.tabs[0].p_pos, Some(2));
}

#[test]
fn unit_shared_group_once() {
    // FP6: the same group id under two tabs — assigned ONCE (the
    // first tab), the second tab's recursion skips it.
    let outcome = fix_tab_positions(
        &[tab(1, &[500], false), tab(2, &[500], false)],
        false,
        || {},
    );
    assert_eq!(outcome.groups.len(), 1);
    assert_eq!(outcome.groups[0].group_id, 500);
    assert_eq!(outcome.groups[0].p_pos, 0);
    // tab1: group 0, own 1; tab2: group skipped, own 2.
    assert_eq!(outcome.tabs[0].p_pos, Some(1));
    assert_eq!(outcome.tabs[1].p_pos, Some(2));
}

#[test]
fn unit_empty_tabs() {
    // FP7: the empty slice → empty outcome.
    let outcome = fix_tab_positions(&[], false, || {});
    assert!(outcome.tabs.is_empty());
    assert!(outcome.groups.is_empty());
}

#[test]
fn unit_groups_before_tab_p_pos() {
    // FP8: the group recursion consumes pPos BEFORE the tab's own
    // _pPos (the JS loop order).
    let outcome = fix_tab_positions(&[tab(1, &[10], false)], false, || {});
    assert_eq!(outcome.groups[0].p_pos, 0);
    assert_eq!(outcome.tabs[0].p_pos, Some(1));
}

#[test]
fn unit_index_for_all_including_empty() {
    // FP9: _index is assigned to EVERY tab (including zen-empty);
    // _pPos never for them.
    let outcome = fix_tab_positions(&[tab(1, &[], true), tab(2, &[], true)], false, || {});
    let indices: Vec<i64> = outcome.tabs.iter().map(|t| t.index).collect();
    assert_eq!(indices, vec![0, 1]);
    assert!(outcome.tabs.iter().all(|t| t.p_pos.is_none()));
}

#[test]
fn unit_mixed_multi_tab_order() {
    // FP10: two tabs with different groups — the consumption order
    // follows the tab order: G10=0, t1=1, G20=2, t2=3.
    let outcome = fix_tab_positions(&[tab(1, &[10], false), tab(2, &[20], false)], false, || {});
    assert_eq!(outcome.groups[0].group_id, 10);
    assert_eq!(outcome.groups[0].p_pos, 0);
    assert_eq!(outcome.groups[1].group_id, 20);
    assert_eq!(outcome.groups[1].p_pos, 2);
    assert_eq!(outcome.tabs[0].p_pos, Some(1));
    assert_eq!(outcome.tabs[1].p_pos, Some(3));
}

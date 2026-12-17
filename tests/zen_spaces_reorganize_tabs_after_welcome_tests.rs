// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `reorganizeTabsAfterWelcome()` —
// `src/zen/spaces/ZenSpaceManager.mjs:3593` (Q2785 — size 9): the
// isTab FILTER over the arrowScrollbox children + the
// moveTabToWorkspace loop (the children read host-side). Citation:
// ZenSpaceManager.mjs:3593 — the queue row Q2785 (own line, exact,
// no range). Pins from probe b200_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::reorganize_tabs_after_welcome;
use std::cell::Cell;

/// The IN-TEST reference — an independent filter+loop model.
fn ref_reorganize(
    children: &[u64],
    is_tab: impl Fn(u64) -> bool,
    active: u64,
    moved: &mut Vec<u64>,
) {
    // JS: Array.from(children).filter(isTab) then the for-loop.
    for &child in children {
        if is_tab(child) {
            let _ = active;
            moved.push(child);
        }
    }
}

#[test]
fn unit_filter_moves_only_tabs() {
    // P5: only isTab-true children are moved (the filter
    // semantics — a non-tab child NEVER reaches the move leg).
    let moved = std::cell::RefCell::new(Vec::new());
    reorganize_tabs_after_welcome(
        &[1, 2, 3, 4],
        |c| c % 2 == 1,
        77,
        |t, _| moved.borrow_mut().push(t),
    );
    assert_eq!(*moved.borrow(), vec![1u64, 3]);
}

#[test]
fn unit_slice_order_preserved() {
    // P5: the moves happen IN SLICE ORDER (Array.from preserves
    // the children order).
    let moved = std::cell::RefCell::new(Vec::new());
    reorganize_tabs_after_welcome(
        &[9, 8, 7, 6, 5],
        |_| true,
        1,
        |t, _| moved.borrow_mut().push(t),
    );
    assert_eq!(*moved.borrow(), vec![9u64, 8, 7, 6, 5]);
}

#[test]
fn unit_active_workspace_shared_on_every_move() {
    // P5: EVERY moved tab receives the SAME active workspace.
    let workspaces = std::cell::RefCell::new(Vec::new());
    reorganize_tabs_after_welcome(
        &[1, 2],
        |_| true,
        42,
        |_, w| workspaces.borrow_mut().push(w),
    );
    assert_eq!(*workspaces.borrow(), vec![42u64; 2]);
}

#[test]
fn unit_empty_children_zero_moves() {
    // P5: an empty children slice — zero moves.
    let calls = Cell::new(0);
    reorganize_tabs_after_welcome(&[], |_| true, 1, |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_all_filtered_zero_moves() {
    // P5: isTab false for every child — zero moves.
    let calls = Cell::new(0);
    reorganize_tabs_after_welcome(&[1, 2, 3], |_| false, 1, |_, _| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme handles (0 / u64::MAX) never panic.
    let moved = std::cell::RefCell::new(Vec::new());
    reorganize_tabs_after_welcome(
        &[0, u64::MAX],
        |_| true,
        u64::MAX,
        |t, w| moved.borrow_mut().push((t, w)),
    );
    assert_eq!(
        *moved.borrow(),
        vec![(0u64, u64::MAX), (u64::MAX, u64::MAX)]
    );
}

#[test]
fn family_pair_move_tab_to_workspace_shape() {
    // Family pin: the move leg shape — the sibling
    // move_tab_to_workspace port (manager_getters) composes the
    // move over a slice; this port's move seam receives
    // (tab, workspace) per tab (the same pair shape — witnessed
    // by both ports coexisting at the flat level).
    let moved = std::cell::RefCell::new(Vec::new());
    reorganize_tabs_after_welcome(
        &[5],
        |_| true,
        3,
        |t, w| {
            moved.borrow_mut().push((t, w));
        },
    );
    assert_eq!(*moved.borrow(), vec![(5u64, 3u64)]);
    // the sibling:
    let out = rewritten_rust::zen::spaces::move_tab_to_workspace(5u64, "ws", |tabs, ws| {
        (tabs.len(), ws.to_string())
    });
    assert_eq!(out, (1, "ws".to_string()));
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (children shape, predicate) matches the
    // independent reference — stable answers, no drift.
    for i in 0..1000 {
        let len = i % 5;
        let children: Vec<u64> = (0..len).map(|k| (i + k) as u64).collect();
        let pred = |c: u64| c % 2 == (i % 2);
        let mut expect = Vec::new();
        ref_reorganize(&children, pred, i, &mut expect);
        let actual = std::cell::RefCell::new(Vec::new());
        reorganize_tabs_after_welcome(&children, pred, i, |t, _| {
            actual.borrow_mut().push(t);
        });
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}

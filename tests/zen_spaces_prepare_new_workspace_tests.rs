// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `prepare_new_workspace` —
// zen/spaces/manager_getters.rs (B403). Pins from probe b403_probe.js
// 89/89 (VI1-VI10; Node v24 host-language reimplementation; NOT
// original-code runs). The scan: the three-predicate gate (no
// workspace-id + unpinned + non-essential === "true"); each qualifier
// moves via the moveTabToWorkspace seam (FnMut — per-tab in the loop);
// the tabCount === 0 leg calls selectEmptyTab.
use rewritten_rust::zen::spaces::prepare_new_workspace;
use rewritten_rust::zen::spaces::TabMoveCandidate;
use std::cell::RefCell;

fn cand(id: u64, has_ws_id: bool, pinned: bool, essential: bool) -> TabMoveCandidate {
    TabMoveCandidate {
        id,
        has_workspace_id: has_ws_id,
        pinned,
        zen_essential: essential,
    }
}

#[test]
fn unit_qualifying_tab_moved_with_uuid() {
    // VI1a/b: the unassigned, unpinned, non-essential tab moves with
    // space.uuid; tabCount 1 → selectEmptyTab NOT called.
    let tabs = [cand(1, false, false, false)];
    let moves = RefCell::new(Vec::<(u64, String)>::new());
    let mut selects = 0;
    prepare_new_workspace(
        "ws-new",
        &tabs,
        |id, uuid| moves.borrow_mut().push((id, uuid.to_string())),
        || selects += 1,
    );
    assert_eq!(*moves.borrow(), vec![(1, "ws-new".to_string())]);
    assert_eq!(selects, 0);
}

#[test]
fn unit_essential_true_not_moved() {
    // VI2: the essential "true" tab is NOT moved; nothing else moved →
    // selectEmptyTab fires.
    let tabs = [cand(2, false, false, true)];
    let mut moves = 0;
    let mut selects = 0;
    prepare_new_workspace("ws-new", &tabs, |_id, _uuid| moves += 1, || selects += 1);
    assert_eq!(moves, 0);
    assert_eq!(selects, 1);
}

#[test]
fn unit_essential_false_string_is_moved() {
    // VI3 (QUIRK): the essential leg compares the STRING "true" —
    // "false" (any other value) is NOT essential → moved.
    let tabs = [cand(3, false, false, false)]; // the host extracted false
    let moves = RefCell::new(0);
    prepare_new_workspace(
        "ws-new",
        &tabs,
        |_id, _uuid| *moves.borrow_mut() += 1,
        || {},
    );
    assert_eq!(*moves.borrow(), 1);
}

#[test]
fn unit_has_workspace_id_not_moved() {
    // VI4: the tab WITH a workspace-id is NOT moved.
    let tabs = [cand(4, true, false, false)];
    let mut moves = 0;
    let mut selects = 0;
    prepare_new_workspace("ws-new", &tabs, |_id, _uuid| moves += 1, || selects += 1);
    assert_eq!(moves, 0);
    assert_eq!(selects, 1);
}

#[test]
fn unit_pinned_not_moved() {
    // VI5: the pinned tab is NOT moved.
    let tabs = [cand(5, false, true, false)];
    let mut moves = 0;
    let mut selects = 0;
    prepare_new_workspace("ws-new", &tabs, |_id, _uuid| moves += 1, || selects += 1);
    assert_eq!(moves, 0);
    assert_eq!(selects, 1);
}

#[test]
fn unit_mixed_only_qualifiers_move_order_preserved() {
    // VI6: the mixed scan — only the two qualifiers move, in the scan
    // order; tabCount 2 → no selectEmptyTab (VI6b).
    let tabs = [
        cand(6, true, false, false),
        cand(7, false, true, false),
        cand(8, false, false, true),
        cand(9, false, false, false),
        cand(10, false, false, false),
    ];
    let moves = RefCell::new(Vec::<(u64, String)>::new());
    let mut selects = 0;
    prepare_new_workspace(
        "ws-new",
        &tabs,
        |id, uuid| moves.borrow_mut().push((id, uuid.to_string())),
        || selects += 1,
    );
    assert_eq!(
        *moves.borrow(),
        vec![(9, "ws-new".to_string()), (10, "ws-new".to_string())]
    );
    assert_eq!(selects, 0);
}

#[test]
fn unit_empty_tabs_selects_empty_tab() {
    // VI7: the empty snapshot → tabCount 0 → selectEmptyTab EXACTLY once.
    let mut selects = 0;
    prepare_new_workspace("ws-new", &[], |_id, _uuid| {}, || selects += 1);
    assert_eq!(selects, 1);
}

#[test]
fn unit_uuid_verbatim_per_move() {
    // VI8: the uuid passes VERBATIM to EVERY move (whitespace included —
    // no trimming).
    let tabs = [cand(11, false, false, false), cand(12, false, false, false)];
    let moves = RefCell::new(Vec::<String>::new());
    prepare_new_workspace(
        "  uuid with spaces  ",
        &tabs,
        |_id, uuid| moves.borrow_mut().push(uuid.to_string()),
        || {},
    );
    assert_eq!(moves.borrow().len(), 2);
    for uuid in moves.borrow().iter() {
        assert_eq!(uuid, "  uuid with spaces  ");
    }
}

#[test]
fn behavioral_select_fires_exactly_at_zero_moves() {
    // VI10: selectEmptyTab fires EXACTLY at tabCount === 0 — one move
    // suppresses it; zero moves triggers it (not <=, not per-tab).
    let mut selects = 0;
    let moves_1 = [cand(13, false, false, false)];
    prepare_new_workspace("u", &moves_1, |_id, _uuid| {}, || selects += 1);
    assert_eq!(selects, 0); // one move → no select
    let moves_0 = [cand(14, true, false, false)];
    prepare_new_workspace("u", &moves_0, |_id, _uuid| {}, || selects += 1);
    assert_eq!(selects, 1); // zero moves → select
}

#[test]
fn behavioral_no_return_statement() {
    // The port returns () — the JS statement convention (the B360/D2);
    // the tabCount is host-observable through the move seam only.
    let tabs = [cand(15, false, false, false)];
    let moves = RefCell::new(0);
    prepare_new_workspace("u", &tabs, |_id, _uuid| *moves.borrow_mut() += 1, || {});
    assert_eq!(*moves.borrow(), 1);
    // (the () return is compile-time: no value to assert)
}

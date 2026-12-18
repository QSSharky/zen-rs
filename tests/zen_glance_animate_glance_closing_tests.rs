// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#animateGlanceClosing(onTabClose,
// browserSidebarContainer, sidebarButtons, setNewID)` —
// `src/zen/glance/ZenGlanceManager.mjs:1178` (Q1257 — size 21): the
// closingGlance GUARD (0 legs + None) + the TWO field writes + the
// moveTabAfter + the openTab BRANCH (4 legs + None) + the THREE
// delegations + the executeClosingAnimation return — 0/4/7 legs +
// the Option<u64> return. Citation: ZenGlanceManager.mjs:1178 — the
// queue row Q1257 (own line, exact, no range). Pins from probe
// b227_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::glance::animate_glance_closing;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_agc(
    order: &RefCell<Vec<String>>,
    closing_glance: bool,
    on_tab_close: bool,
    tabs_length: usize,
    current_tab: u64,
    current_parent_tab: u64,
    container: u64,
    sidebar_buttons: u64,
    set_new_id: &str,
    exec_result: u64,
) -> Option<u64> {
    animate_glance_closing(
        closing_glance,
        on_tab_close,
        tabs_length,
        current_tab,
        current_parent_tab,
        container,
        sidebar_buttons,
        set_new_id,
        |value| {
            order
                .borrow_mut()
                .push(format!("writeClosingGlance:{value}"))
        },
        |value| order.borrow_mut().push(format!("writeAnimating:{value}")),
        |tab, parent| {
            order
                .borrow_mut()
                .push(format!("moveTabAfter:{tab}:{parent}"))
        },
        || order.borrow_mut().push("openTab".to_string()),
        || {
            order
                .borrow_mut()
                .push("prepareGlanceForClosing".to_string())
        },
        |buttons| {
            order
                .borrow_mut()
                .push(format!("animateSidebarButtons:{buttons}"))
        },
        |cont| {
            order
                .borrow_mut()
                .push(format!("animateParentBackgroundClose:{cont}"))
        },
        |id, close| {
            order
                .borrow_mut()
                .push(format!("executeClosingAnimation:{id}:{close}"));
            exec_result
        },
    )
}

#[test]
fn unit_reference_guard() {
    // P3: the GUARD corner — closingGlance true → ZERO legs + None
    // (the probe P3 guard witness).
    let order = RefCell::new(Vec::new());
    let result = run_agc(&order, true, false, 5, 55, 66, 77, 88, "new-id", 99);
    assert_eq!(result, None);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn order_exact_sequence_full() {
    // P3: the FULL path — 7 legs in the EXACT JS order: two field
    // writes → moveTabAfter → prepareGlanceForClosing →
    // animateSidebarButtons → animateParentBackgroundClose →
    // executeClosingAnimation; the return Some(handle).
    let order = RefCell::new(Vec::new());
    let result = run_agc(&order, false, false, 3, 55, 66, 77, 88, "new-id", 99);
    assert_eq!(result, Some(99));
    assert_eq!(
        *order.borrow(),
        vec![
            "writeClosingGlance:true",
            "writeAnimating:true",
            "moveTabAfter:55:66",
            "prepareGlanceForClosing",
            "animateSidebarButtons:88",
            "animateParentBackgroundClose:77",
            "executeClosingAnimation:new-id:false",
        ]
    );
}

#[test]
fn open_tab_branch() {
    // P3: the openTab BRANCH — onTabClose + tabs.length === 1 → 4
    // legs + None (the prepare/delegations/execute legs SKIPPED —
    // the probe P3 branch witness).
    let order = RefCell::new(Vec::new());
    let result = run_agc(&order, false, true, 1, 55, 66, 77, 88, "new-id", 99);
    assert_eq!(result, None);
    assert_eq!(
        *order.borrow(),
        vec![
            "writeClosingGlance:true",
            "writeAnimating:true",
            "moveTabAfter:55:66",
            "openTab",
        ]
    );
}

#[test]
fn branch_tabs_not_one() {
    // P3: the BRANCH corner — onTabClose true but tabs.length 2 →
    // the FULL path (the STRICT === 1 comparison; the probe P3 full
    // witness with tabs 3).
    let order = RefCell::new(Vec::new());
    let result = run_agc(&order, false, true, 2, 55, 66, 77, 88, "new-id", 99);
    assert_eq!(result, Some(99));
    assert_eq!(order.borrow().len(), 7);
    assert!(!order.borrow().contains(&"openTab".to_string()));
}

#[test]
fn field_write_order() {
    // P3: the field writes PRECEDE moveTabAfter (closingGlance
    // FIRST, then _animating — the JS source order; both true).
    let order = RefCell::new(Vec::new());
    run_agc(&order, false, false, 3, 55, 66, 77, 88, "new-id", 99);
    let legs = order.borrow();
    assert_eq!(legs[0], "writeClosingGlance:true");
    assert_eq!(legs[1], "writeAnimating:true");
    assert_eq!(legs[2], "moveTabAfter:55:66");
}

#[test]
fn delegation_handles_flow() {
    // P3: the handles flow into the delegations — sidebar_buttons
    // 88 → animateSidebarButtons; container 77 →
    // animateParentBackgroundClose; set_new_id + on_tab_close →
    // executeClosingAnimation (the B227-sibling + B225 delegation
    // seams).
    let order = RefCell::new(Vec::new());
    run_agc(&order, false, false, 3, 55, 66, 77, 88, "new-id", 99);
    let legs = order.borrow();
    assert_eq!(legs[4], "animateSidebarButtons:88");
    assert_eq!(legs[5], "animateParentBackgroundClose:77");
    assert_eq!(legs[6], "executeClosingAnimation:new-id:false");
}

#[test]
fn literal_leg_counts() {
    // The counts: the guard 0; the branch 4; the full path 7 (the
    // three answer shapes).
    let guard = RefCell::new(Vec::new());
    run_agc(&guard, true, false, 5, 1, 2, 3, 4, "id", 5);
    assert_eq!(guard.borrow().len(), 0);
    let branch = RefCell::new(Vec::new());
    run_agc(&branch, false, true, 1, 1, 2, 3, 4, "id", 5);
    assert_eq!(branch.borrow().len(), 4);
    let full = RefCell::new(Vec::new());
    run_agc(&full, false, false, 2, 1, 2, 3, 4, "id", 5);
    assert_eq!(full.borrow().len(), 7);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard ALWAYS 0 + None; the branch
    // ALWAYS 4 + None; the full path ALWAYS 7 + Some (no drift).
    for i in 0..1000u64 {
        let guard = RefCell::new(Vec::new());
        let gr = run_agc(&guard, true, true, 1, i, i + 1, i + 2, i + 3, "id", i + 4);
        assert_eq!(gr, None, "iteration {i}");
        assert_eq!(guard.borrow().len(), 0, "iteration {i}");
        let branch = RefCell::new(Vec::new());
        let br = run_agc(&branch, false, true, 1, i, i + 1, i + 2, i + 3, "id", i + 4);
        assert_eq!(br, None, "iteration {i}");
        assert_eq!(branch.borrow().len(), 4, "iteration {i}");
        let full = RefCell::new(Vec::new());
        let fr = run_agc(&full, false, false, 2, i, i + 1, i + 2, i + 3, "id", i + 4);
        assert_eq!(fr, Some(i + 4), "iteration {i}");
        assert_eq!(full.borrow().len(), 7, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    let result = run_agc(
        &order,
        false,
        false,
        3,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        "max-id",
        u64::MAX,
    );
    assert_eq!(result, Some(u64::MAX));
    let legs = order.borrow();
    assert_eq!(legs[2], format!("moveTabAfter:{}:{}", u64::MAX, u64::MAX));
    assert_eq!(legs[6], format!("executeClosingAnimation:max-id:false"));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_agc(&zero, false, false, 2, 0, 0, 0, 0, "id", 0);
    assert_eq!(zero.borrow().len(), 7);
}

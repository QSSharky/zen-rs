// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#resetGlanceStates(closeCurrentTab,
// closeParentTab, parentHasBrowser, browserContainer)` —
// `src/zen/glance/ZenGlanceManager.mjs:1563` (Q1274 — size 29 —
// PRIVATE): the SHORT-CIRCUIT guard 1 (parentHasBrowser &&
// !hasAttribute «split-view») + the inner closeParentTab
// classList-remove + the unconditional zenModeActive + the
// closeParent && parentHasBrowser docShell + the closeCurrentTab
// THREE-write block + the !visuallySelected && closeParentTab write
// + the final «zen-glance-selected» removal — 2/6/8/10 legs.
// Citation: ZenGlanceManager.mjs:1563 — the queue row Q1274 (own
// line, exact, no range). Pins from probe b230_probe.js P2 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::reset_glance_states;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_rgs(
    order: &RefCell<Vec<String>>,
    close_current: bool,
    close_parent: bool,
    parent_has_browser: bool,
    has_split_attr: bool,
    visually_selected: bool,
) {
    reset_glance_states(
        close_current,
        close_parent,
        parent_has_browser,
        visually_selected,
        55, // browserContainer handle.
        66, // parentTab handle.
        77, // parentBrowser handle.
        88, // currentBrowser handle.
        99, // overlay handle.
        11, // currentTab handle.
        |tab, attr| {
            order
                .borrow_mut()
                .push(format!("hasAttribute:{tab}:{attr}:{has_split_attr}"));
            has_split_attr
        },
        |el, cls| {
            order
                .borrow_mut()
                .push(format!("classListRemove:{el}:{cls}"))
        },
        |browser, active| {
            order
                .borrow_mut()
                .push(format!("setZenModeActive:{browser}:{active}"));
        },
        |browser, active| {
            order
                .borrow_mut()
                .push(format!("setDocShellActive:{browser}:{active}"));
        },
        |tab, selected| {
            order
                .borrow_mut()
                .push(format!("setSelected:{tab}:{selected}"))
        },
        |tab, selected| {
            order
                .borrow_mut()
                .push(format!("setVisuallySelected:{tab}:{selected}"));
        },
        |browser, attr| {
            order
                .borrow_mut()
                .push(format!("removeAttribute:{browser}:{attr}"));
        },
    );
}

#[test]
fn unit_reference_minimum() {
    // P2: the MINIMUM path (all guards false) — 2 legs (the probe
    // P2 min witness).
    let order = RefCell::new(Vec::new());
    run_rgs(&order, false, false, false, false, true);
    assert_eq!(
        *order.borrow(),
        vec![
            "setZenModeActive:88:false",
            "removeAttribute:88:zen-glance-selected"
        ]
    );
}

#[test]
fn order_exact_sequence_full() {
    // P2: the FULL path — 10 legs in the EXACT JS order (the probe
    // P2 full witness).
    let order = RefCell::new(Vec::new());
    run_rgs(&order, true, true, true, false, false);
    assert_eq!(
        *order.borrow(),
        vec![
            "hasAttribute:66:split-view:false",
            "classListRemove:55:deck-selected",
            "setZenModeActive:77:false",
            "setZenModeActive:88:false",
            "setDocShellActive:77:false",
            "setDocShellActive:88:false",
            "classListRemove:99:deck-selected",
            "setSelected:11:false",
            "setVisuallySelected:66:false",
            "removeAttribute:88:zen-glance-selected",
        ]
    );
}

#[test]
fn guard_split_view_attr() {
    // P2: the split-view attr PRESENT → guard 1 body SKIPPED (the
    // attr leg still runs) — 8 legs (the probe P2 split witness).
    let order = RefCell::new(Vec::new());
    run_rgs(&order, true, true, true, true, false);
    let legs = order.borrow();
    assert_eq!(legs.len(), 8);
    assert_eq!(legs[0], "hasAttribute:66:split-view:true");
    assert!(!legs.iter().any(|l| l == "classListRemove:55:deck-selected"));
    assert!(!legs.iter().any(|l| l == "setZenModeActive:77:false"));
}

#[test]
fn guard_no_parent_browser() {
    // P2: parentHasBrowser=false → guard 1 short-circuits (NO
    // hasAttribute leg) — 6 legs (the probe P2 noParent witness).
    let order = RefCell::new(Vec::new());
    run_rgs(&order, true, true, false, false, false);
    let legs = order.borrow();
    assert_eq!(legs.len(), 6);
    assert!(!legs.iter().any(|l| l.starts_with("hasAttribute")));
    assert!(!legs.iter().any(|l| l == "setDocShellActive:77:false"));
}

#[test]
fn short_circuit_attr_leg() {
    // P2: the attr leg runs ONLY when parentHasBrowser (the
    // SHORT-CIRCUIT && — the probe P2 noParent witness).
    let no_parent = RefCell::new(Vec::new());
    run_rgs(&no_parent, false, false, false, false, true);
    assert!(!no_parent
        .borrow()
        .iter()
        .any(|l| l.starts_with("hasAttribute")));
    let with_parent = RefCell::new(Vec::new());
    run_rgs(&with_parent, false, false, true, false, true);
    assert!(with_parent
        .borrow()
        .iter()
        .any(|l| l == "hasAttribute:66:split-view:false"));
}

#[test]
fn guard_conjunctions() {
    // P2: the conjunction corners — closeParent WITHOUT
    // parentHasBrowser → NO docShell parent; visuallySelected=true
    // → NO setVisuallySelected (the probe P2 min/full witnesses).
    let order = RefCell::new(Vec::new());
    run_rgs(&order, false, true, false, false, false);
    let legs = order.borrow();
    assert!(!legs.iter().any(|l| l == "setDocShellActive:77:false"));
    // visuallySelected=true → the write SKIPPED (the && conjunct).
    let sel = RefCell::new(Vec::new());
    run_rgs(&sel, false, true, false, false, true);
    assert!(!sel
        .borrow()
        .iter()
        .any(|l| l.starts_with("setVisuallySelected")));
}

#[test]
fn verbatim_literals() {
    // P2: «split-view» / «deck-selected» ×2 / «zen-glance-selected»
    // — the VERBATIM literals (the port-owned; the probe P2
    // witnesses).
    let order = RefCell::new(Vec::new());
    run_rgs(&order, true, true, true, false, false);
    let legs = order.borrow();
    assert!(legs[0].contains(":split-view:"));
    assert_eq!(legs[1], "classListRemove:55:deck-selected");
    assert_eq!(legs[6], "classListRemove:99:deck-selected");
    assert_eq!(legs[9], "removeAttribute:88:zen-glance-selected");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the full path ALWAYS 10; the min ALWAYS 2;
    // the split-view ALWAYS 8 (no drift).
    for i in 0..1000u64 {
        let full = RefCell::new(Vec::new());
        run_rgs(&full, true, true, true, false, false);
        assert_eq!(full.borrow().len(), 10, "iteration {i}");
        let min = RefCell::new(Vec::new());
        run_rgs(&min, false, false, false, i % 2 == 0, true);
        assert_eq!(min.borrow().len(), 2, "iteration {i}");
        let split = RefCell::new(Vec::new());
        run_rgs(&split, true, true, true, true, false);
        assert_eq!(split.borrow().len(), 8, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    reset_glance_states(
        true,
        true,
        true,
        false,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        |tab, attr| {
            order.borrow_mut().push(format!("ha:{tab}:{attr}"));
            false
        },
        |el, cls| order.borrow_mut().push(format!("cr:{el}:{cls}")),
        |b, a| order.borrow_mut().push(format!("zm:{b}:{a}")),
        |b, a| order.borrow_mut().push(format!("ds:{b}:{a}")),
        |t, s| order.borrow_mut().push(format!("sel:{t}:{s}")),
        |t, s| order.borrow_mut().push(format!("vs:{t}:{s}")),
        |b, a| order.borrow_mut().push(format!("rm:{b}:{a}")),
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 10);
    assert_eq!(legs[1], format!("cr:{}:deck-selected", u64::MAX));
    assert_eq!(legs[9], format!("rm:{}:zen-glance-selected", u64::MAX));
}

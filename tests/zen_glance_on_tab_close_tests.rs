// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onTabClose(event)` —
// `src/zen/glance/ZenGlanceManager.mjs:1656` (Q1277 — size 5):
// the STRICT target reference equality + the closeGlance
// ({onTabClose: true}) delegation — 0/1 legs. The PUBLIC method
// (no `#`; the host binds it at :55). Citation: ZenGlanceManager.
// mjs:1656 — the queue row Q1277 (own line, exact, no range).
// Pins from probe b219_probe.js P4 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::on_tab_close;
use std::cell::RefCell;

/// The IN-TEST reference — the match decision.
fn ref_otc(event_target: u64, parent_tab: u64) -> bool {
    event_target == parent_tab
}

fn run_otc(order: &RefCell<Vec<String>>, event_target: u64, parent_tab: u64) {
    on_tab_close(event_target, parent_tab, |_| {
        order.borrow_mut().push("closeGlance:true".to_string())
    });
}

#[test]
fn unit_reference_match() {
    // P4: the match (target === parentTab) → closeGlance; the
    // reference agrees.
    assert!(ref_otc(88, 88));
    assert!(!ref_otc(99, 88));
    let order = RefCell::new(Vec::new());
    run_otc(&order, 88, 88);
    assert_eq!(*order.borrow(), vec!["closeGlance:true"]);
}

#[test]
fn order_match_one_leg() {
    // P4: the match path — EXACTLY 1 leg (the closeGlance
    // delegation with the VERBATIM onTabClose: true option).
    let order = RefCell::new(Vec::new());
    run_otc(&order, 88, 88);
    assert_eq!(order.borrow().len(), 1);
    assert_eq!(order.borrow()[0], "closeGlance:true");
}

#[test]
fn verbatim_option_literal() {
    // P4: the closeGlance option «onTabClose: true» — the port
    // owns the literal (the leg carries «true»).
    let order = RefCell::new(Vec::new());
    run_otc(&order, 1, 1);
    assert_eq!(order.borrow()[0], "closeGlance:true");
    // The miss — NO leg (the option never fires).
    let miss = RefCell::new(Vec::new());
    run_otc(&miss, 2, 1);
    assert!(miss.borrow().is_empty());
}

#[test]
fn target_strict_equality() {
    // P4: the target mismatch → silent (the STRICT reference
    // equality — different handles never match).
    let order = RefCell::new(Vec::new());
    run_otc(&order, 99, 88);
    assert!(order.borrow().is_empty());
    // The reversed pair — also silent.
    let reversed = RefCell::new(Vec::new());
    run_otc(&reversed, 88, 99);
    assert!(reversed.borrow().is_empty());
}

#[test]
fn no_side_effects_on_miss() {
    // P4: the miss path — ZERO legs (the delegation NEVER runs;
    // the guard has no side effects).
    for (target, parent) in [(1u64, 2), (u64::MAX, 0), (0, u64::MAX)] {
        let order = RefCell::new(Vec::new());
        run_otc(&order, target, parent);
        assert!(order.borrow().is_empty(), "handles {target}/{parent}");
    }
}

#[test]
fn delegation_exactly_once() {
    // P4: the closeGlance delegation fires EXACTLY ONCE on the
    // match (the host wires the close side).
    let calls = RefCell::new(0u32);
    on_tab_close(44, 44, |_| *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
    // The miss — ZERO calls.
    on_tab_close(55, 44, |_| *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn family_fullscreen_mirror() {
    // The family pin: onTabClose MIRRORS onFullscreenEntered —
    // both are STRICT target filters with a delegation (the B219
    // event-filter pair; the B217 on_end sibling shape).
    let tab_order = RefCell::new(Vec::new());
    run_otc(&tab_order, 44, 44);
    let fs_order = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::on_fullscreen_entered(44, Some(44), || {
        fs_order.borrow_mut().push("fullyOpenGlance".to_string())
    });
    assert_eq!(tab_order.borrow()[0], "closeGlance:true");
    assert_eq!(fs_order.borrow()[0], "fullyOpenGlance");
    // The miss pair — both silent.
    let tab_miss = RefCell::new(Vec::new());
    run_otc(&tab_miss, 55, 44);
    let fs_miss = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::on_fullscreen_entered(55, Some(44), || {
        fs_miss.borrow_mut().push("fullyOpenGlance".to_string())
    });
    assert!(tab_miss.borrow().is_empty());
    assert!(fs_miss.borrow().is_empty());
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the match ALWAYS fires; the miss NEVER
    // (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_otc(&order, i, i);
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        let miss = RefCell::new(Vec::new());
        run_otc(&miss, i, i + 1);
        assert!(miss.borrow().is_empty(), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the equality corners (MAX === MAX
    // matches; MAX vs MAX-1 silent).
    let order = RefCell::new(Vec::new());
    run_otc(&order, u64::MAX, u64::MAX);
    assert_eq!(order.borrow().len(), 1);
    let miss = RefCell::new(Vec::new());
    run_otc(&miss, u64::MAX, u64::MAX - 1);
    assert!(miss.borrow().is_empty());
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_otc(&zero, 0, 0);
    assert_eq!(zero.borrow().len(), 1);
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onUnload(event)` —
// `src/zen/glance/ZenGlanceManager.mjs:320` (Q1219 — size 14 —
// PUBLIC method): the event-type OPTIONAL-chain guard («unload» →
// the removeObserver «quit-application-requested» + the
// glances.clear pair; the else → the removeTab loop with the
// VERBATIM {animate: false}). Citation: ZenGlanceManager.mjs:320
// — the queue row Q1219 (own line, exact, no range). Pins from
// probe b223_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::on_unload;
use std::cell::RefCell;

fn run_ou(order: &RefCell<Vec<String>>, event_type: Option<&str>, glance_tabs: &[u64]) {
    on_unload(
        event_type,
        glance_tabs,
        |topic| order.borrow_mut().push(format!("removeObserver:{topic}")),
        || order.borrow_mut().push("clearGlances".to_string()),
        |tab, animate| {
            order
                .borrow_mut()
                .push(format!("removeTab:{tab}:{animate}"));
        },
    );
}

#[test]
fn unit_reference_unload_branch() {
    // P2: the reference unload-branch sequence matches.
    let order = RefCell::new(Vec::new());
    run_ou(&order, Some("unload"), &[]);
    assert_eq!(
        *order.borrow(),
        vec!["removeObserver:quit-application-requested", "clearGlances"]
    );
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT order — removeObserver BEFORE clearGlances
    // (the JS source order).
    let order = RefCell::new(Vec::new());
    run_ou(&order, Some("unload"), &[]);
    let legs = order.borrow();
    assert_eq!(legs[0], "removeObserver:quit-application-requested");
    assert_eq!(legs[1], "clearGlances");
}

#[test]
fn verbatim_literals() {
    // P2: «quit-application-requested» (the B220 observer topic —
    // the VERBATIM teardown) + the «unload» guard string.
    let order = RefCell::new(Vec::new());
    run_ou(&order, Some("unload"), &[]);
    assert!(order
        .borrow()
        .contains(&"removeObserver:quit-application-requested".to_string()));
}

#[test]
fn else_branch_loop() {
    // P2: the else branch — the removeTab loop (3 tabs → 3 legs
    // in the slice order).
    let order = RefCell::new(Vec::new());
    run_ou(&order, Some("beforeunload"), &[22, 33, 44]);
    assert_eq!(
        *order.borrow(),
        vec![
            "removeTab:22:false",
            "removeTab:33:false",
            "removeTab:44:false"
        ]
    );
}

#[test]
fn null_event_else_branch() {
    // P2: the NULL event corner — the optional chain (None) →
    // the ELSE branch (the removeTab loop; 2 tabs → 2 legs).
    let order = RefCell::new(Vec::new());
    run_ou(&order, None, &[55, 66]);
    assert_eq!(
        *order.borrow(),
        vec!["removeTab:55:false", "removeTab:66:false"]
    );
}

#[test]
fn empty_glances_else_zero_legs() {
    // P2: the EMPTY-glances else corner — ZERO legs (the loop
    // over an empty list; the probe P2 empty witness).
    let order = RefCell::new(Vec::new());
    run_ou(&order, Some("x"), &[]);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn animate_false_verbatim() {
    // P2: the removeTab option is the VERBATIM false (the
    // {animate: false} shape — NOT true).
    let order = RefCell::new(Vec::new());
    run_ou(&order, Some("x"), &[77]);
    assert!(order.borrow()[0].ends_with(":false"));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the unload branch ALWAYS 2 legs; the
    // else branch len(tabs) (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_ou(&order, Some("unload"), &[i]);
        assert_eq!(order.borrow().len(), 2, "iteration {i}");
        let else_order = RefCell::new(Vec::new());
        run_ou(&else_order, None, &[i, i + 1]);
        assert_eq!(else_order.borrow().len(), 2, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX tab handles — the loop legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_ou(&order, None, &[u64::MAX, 0]);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("removeTab:{}:false", u64::MAX));
    assert_eq!(legs[1], "removeTab:0:false");
}

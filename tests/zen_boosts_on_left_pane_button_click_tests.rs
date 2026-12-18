// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onLeftPaneButtonClick()` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:498` (Q0444 — size 5, SYNC):
// the flip toggle port-side; the setAttribute VALUE = the NEW state (the
// assignment precedes the read); the «flipped» literal VERBATIM; the
// updatePaneButtonStyle leg LAST + unconditional; the written-state return.
// Pins from probe b255_probe.js L1–L6 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_left_pane_button_click;
use std::cell::RefCell;

fn run(is_pane_flipped: bool, order: &RefCell<Vec<String>>) -> bool {
    on_left_pane_button_click(
        is_pane_flipped,
        7,
        |pane, name, value| {
            order
                .borrow_mut()
                .push(format!("set:{pane}:{name}:{value}"));
        },
        || order.borrow_mut().push("style".to_string()),
    )
}

#[test]
fn unit_toggle_true_to_false() {
    // L1: the toggle true→false + the written-state return.
    let order = RefCell::new(Vec::<String>::new());
    let got = run(true, &order);
    assert!(!got);
    assert_eq!(
        *order.borrow(),
        vec!["set:7:flipped:false".to_string(), "style".to_string()]
    );
}

#[test]
fn unit_toggle_false_to_true() {
    // L2: the toggle false→true + the written-state return.
    let order = RefCell::new(Vec::<String>::new());
    let got = run(false, &order);
    assert!(got);
    assert_eq!(
        *order.borrow(),
        vec!["set:7:flipped:true".to_string(), "style".to_string()]
    );
}

#[test]
fn unit_set_attribute_receives_new_state() {
    // L3: the setAttribute VALUE is the NEW state — not the old (the
    // assignment precedes the read — the order witness).
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    assert_eq!(order.borrow()[0], "set:7:flipped:false");
}

#[test]
fn unit_attribute_literal_verbatim() {
    // L3b: the attribute name «flipped» VERBATIM port-side — the exact
    // bytes.
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert!(order.borrow()[0].contains(":flipped:"));
}

#[test]
fn unit_update_style_last_unconditional() {
    // L4: the updatePaneButtonStyle leg runs LAST and UNCONDITIONALLY (no
    // guard in this handler).
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    assert_eq!(order.borrow().last().unwrap(), "style");
}

#[test]
fn unit_exactly_two_legs() {
    // L5: exactly TWO legs — no other operations (the counter witness).
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn unit_purity_1000_state_matrix() {
    // Purity x1000: the toggle + the leg sequence match the independent
    // reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let start = i % 2 == 0;
        let order = RefCell::new(Vec::<String>::new());
        let got = run(start, &order);
        let next = !start;
        assert_eq!(got, next, "case {i}");
        assert_eq!(
            *order.borrow(),
            vec![format!("set:7:flipped:{next}"), "style".to_string()],
            "case {i}"
        );
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onMouseUp(event)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:789` (Q0486 — size 8, SYNC): the
// MIRROR guard of Q0485 (=== 2, silent); the TWO field writes in source
// order (isMouseDown false → wasDragging false). Pins from probe
// b258_probe.js M4–M5/M14 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::boosts::on_mouse_up;
use std::cell::RefCell;

fn run(button: u16, order: &RefCell<Vec<String>>) {
    on_mouse_up(
        button,
        |down| order.borrow_mut().push(format!("isMouseDown:{down}")),
        |dragging| order.borrow_mut().push(format!("wasDragging:{dragging}")),
    );
}

#[test]
fn unit_right_button_guard_silent() {
    // M4: the RIGHT-button guard (button === 2) — SILENT, no writes.
    let order = RefCell::new(Vec::<String>::new());
    run(2, &order);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_happy_order_two_writes() {
    // M5: the TWO field writes in source order — isMouseDown FIRST.
    let order = RefCell::new(Vec::<String>::new());
    run(0, &order);
    assert_eq!(
        *order.borrow(),
        vec![
            "isMouseDown:false".to_string(),
            "wasDragging:false".to_string(),
        ]
    );
}

#[test]
fn unit_is_mouse_down_false_literal() {
    // M5b: the isMouseDown write carries FALSE (the mirror of the Q0485
    // true literal).
    let order = RefCell::new(Vec::<String>::new());
    run(0, &order);
    assert_eq!(order.borrow()[0], "isMouseDown:false");
}

#[test]
fn unit_was_dragging_false_literal() {
    // M5c: the wasDragging write carries FALSE — the drag-end reset.
    let order = RefCell::new(Vec::<String>::new());
    run(0, &order);
    assert_eq!(order.borrow()[1], "wasDragging:false");
}

#[test]
fn unit_button_one_proceeds() {
    // M4b: only the RIGHT button (2) guards — button 1 proceeds.
    let order = RefCell::new(Vec::<String>::new());
    run(1, &order);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn unit_two_legs_exactly() {
    // M5d: exactly TWO legs on the happy path (no fabricated legs).
    let order = RefCell::new(Vec::<String>::new());
    run(0, &order);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn purity_1000_button_matrix() {
    // Purity x1000: the guard matrix + the legs match the independent
    // reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let button = (i % 3) as u16;
        let order = RefCell::new(Vec::<String>::new());
        run(button, &order);
        if button == 2 {
            assert!(order.borrow().is_empty(), "case {i}");
        } else {
            assert_eq!(
                *order.borrow(),
                vec![
                    "isMouseDown:false".to_string(),
                    "wasDragging:false".to_string(),
                ],
                "case {i}"
            );
        }
    }
}

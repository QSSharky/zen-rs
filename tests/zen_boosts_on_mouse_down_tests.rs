// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onMouseDown(event)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:774` (Q0485 — size 9, SYNC): the
// RIGHT-button guard (=== 2, silent); the THREE field writes in source
// order (position pair → isMouseDown true → dragTarget). Pins from
// probe b258_probe.js M1–M3/M14 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_mouse_down;
use std::cell::RefCell;

fn run(button: u16, client_x: f64, client_y: f64, target_id: &str, order: &RefCell<Vec<String>>) {
    on_mouse_down(
        button,
        client_x,
        client_y,
        target_id,
        |x, y| order.borrow_mut().push(format!("pos:{x}:{y}")),
        |down| order.borrow_mut().push(format!("isMouseDown:{down}")),
        |target| order.borrow_mut().push(format!("dragTarget:{target}")),
    );
}

#[test]
fn unit_right_button_guard_silent() {
    // M1: the RIGHT-button guard (button === 2) — SILENT, no writes.
    let order = RefCell::new(Vec::<String>::new());
    run(2, 10.0, 20.0, "tgt", &order);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_happy_order_three_writes() {
    // M2: the THREE field writes in source order.
    let order = RefCell::new(Vec::<String>::new());
    run(0, 10.0, 20.0, "zen-boost-dot", &order);
    assert_eq!(
        *order.borrow(),
        vec![
            "pos:10:20".to_string(),
            "isMouseDown:true".to_string(),
            "dragTarget:zen-boost-dot".to_string(),
        ]
    );
}

#[test]
fn unit_position_pair_including_negatives() {
    // M3: the position pair receives (clientX, clientY) — negatives
    // included (the f64 carrier).
    let order = RefCell::new(Vec::<String>::new());
    run(0, -5.5, 7.25, "t", &order);
    assert_eq!(order.borrow()[0], "pos:-5.5:7.25");
}

#[test]
fn unit_drag_target_verbatim_flow() {
    // M4: the dragTarget = the target id VERBATIM flow.
    let order = RefCell::new(Vec::<String>::new());
    run(0, 1.0, 2.0, "zen-boost-color-picker-dot-secondary", &order);
    assert_eq!(
        order.borrow()[2],
        "dragTarget:zen-boost-color-picker-dot-secondary"
    );
}

#[test]
fn unit_button_one_proceeds() {
    // M1b: only the RIGHT button (2) guards — button 1 proceeds.
    let order = RefCell::new(Vec::<String>::new());
    run(1, 3.0, 4.0, "t", &order);
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn unit_is_mouse_down_true_literal() {
    // M2b: the isMouseDown write carries TRUE (the bool literal).
    let order = RefCell::new(Vec::<String>::new());
    run(0, 0.0, 0.0, "t", &order);
    assert_eq!(order.borrow()[1], "isMouseDown:true");
}

#[test]
fn purity_1000_button_matrix() {
    // Purity x1000: the guard matrix + the legs match the independent
    // reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let button = (i % 3) as u16;
        let cx = (i % 7) as f64;
        let cy = (i % 5) as f64;
        let order = RefCell::new(Vec::<String>::new());
        run(button, cx, cy, "tgt", &order);
        if button == 2 {
            assert!(order.borrow().is_empty(), "case {i}");
        } else {
            assert_eq!(
                *order.borrow(),
                vec![
                    format!("pos:{cx}:{cy}"),
                    "isMouseDown:true".to_string(),
                    "dragTarget:tgt".to_string(),
                ],
                "case {i}"
            );
        }
    }
}

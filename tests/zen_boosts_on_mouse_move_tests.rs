// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onMouseMove(event)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:747` (Q0484 — size 21, SYNC): the
// minDragDistance=4 constant + the STRICT > boundary; the sqrt distance
// formula; the FOUR legs in order; the dragTarget / target.id branches.
// Pins from probe b258_probe.js M6–M14 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_mouse_move;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run(
    client_x: f64,
    client_y: f64,
    md_x: f64,
    md_y: f64,
    is_down: bool,
    drag_target: &str,
    target_id: &str,
    order: &RefCell<Vec<String>>,
) {
    on_mouse_move(
        client_x,
        client_y,
        md_x,
        md_y,
        is_down,
        drag_target,
        target_id,
        |dragging| order.borrow_mut().push(format!("wasDragging:{dragging}")),
        || order.borrow_mut().push("preventDefault".to_string()),
        |made| order.borrow_mut().push(format!("changeMade:{made}")),
        || order.borrow_mut().push("updateVisuals".to_string()),
        |x, y| order.borrow_mut().push(format!("secondaryDot:{x}:{y}")),
        |x, y, flag| order.borrow_mut().push(format!("dot:{x}:{y}:{flag}")),
    );
}

#[test]
fn unit_guard_not_mouse_down() {
    // M6: the isMouseDown=false guard leg — SILENT.
    let order = RefCell::new(Vec::<String>::new());
    run(10.0, 10.0, 0.0, 0.0, false, "tgt", "other", &order);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_guard_short_distance() {
    // M7: the distance guard — dist 1.41 <= 4 → SILENT.
    let order = RefCell::new(Vec::<String>::new());
    run(1.0, 1.0, 0.0, 0.0, true, "tgt", "other", &order);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_guard_boundary_eq4_silent() {
    // M8: the STRICT > boundary — dist == 4 (client (4,0), md (0,0)) →
    // NOT > 4 → SILENT.
    let order = RefCell::new(Vec::<String>::new());
    run(4.0, 0.0, 0.0, 0.0, true, "tgt", "other", &order);
    assert!(order.borrow().is_empty());
    // the witness on the other side: dist 5 → proceeds.
    let order = RefCell::new(Vec::<String>::new());
    run(3.0, 4.0, 0.0, 0.0, true, "tgt", "other", &order);
    assert!(!order.borrow().is_empty());
}

#[test]
fn unit_happy_order_four_legs() {
    // M9: the FOUR legs in order — wasDragging → preventDefault →
    // changeMade → updateVisuals.
    let order = RefCell::new(Vec::<String>::new());
    run(30.0, 40.0, 0.0, 0.0, true, "tgt", "other", &order);
    let legs = order.borrow();
    assert_eq!(legs[0], "wasDragging:true");
    assert_eq!(legs[1], "preventDefault");
    assert_eq!(legs[2], "changeMade:true");
    assert_eq!(legs[3], "updateVisuals");
}

#[test]
fn unit_secondary_branch() {
    // M10: the dragTarget == «zen-boost-color-picker-dot-secondary» →
    // setSecondaryDotPos(clientX, clientY); NO dot leg.
    let order = RefCell::new(Vec::<String>::new());
    run(
        30.0,
        40.0,
        0.0,
        0.0,
        true,
        "zen-boost-color-picker-dot-secondary",
        "other",
        &order,
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 5);
    assert_eq!(legs[4], "secondaryDot:30:40");
}

#[test]
fn unit_else_if_branch_and_neither() {
    // M11/M12: the else-if — target.id != «zen-boost-magic-theme» →
    // setDotPos(clientX, clientY, false); the magic-theme id → NEITHER
    // dot leg.
    let order = RefCell::new(Vec::<String>::new());
    run(
        30.0,
        40.0,
        0.0,
        0.0,
        true,
        "zen-boost-color-picker-dot",
        "some-id",
        &order,
    );
    assert_eq!(order.borrow()[4], "dot:30:40:false");
    let order = RefCell::new(Vec::<String>::new());
    run(
        30.0,
        40.0,
        0.0,
        0.0,
        true,
        "zen-boost-color-picker-dot",
        "zen-boost-magic-theme",
        &order,
    );
    assert_eq!(order.borrow().len(), 4);
}

#[test]
fn purity_1000_matrix() {
    // Purity x1000: the guard matrix + the branch legs match the
    // independent reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let cx = (i % 11) as f64;
        let cy = (i % 9) as f64;
        let is_down = i % 2 == 0;
        let drag_target = if i % 5 == 0 {
            "zen-boost-color-picker-dot-secondary"
        } else {
            "other"
        };
        let target_id = if i % 7 == 0 {
            "zen-boost-magic-theme"
        } else {
            "some-id"
        };
        let order = RefCell::new(Vec::<String>::new());
        run(cx, cy, 0.0, 0.0, is_down, drag_target, target_id, &order);
        let dist = (cx * cx + cy * cy).sqrt();
        let legs = order.borrow();
        if !is_down || dist <= 4.0 {
            assert!(legs.is_empty(), "case {i}");
        } else {
            if drag_target == "zen-boost-color-picker-dot-secondary" {
                assert_eq!(legs[4], format!("secondaryDot:{cx}:{cy}"), "case {i}");
                assert_eq!(legs.len(), 5, "case {i}");
            } else if target_id != "zen-boost-magic-theme" {
                assert_eq!(legs[4], format!("dot:{cx}:{cy}:false"), "case {i}");
                assert_eq!(legs.len(), 5, "case {i}");
            } else {
                assert_eq!(legs.len(), 4, "case {i}");
            }
        }
    }
}

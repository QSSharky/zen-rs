// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `initColorPicker()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:711` (Q0482 — size 13, SYNC): the
// FOUR bind legs FIRST (source order); the FOUR registrations with the TWO
// targets kept apart (doc ×2, themePicker ×2); the event literals VERBATIM;
// the written-state handle return. Pins from probe b256_probe.js I1–I6
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::init_color_picker;
use std::cell::RefCell;

fn run(order: &RefCell<Vec<String>>) -> (u64, u64, u64, u64) {
    init_color_picker(
        3,
        9,
        || {
            order.borrow_mut().push("bind:mousemove".to_string());
            11
        },
        || {
            order.borrow_mut().push("bind:mouseup".to_string());
            22
        },
        || {
            order.borrow_mut().push("bind:mousedown".to_string());
            33
        },
        || {
            order.borrow_mut().push("bind:themeclick".to_string());
            44
        },
        |target, ev, handle| {
            order
                .borrow_mut()
                .push(format!("add:{target}:{ev}:{handle}"));
        },
    )
}

#[test]
fn unit_bind_order_before_registrations() {
    // I1: the FOUR bind legs run FIRST in source order (mousemove →
    // mouseup → mousedown → themePickerClick).
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    let legs = order.borrow();
    assert_eq!(
        legs[..4],
        [
            "bind:mousemove",
            "bind:mouseup",
            "bind:mousedown",
            "bind:themeclick"
        ]
    );
}

#[test]
fn unit_registration_targets() {
    // I2: the registrations — mousemove/mouseup on DOC (3), mousedown/click
    // on themePicker (9) — the target witness.
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    let legs = order.borrow();
    assert_eq!(legs[4], "add:3:mousemove:11");
    assert_eq!(legs[5], "add:3:mouseup:22");
    assert_eq!(legs[6], "add:9:mousedown:33");
    assert_eq!(legs[7], "add:9:click:44");
}

#[test]
fn unit_event_literals_verbatim() {
    // I5: the FOUR event literals VERBATIM port-side.
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    let legs = order.borrow();
    let events: Vec<&str> = legs[4..]
        .iter()
        .map(|l| l.split(':').nth(2).expect("event part"))
        .collect();
    assert_eq!(events, vec!["mousemove", "mouseup", "mousedown", "click"]);
}

#[test]
fn unit_written_state_handles() {
    // I3: the written-state return — the four bound handles.
    let order = RefCell::new(Vec::<String>::new());
    let handles = run(&order);
    assert_eq!(handles, (11, 22, 33, 44));
}

#[test]
fn unit_handles_flow_bind_to_registration() {
    // I4: the handles flow from the bind legs into the registrations.
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    let legs = order.borrow();
    assert!(legs[4].ends_with(":11"));
    assert!(legs[7].ends_with(":44"));
}

#[test]
fn unit_eight_legs() {
    // I6: exactly EIGHT legs — four binds + four registrations.
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    assert_eq!(order.borrow().len(), 8);
}

#[test]
fn purity_1000_handle_matrix() {
    // Purity x1000: the order + the targets + the handles match the
    // independent reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let order = RefCell::new(Vec::<String>::new());
        let handles = run(&order);
        assert_eq!(handles, (11, 22, 33, 44), "case {i}");
        let legs = order.borrow();
        assert_eq!(legs.len(), 8, "case {i}");
        assert_eq!(legs[0], "bind:mousemove", "case {i}");
        assert_eq!(legs[7], "add:9:click:44", "case {i}");
    }
}

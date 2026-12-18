// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `uninitColorPicker()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:728` (Q0483 — size 13, SYNC): the
// MIRROR of initColorPicker — the FOUR removals in the init registration
// order; the FOUR null-writes AFTER in a DIFFERENT order (themePickerClick
// first). Pins from probe b256_probe.js U1–U6 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::uninit_color_picker;
use std::cell::RefCell;

fn run(order: &RefCell<Vec<String>>) {
    uninit_color_picker(
        3,
        9,
        11,
        22,
        33,
        44,
        |target, ev, handle| {
            order
                .borrow_mut()
                .push(format!("rm:{target}:{ev}:{handle}"));
        },
        || order.borrow_mut().push("null:themeclick".to_string()),
        || order.borrow_mut().push("null:mousemove".to_string()),
        || order.borrow_mut().push("null:mouseup".to_string()),
        || order.borrow_mut().push("null:mousedown".to_string()),
    );
}

#[test]
fn unit_removal_order_equals_init() {
    // U1: the removal order = the init registration order (doc mousemove,
    // doc mouseup, themePicker mousedown, themePicker click).
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    let legs = order.borrow();
    assert_eq!(
        legs[..4],
        [
            "rm:3:mousemove:11",
            "rm:3:mouseup:22",
            "rm:9:mousedown:33",
            "rm:9:click:44"
        ]
    );
}

#[test]
fn unit_null_order_differs_from_bind() {
    // U2: the null-write order DIFFERS from the bind order —
    // themePickerClick FIRST, then mouseMove/mouseUp/mouseDown.
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    assert_eq!(
        *order.borrow(),
        vec![
            "rm:3:mousemove:11".to_string(),
            "rm:3:mouseup:22".to_string(),
            "rm:9:mousedown:33".to_string(),
            "rm:9:click:44".to_string(),
            "null:themeclick".to_string(),
            "null:mousemove".to_string(),
            "null:mouseup".to_string(),
            "null:mousedown".to_string(),
        ]
    );
}

#[test]
fn unit_eight_legs() {
    // U3: exactly EIGHT legs — four removals + four null-writes.
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    assert_eq!(order.borrow().len(), 8);
}

#[test]
fn unit_handles_flow_params_to_removal() {
    // U4: the handler handles flow from the parameters into the removals.
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    let legs = order.borrow();
    assert!(legs[0].ends_with(":11"));
    assert!(legs[3].ends_with(":44"));
}

#[test]
fn unit_event_literals_verbatim() {
    // U5: the FOUR event literals VERBATIM port-side.
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    let legs = order.borrow();
    let events: Vec<&str> = legs[..4]
        .iter()
        .map(|l| l.split(':').nth(2).expect("event part"))
        .collect();
    assert_eq!(events, vec!["mousemove", "mouseup", "mousedown", "click"]);
}

#[test]
fn unit_targets_kept_apart() {
    // U5b: the TWO targets — doc (3) for mousemove/mouseup, themePicker (9)
    // for mousedown/click (the mirror of the init witness).
    let order = RefCell::new(Vec::<String>::new());
    run(&order);
    let legs = order.borrow();
    assert!(legs[0].starts_with("rm:3:"));
    assert!(legs[1].starts_with("rm:3:"));
    assert!(legs[2].starts_with("rm:9:"));
    assert!(legs[3].starts_with("rm:9:"));
}

#[test]
fn purity_1000_leg_matrix() {
    // Purity x1000: the legs match the independent reference over the
    // spread — stable answers, no drift.
    for i in 0..1000 {
        let order = RefCell::new(Vec::<String>::new());
        run(&order);
        let legs = order.borrow();
        assert_eq!(legs.len(), 8, "case {i}");
        assert_eq!(legs[0], "rm:3:mousemove:11", "case {i}");
        assert_eq!(legs[3], "rm:9:click:44", "case {i}");
        assert_eq!(legs[4], "null:themeclick", "case {i}");
        assert_eq!(legs[7], "null:mousedown", "case {i}");
    }
}

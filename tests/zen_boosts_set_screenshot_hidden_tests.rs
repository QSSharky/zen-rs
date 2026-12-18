// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `setScreenshotHidden(hidden)` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:292` (Q0432 — size 5, SYNC):
// the field write FIRST; the toggle force flag rides as the BOOL; the
// checked attribute — the String() COERCION port-side. Pins from probe
// b257_probe.js S1–S7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::set_screenshot_hidden;
use std::cell::RefCell;

fn run(hidden: bool, order: &RefCell<Vec<String>>) {
    set_screenshot_hidden(
        hidden,
        3,
        9,
        |h| order.borrow_mut().push(format!("field:{h}")),
        |el, attr, force| {
            order
                .borrow_mut()
                .push(format!("toggle:{el}:{attr}:{force}"));
        },
        |el, attr, value| order.borrow_mut().push(format!("set:{el}:{attr}:{value}")),
    );
}

#[test]
fn unit_three_leg_order() {
    // S1: the THREE legs in source order (hidden=true).
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    assert_eq!(
        *order.borrow(),
        vec![
            "field:true".to_string(),
            "toggle:3:screenshot-hidden:true".to_string(),
            "set:9:checked:true".to_string(),
        ]
    );
}

#[test]
fn unit_false_string_coercion() {
    // S2: String(false) → the «false» STRING on the checked attribute.
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert_eq!(order.borrow()[2], "set:9:checked:false");
}

#[test]
fn unit_toggle_literal_verbatim() {
    // S3: the «screenshot-hidden» literal VERBATIM port-side.
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    assert_eq!(
        order.borrow()[1].split(':').nth(2),
        Some("screenshot-hidden")
    );
}

#[test]
fn unit_toggle_bool_force() {
    // S4: the toggle force flag rides as the BOOL (the typed seam —
    // compile-time witness; the leg records its value).
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    assert_eq!(order.borrow()[1], "toggle:3:screenshot-hidden:true");
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert_eq!(order.borrow()[1], "toggle:3:screenshot-hidden:false");
}

#[test]
fn unit_field_write_first() {
    // S5: the field write runs FIRST (both branches).
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    assert_eq!(order.borrow()[0], "field:true");
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert_eq!(order.borrow()[0], "field:false");
}

#[test]
fn unit_checked_literal_verbatim() {
    // S6: the «checked» attribute literal VERBATIM.
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    assert_eq!(order.borrow()[2].split(':').nth(2), Some("checked"));
}

#[test]
fn purity_1000_hidden_matrix() {
    // Purity x1000: the legs match the independent reference over the
    // spread — stable answers, no drift.
    for i in 0..1000 {
        let hidden = i % 2 == 0;
        let order = RefCell::new(Vec::<String>::new());
        run(hidden, &order);
        let h = if hidden { "true" } else { "false" };
        assert_eq!(
            *order.borrow(),
            vec![
                format!("field:{h}"),
                format!("toggle:3:screenshot-hidden:{h}"),
                format!("set:9:checked:{h}"),
            ],
            "case {i}"
        );
    }
}

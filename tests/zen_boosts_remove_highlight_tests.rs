// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `removeHighlight()` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:296` (Q0585 — size 8,
// SYNC): the FIVE legs (query-container → display-none → innerHTML-
// clear → query-shadow → display-none); the TWO ids VERBATIM; the
// display «none» ×2; the empty-string innerHTML clear. Pins from probe
// b257_probe.js H1–H6 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::remove_highlight;
use std::cell::RefCell;

fn run(container_handle: u64, shadow_handle: u64, order: &RefCell<Vec<String>>) {
    remove_highlight(
        |id| {
            order.borrow_mut().push(format!("get:{id}"));
            if id == "highlight-container" {
                container_handle
            } else {
                shadow_handle
            }
        },
        |handle, display| {
            order
                .borrow_mut()
                .push(format!("display:{handle}:{display}"))
        },
        |handle, html| order.borrow_mut().push(format!("inner:{handle}:{html}")),
    );
}

#[test]
fn unit_five_leg_order() {
    // H1: exactly FIVE legs in source order.
    let order = RefCell::new(Vec::<String>::new());
    run(1, 2, &order);
    assert_eq!(
        *order.borrow(),
        vec![
            "get:highlight-container".to_string(),
            "display:1:none".to_string(),
            "inner:1:".to_string(),
            "get:highlight-shadow".to_string(),
            "display:2:none".to_string(),
        ]
    );
}

#[test]
fn unit_container_id_verbatim() {
    // H2: the container id «highlight-container» VERBATIM (FIRST leg).
    let order = RefCell::new(Vec::<String>::new());
    run(1, 2, &order);
    assert_eq!(order.borrow()[0], "get:highlight-container");
}

#[test]
fn unit_shadow_id_verbatim() {
    // H3: the shadow id «highlight-shadow» VERBATIM (the FOURTH leg —
    // after the container trio).
    let order = RefCell::new(Vec::<String>::new());
    run(1, 2, &order);
    assert_eq!(order.borrow()[3], "get:highlight-shadow");
}

#[test]
fn unit_display_none_verbatim_x2() {
    // H4: the display «none» literal VERBATIM ×2 (the hide_hover_div
    // sibling literal) — each on ITS OWN queried handle.
    let order = RefCell::new(Vec::<String>::new());
    run(1, 2, &order);
    let legs = order.borrow();
    assert_eq!(legs[1], "display:1:none");
    assert_eq!(legs[4], "display:2:none");
}

#[test]
fn unit_inner_html_empty_clear() {
    // H5: the innerHTML clear = the EMPTY STRING (String::new()) on the
    // CONTAINER handle.
    let order = RefCell::new(Vec::<String>::new());
    run(1, 2, &order);
    assert_eq!(order.borrow()[2], "inner:1:");
}

#[test]
fn unit_two_queries_only() {
    // H6: exactly TWO get-legs (the queries) — no extra legs.
    let order = RefCell::new(Vec::<String>::new());
    run(1, 2, &order);
    let gets = order
        .borrow()
        .iter()
        .filter(|l| l.starts_with("get:"))
        .count();
    assert_eq!(gets, 2);
}

#[test]
fn purity_1000_handle_matrix() {
    // Purity x1000: the legs match the independent reference over the
    // spread — stable answers, no drift.
    for i in 0..1000 {
        let container_handle = if i % 2 == 0 { 11 } else { 22 };
        let shadow_handle = if i % 3 == 0 { 33 } else { 44 };
        let order = RefCell::new(Vec::<String>::new());
        run(container_handle, shadow_handle, &order);
        assert_eq!(
            *order.borrow(),
            vec![
                "get:highlight-container".to_string(),
                format!("display:{container_handle}:none"),
                format!("inner:{container_handle}:"),
                "get:highlight-shadow".to_string(),
                format!("display:{shadow_handle}:none"),
            ],
            "case {i}"
        );
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updateDrag()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:890`
// (Q1758 — size 12): the scrolled/travel arithmetic (the
// left-to-right sum order), the card translate (the «px 0»
// VERBATIM template suffix), the centerX + the STRICT > filter
// count (equality does NOT count), the guard + the drop-index
// write + the shift order. Citation: ZenLibrarySpacesSection.mjs:
// 890 — the queue row Q1758 (own line, exact, no range). Pins
// from probe b215_probe.js P4 (Node v24 host-language
// reimplementation; NOT original-code runs). The formatting
// corners (the JS numeric toString vs the Rust Display):
// -0.0 → Rust «-0» (JS «0»); Infinity → Rust «inf» (JS
// «Infinity»); NaN → both «NaN» — quirk documented in FINDINGS,
// NOT fixed (the port pins the Rust behaviour).
use rewritten_rust::zen::library::update_drag;
use std::cell::RefCell;

/// The IN-TEST reference — the arithmetic + the STRICT > count.
fn ref_drag(
    scroll_left: f64,
    drag_start_scroll: f64,
    last_pointer_x: f64,
    drag_start_x: f64,
    drag_center_x: f64,
    slot_centers: &[f64],
) -> (f64, usize) {
    let scrolled = scroll_left - drag_start_scroll;
    let travel = last_pointer_x - drag_start_x + scrolled;
    let center_x = drag_center_x + travel;
    let index = slot_centers
        .iter()
        .filter(|&&center| center_x > center)
        .count();
    (travel, index)
}

fn run_drag(
    order: &RefCell<Vec<String>>,
    cards: &[u64],
    scroll_left: f64,
    drag_start_scroll: f64,
    last_pointer_x: f64,
    drag_start_x: f64,
    drag_index: usize,
    drag_center_x: f64,
    slot_centers: &[f64],
    drop_index: usize,
) -> usize {
    let dropped = RefCell::new(usize::MAX);
    update_drag(
        cards,
        scroll_left,
        drag_start_scroll,
        last_pointer_x,
        drag_start_x,
        drag_index,
        drag_center_x,
        slot_centers,
        drop_index,
        |card, value| order.borrow_mut().push(format!("translate:{card}:{value}")),
        |index| {
            *dropped.borrow_mut() = index;
            order.borrow_mut().push(format!("setDrop:{index}"))
        },
        |cards_slice| order.borrow_mut().push(format!("shift:{cards_slice:?}")),
    );
    let value = *dropped.borrow();
    value
}

#[test]
fn unit_arithmetic_reference() {
    // P4: the normal case — scrolled = 100-40 = 60; travel =
    // 200-180+60 = 80; centerX = 500+80 = 580 → > 485/487/550 →
    // index 3; 3 != 0 → the guard fires (setDrop THEN shift).
    let order = RefCell::new(Vec::new());
    let dropped = run_drag(
        &order,
        &[5, 6, 7],
        100.0,
        40.0,
        200.0,
        180.0,
        1,
        500.0,
        &[485.0, 487.0, 550.0],
        0,
    );
    let (travel, index) = ref_drag(100.0, 40.0, 200.0, 180.0, 500.0, &[485.0, 487.0, 550.0]);
    assert_eq!(travel, 80.0);
    assert_eq!(index, 3);
    assert_eq!(dropped, 3);
    assert_eq!(
        *order.borrow(),
        vec![
            format!("translate:6:{}px 0", travel),
            "setDrop:3".to_string(),
            "shift:[5, 6, 7]".to_string(),
        ]
    );
}

#[test]
fn unit_translate_suffix_verbatim() {
    // P4: the «px 0» VERBATIM template suffix + the sum order —
    // (10-3)+0.5 = 7.5 (the left-to-right sum; the right-side
    // regrouping 10-(3+0.5) = 6.5 must NOT appear) + the
    // negative travel + the integer Display corner (80.0 → «80»).
    let fractional = RefCell::new(Vec::new());
    run_drag(&fractional, &[5], 0.5, 0.0, 10.0, 3.0, 0, 0.0, &[], 0);
    assert!(fractional.borrow()[0].starts_with("translate:5:"));
    assert_eq!(
        fractional.borrow()[0],
        format!("translate:5:{}px 0", 7.5_f64)
    );
    let negative = RefCell::new(Vec::new());
    run_drag(&negative, &[5], 0.0, 0.0, 0.0, 3.0, 0, 0.0, &[], 0);
    assert_eq!(negative.borrow()[0], "translate:5:-3px 0");
    let integer = RefCell::new(Vec::new());
    run_drag(&integer, &[6], 40.0, 0.0, 180.0, 140.0, 0, 0.0, &[], 0);
    assert_eq!(integer.borrow()[0], "translate:6:80px 0");
}

#[test]
fn unit_negative_zero_quirk() {
    // The QUIRK corner: the travel -0.0 (the (-0.0)-(0.0) +
    // (-0.0)+(-0.0) chain) — the Rust Display formats «-0»
    // while the JS template string gives «0». The port pins the
    // Rust behaviour (the quirk documented in FINDINGS, NOT
    // fixed).
    let order = RefCell::new(Vec::new());
    run_drag(&order, &[5], -0.0, 0.0, -0.0, 0.0, 0, 0.0, &[], 0);
    assert_eq!(order.borrow()[0], "translate:5:-0px 0");
}

#[test]
fn unit_strict_gt_equality_not_counted() {
    // P4: the centerX == center corner — the STRICT > compare
    // does NOT count the equality (centers [100, 50], centerX
    // 100 → index 1: only > 50).
    let order = RefCell::new(Vec::new());
    let dropped = run_drag(
        &order,
        &[1],
        0.0,
        0.0,
        0.0,
        0.0,
        0,
        100.0,
        &[100.0, 50.0],
        0,
    );
    let (_, index) = ref_drag(0.0, 0.0, 0.0, 0.0, 100.0, &[100.0, 50.0]);
    assert_eq!(index, 1);
    assert_eq!(dropped, 1);
}

#[test]
fn unit_guard_equal_silent() {
    // P4: the index == dropIndex corner → NEITHER the drop-index
    // write NOR the shift (the guard silence); the translate leg
    // still runs.
    let order = RefCell::new(Vec::new());
    let dropped = run_drag(
        &order,
        &[1],
        0.0,
        0.0,
        0.0,
        0.0,
        0,
        100.0,
        &[100.0, 50.0],
        1,
    );
    assert_eq!(dropped, usize::MAX);
    let legs = order.borrow();
    assert_eq!(legs.len(), 1);
    assert!(legs[0].starts_with("translate:"));
}

#[test]
fn unit_guard_fires_order() {
    // P4: the guard fires — the drop-index write BEFORE the
    // shift (the order); the write carries the COMPUTED index.
    let order = RefCell::new(Vec::new());
    run_drag(&order, &[9], 0.0, 0.0, 0.0, 0.0, 0, 10.0, &[5.0], 7);
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert_eq!(legs[1], "setDrop:1");
    assert_eq!(legs[2], "shift:[9]");
}

#[test]
fn unit_invalid_index_skips_translate() {
    // The defensive corner: the drag_index OUT of range → the
    // translate leg SKIPS (the cards.get None); the rest of the
    // port still runs (the JS would throw on undefined.style —
    // the port never panics — the B193 discipline).
    let order = RefCell::new(Vec::new());
    let dropped = run_drag(&order, &[5, 6], 0.0, 0.0, 10.0, 0.0, 5, 0.0, &[5.0], 0);
    assert_eq!(dropped, 1);
    let legs = order.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("translate:")));
    assert_eq!(legs[0], "setDrop:1");
    assert_eq!(legs[1], "shift:[5, 6]");
}

#[test]
fn purity_x1000() {
    // P4 purity: the travel spread -2..2 with the centers
    // [travel-1, travel+1] → the index is ALWAYS 1 (only >
    // travel-1 counts); the guard fires when 1 != i % 3.
    for i in 0..1000u64 {
        let travel = ((i % 5) as i64 - 2) as f64;
        let order = RefCell::new(Vec::new());
        let dropped = run_drag(
            &order,
            &[i],
            0.0,
            0.0,
            travel,
            0.0,
            0,
            0.0,
            &[travel - 1.0, travel + 1.0],
            i as usize % 3,
        );
        let fires = 1 != i as usize % 3;
        assert_eq!(dropped, if fires { 1 } else { usize::MAX }, "case {i}");
        let legs = order.borrow();
        assert_eq!(legs.len(), if fires { 3 } else { 1 }, "case {i}");
        assert_eq!(legs[0], format!("translate:{i}:{}px 0", travel), "case {i}");
        if fires {
            assert_eq!(legs[1], "setDrop:1", "case {i}");
            assert_eq!(legs[2], format!("shift:[{i}]"), "case {i}");
        }
    }
}

#[test]
fn security_extreme_values() {
    // (a) the Infinity travel — the Rust Display «inf» (JS
    // «Infinity» — quirk); the centerX inf counts ALL centers.
    // (b) the NaN travel (inf + -inf) — both languages «NaN»;
    // the NaN > center compare is FALSE for all → index 0.
    // (c) the empty slot centers → index 0 (the guard fires
    // against drop_index 1). (d) the empty cards → the translate
    // leg skips (the get None).
    let inf_order = RefCell::new(Vec::new());
    let inf_dropped = run_drag(
        &inf_order,
        &[5],
        0.0,
        0.0,
        f64::MAX,
        -f64::MAX,
        0,
        0.0,
        &[1.0, 2.0],
        0,
    );
    assert_eq!(inf_dropped, 2);
    assert_eq!(
        inf_order.borrow()[0],
        format!("translate:5:{}px 0", f64::INFINITY)
    );
    let nan_order = RefCell::new(Vec::new());
    let nan_dropped = run_drag(
        &nan_order,
        &[5],
        -f64::MAX,
        f64::MAX,
        f64::MAX,
        -f64::MAX,
        0,
        0.0,
        &[1.0],
        0,
    );
    assert_eq!(nan_dropped, usize::MAX);
    assert_eq!(nan_order.borrow().len(), 1);
    assert_eq!(
        nan_order.borrow()[0],
        format!("translate:5:{}px 0", f64::NAN)
    );
    let empty_centers = RefCell::new(Vec::new());
    let ec_dropped = run_drag(&empty_centers, &[5], 0.0, 0.0, 0.0, 0.0, 0, 0.0, &[], 1);
    assert_eq!(ec_dropped, 0);
    assert_eq!(empty_centers.borrow().len(), 3);
    let empty_cards = RefCell::new(Vec::new());
    run_drag(&empty_cards, &[], 0.0, 0.0, 10.0, 0.0, 0, 0.0, &[5.0], 0);
    assert!(!empty_cards
        .borrow()
        .iter()
        .any(|l| l.starts_with("translate:")));
}

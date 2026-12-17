// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#shiftCards(cards)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:925`
// (Q1760 — size 15): the per-card forEach with the two STRICT
// boundary compares («left»/«right» literals VERBATIM; the empty
// string → removeAttribute «shift»); the i64 indices carry the
// -1 sentinel (the -1/-1 pair → ALL removes). Citation:
// ZenLibrarySpacesSection.mjs:925 — the queue row Q1760 (own
// line, exact, no range). Pins from probe b216_probe.js P3
// (Node v24 host-language reimplementation; NOT original-code
// runs). The sole callsite is inside #updateDrag (:899 — the
// guard-branch); the family pin wires the update_drag sibling's
// shift seam to this port.
use rewritten_rust::zen::library::{shift_cards, update_drag};
use std::cell::RefCell;

/// The IN-TEST reference — the per-card shift decision.
fn ref_shift(drag_index: i64, drop_index: i64, n: usize) -> Vec<&'static str> {
    (0..n)
        .map(|i| {
            let idx = i as i64;
            if drag_index < idx && idx <= drop_index {
                "left"
            } else if drop_index <= idx && idx < drag_index {
                "right"
            } else {
                ""
            }
        })
        .collect()
}

fn run_shift(order: &RefCell<Vec<String>>, drag_index: i64, drop_index: i64, cards: &[u64]) {
    shift_cards(
        drag_index,
        drop_index,
        cards,
        |card, name, value| {
            order
                .borrow_mut()
                .push(format!("attr:{card}:{name}:{value}"));
        },
        |card, name| {
            order.borrow_mut().push(format!("remAttr:{card}:{name}"));
        },
    );
}

#[test]
fn unit_reference_decisions() {
    // P3: drag 1 → drop 2, n=4 → only idx 2 shifts left (the
    // STRICT boundaries: idx 0,1 fail drag < idx; idx 3 fails
    // idx <= drop).
    let decisions = ref_shift(1, 2, 4);
    assert_eq!(decisions, vec!["", "", "left", ""]);
    // drag 3 → drop 1: idx 0 → ""; idx 1,2 → right (drop <= idx
    // && idx < drag); idx 3 → "" (3 < 3 fails).
    assert_eq!(ref_shift(3, 1, 4), vec!["", "right", "right", ""]);
    // The -1/-1 sentinel pair → ALL empty.
    assert_eq!(ref_shift(-1, -1, 3), vec!["", "", ""]);
}

#[test]
fn order_loop_leg_sequence() {
    // P3: the EXACT per-card leg sequence (drag 0 → drop 2,
    // cards [1,2,3]: remove / left / left).
    let order = RefCell::new(Vec::new());
    run_shift(&order, 0, 2, &[1, 2, 3]);
    assert_eq!(
        *order.borrow(),
        vec!["remAttr:1:shift", "attr:2:shift:left", "attr:3:shift:left",]
    );
}

#[test]
fn verbatim_literals() {
    // P3: «shift» / «left» / «right» are VERBATIM in the legs.
    let order = RefCell::new(Vec::new());
    run_shift(&order, 3, 1, &[1, 2, 3]);
    let legs = order.borrow();
    assert!(legs.contains(&"attr:2:shift:right".to_string()));
    assert!(legs.contains(&"attr:3:shift:right".to_string()));
    assert!(legs.contains(&"remAttr:1:shift".to_string()));
    assert!(!legs
        .iter()
        .any(|l| l.contains("dragging") || l.contains("no-transition")));
}

#[test]
fn boundary_corners() {
    // P3: drag 3 → drop 1 → cards 2,3 shift right; drag 0 →
    // drop 2 → cards 2,3 shift left; the equal pair → ALL
    // removes.
    let order = RefCell::new(Vec::new());
    run_shift(&order, 3, 1, &[1, 2, 3]);
    assert_eq!(
        *order.borrow(),
        vec![
            "remAttr:1:shift",
            "attr:2:shift:right",
            "attr:3:shift:right",
        ]
    );
    let order2 = RefCell::new(Vec::new());
    run_shift(&order2, 0, 2, &[1, 2, 3]);
    assert_eq!(
        *order2.borrow(),
        vec!["remAttr:1:shift", "attr:2:shift:left", "attr:3:shift:left",]
    );
    let order3 = RefCell::new(Vec::new());
    run_shift(&order3, 1, 1, &[1, 2, 3]);
    assert!(order3.borrow().iter().all(|l| l.starts_with("remAttr")));
}

#[test]
fn sentinel_pair_corners() {
    // P3: (-1,-1) → ALL removes; (5,-1) → the SECOND condition
    // passes for idx < 5 → right; (-1,5) → the FIRST condition
    // passes for idx <= 5 → left (the mixed sentinel corners).
    let order = RefCell::new(Vec::new());
    run_shift(&order, -1, -1, &[1, 2]);
    assert!(order.borrow().iter().all(|l| l.starts_with("remAttr")));
    let order2 = RefCell::new(Vec::new());
    run_shift(&order2, 5, -1, &[1, 2, 3, 4, 5, 6]);
    let legs = order2.borrow();
    assert_eq!(legs[0], "attr:1:shift:right");
    assert_eq!(legs[4], "attr:5:shift:right");
    assert_eq!(legs[5], "remAttr:6:shift");
    let order3 = RefCell::new(Vec::new());
    run_shift(&order3, -1, 5, &[1, 2, 3, 4, 5, 6]);
    let legs3 = order3.borrow();
    assert_eq!(legs3[0], "attr:1:shift:left");
    assert_eq!(legs3[5], "attr:6:shift:left");
}

#[test]
fn family_update_drag_callsite() {
    // The family pin: update_drag's shift seam wires to this
    // port — the equal-index guard → NO legs; the
    // different-index guard → setDrop + the shift legs.
    // A: centerX 100 vs slots [150] → index 0 === drop 0 →
    // the guard SILENT (empty order).
    let order_a = RefCell::new(Vec::new());
    update_drag(
        &[1, 2, 3],
        40.0,
        40.0,
        100.0,
        100.0,
        0,
        100.0,
        &[150.0],
        0,
        |_, _| {},
        |idx| order_a.borrow_mut().push(format!("setDrop:{idx}")),
        |cards| run_shift(&order_a, 0, 1, cards),
    );
    assert!(order_a.borrow().is_empty());
    // B: slots [50] → centerX 100 > 50 → index 1 ≠ drop 0 →
    // setDrop(1) + the shift legs (drag 0 → drop 1: card 2
    // left; cards 1,3 remove).
    let order_b = RefCell::new(Vec::new());
    update_drag(
        &[1, 2, 3],
        40.0,
        40.0,
        100.0,
        100.0,
        0,
        100.0,
        &[50.0],
        0,
        |_, _| {},
        |idx| order_b.borrow_mut().push(format!("setDrop:{idx}")),
        |cards| run_shift(&order_b, 0, 1, cards),
    );
    let legs = order_b.borrow();
    assert!(legs.contains(&"setDrop:1".to_string()));
    assert_eq!(legs[1], "remAttr:1:shift");
    assert_eq!(legs[2], "attr:2:shift:left");
    assert_eq!(legs[3], "remAttr:3:shift");
}

#[test]
fn strict_compare_corners() {
    // idx == drag_index → the SECOND condition (idx < drag)
    // fails → remove; idx == drop_index → the FIRST condition
    // (idx <= drop) passes → left (drag < idx).
    // drag 2 → drop 3, n=5: idx 0,1,2 → ""; idx 3 (== drop) →
    // left; idx 4 → "".
    let decisions = ref_shift(2, 3, 5);
    assert_eq!(decisions, vec!["", "", "", "left", ""]);
    let order = RefCell::new(Vec::new());
    run_shift(&order, 2, 3, &[10, 20]);
    assert_eq!(
        *order.borrow(),
        vec!["remAttr:10:shift", "remAttr:20:shift"]
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the equal-index pair ALWAYS yields ALL
    // removes (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_shift(&order, 5, 5, &[i, i + 1]);
        let legs = order.borrow();
        assert_eq!(legs.len(), 2, "iteration {i}");
        assert!(
            legs.iter().all(|l| l.starts_with("remAttr")),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // i64::MIN / i64::MAX indices + empty cards + duplicate
    // handles.
    let order = RefCell::new(Vec::new());
    run_shift(&order, i64::MIN, i64::MAX, &[1, 2]);
    // MIN < 0 <= MAX → both left.
    assert_eq!(
        *order.borrow(),
        vec!["attr:1:shift:left", "attr:2:shift:left"]
    );
    let order2 = RefCell::new(Vec::new());
    run_shift(&order2, i64::MAX, i64::MIN, &[1]);
    // MIN <= 0 && 0 < MAX → right.
    assert_eq!(*order2.borrow(), vec!["attr:1:shift:right"]);
    let order3 = RefCell::new(Vec::new());
    run_shift(&order3, 0, 0, &[]);
    assert!(order3.borrow().is_empty());
    let order4 = RefCell::new(Vec::new());
    run_shift(&order4, 0, 2, &[7, 7]);
    // Duplicate handles — BOTH legs (the port iterates the slice).
    assert_eq!(
        *order4.borrow(),
        vec!["remAttr:7:shift", "attr:7:shift:left"]
    );
}

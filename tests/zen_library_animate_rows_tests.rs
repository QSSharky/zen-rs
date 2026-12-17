// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#animateRows(strip, before)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:500`
// (Q1739 — size 24 — MEDIUM bucket, per-branch tests): the ambient
// gReduceMotion guard, the «tab, .tab-group-label-container»
// query, the id-chain, the before.get guard, the rect, the dx/dy,
// the JS-truthiness `if (dx || dy)` (0 / -0 / NaN all FALSY) and
// the elementAnimate with the VERBATIM 180 + «ease-out» literals.
// Citation: ZenLibrarySpacesSection.mjs:500 — the queue row
// Q1739 (own line, exact, no range). Pins from probe
// b218_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::animate_rows;
use std::cell::RefCell;

/// The IN-TEST reference — the JS truthiness for numbers
/// (0 / -0 / NaN FALSY; inf truthy).
fn js_truthy(x: f64) -> bool {
    x != 0.0 && !x.is_nan()
}

/// The harness — the row fixtures + the order log. Returns the
/// animate legs.
#[allow(clippy::too_many_arguments)]
fn run_ar(
    order: &RefCell<Vec<String>>,
    reduce: bool,
    rows: Vec<u64>,
    own_ids: Vec<(u64, u64)>,
    closest_ids: Vec<(u64, u64)>,
    before: Vec<(u64, (f64, f64))>,
    rects: Vec<(u64, (f64, f64))>,
) {
    animate_rows(
        reduce,
        move |sel| {
            order.borrow_mut().push(format!("queryRows:{sel}"));
            rows.clone()
        },
        move |row| {
            order.borrow_mut().push(format!("rowId:{row}"));
            own_ids.iter().find(|(r, _)| *r == row).map(|(_, id)| *id)
        },
        move |row, sel| {
            order.borrow_mut().push(format!("closest:{row}:{sel}"));
            closest_ids
                .iter()
                .find(|(r, _)| *r == row)
                .map(|(_, id)| *id)
        },
        move |id| {
            order.borrow_mut().push(format!("beforeGet:{id}"));
            before.iter().find(|(i, _)| *i == id).map(|(_, v)| *v)
        },
        move |row| {
            order.borrow_mut().push(format!("rect:{row}"));
            rects
                .iter()
                .find(|(r, _)| *r == row)
                .map(|(_, rc)| *rc)
                .unwrap()
        },
        |row, dx, dy, duration, easing| {
            order
                .borrow_mut()
                .push(format!("animate:{row}:{dx}:{dy}:{duration}:{easing}"));
        },
    );
}

#[test]
fn unit_reference_truthiness() {
    // P2: the reference truthiness — 0/-0/NaN FALSY; inf/1 truthy.
    assert!(!js_truthy(0.0));
    assert!(!js_truthy(-0.0));
    assert!(!js_truthy(f64::NAN));
    assert!(js_truthy(1.0));
    assert!(js_truthy(-1.0));
    assert!(js_truthy(f64::INFINITY));
    // The moving fixture: before (100,200), rect (60,150) →
    // dx=40, dy=50 → animate.
    let order = RefCell::new(Vec::new());
    run_ar(
        &order,
        false,
        vec![1],
        vec![(1, 10)],
        vec![],
        vec![(10, (100.0, 200.0))],
        vec![(1, (60.0, 150.0))],
    );
    assert_eq!(
        order.borrow().last().unwrap(),
        "animate:1:40:50:180:ease-out"
    );
}

#[test]
fn branch_reduce_motion_guard() {
    // P2 (branch: reduce): gReduceMotion TRUE → ZERO legs (the
    // ambient guard — the query NEVER runs).
    let order = RefCell::new(Vec::new());
    run_ar(
        &order,
        true,
        vec![1],
        vec![(1, 10)],
        vec![],
        vec![(10, (1.0, 2.0))],
        vec![(1, (0.0, 0.0))],
    );
    assert!(order.borrow().is_empty());
}

#[test]
fn branch_moving_row_animates() {
    // P2 (branch: move): dx=40, dy=50 → EXACTLY 1 animate leg with
    // the VERBATIM 180 + «ease-out».
    let order = RefCell::new(Vec::new());
    run_ar(
        &order,
        false,
        vec![1],
        vec![(1, 10)],
        vec![],
        vec![(10, (100.0, 200.0))],
        vec![(1, (60.0, 150.0))],
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 5);
    assert_eq!(legs[0], "queryRows:tab, .tab-group-label-container");
    assert_eq!(legs[1], "rowId:1");
    assert_eq!(legs[2], "beforeGet:10");
    assert_eq!(legs[3], "rect:1");
    assert_eq!(legs[4], "animate:1:40:50:180:ease-out");
}

#[test]
fn branch_zero_delta_no_animate() {
    // P2 (branch: zero): dx=dy=0 → JS-falsy → NO animate (the
    // rect leg STILL runs — the guard precedes it).
    let order = RefCell::new(Vec::new());
    run_ar(
        &order,
        false,
        vec![1],
        vec![(1, 10)],
        vec![],
        vec![(10, (100.0, 200.0))],
        vec![(1, (100.0, 200.0))],
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert!(!legs.iter().any(|l| l.starts_with("animate")));
    assert!(legs.contains(&"rect:1".to_string()));
}

#[test]
fn branch_nan_delta_no_animate() {
    // P2 (branch: NaN): dx=NaN → JS-falsy → NO animate (the Rust
    // `!= 0.0` alone would mis-fire — the B218 quirk pin; the
    // port mirrors the JS truthiness).
    let order = RefCell::new(Vec::new());
    run_ar(
        &order,
        false,
        vec![1],
        vec![(1, 10)],
        vec![],
        vec![(10, (f64::NAN, 200.0))],
        vec![(1, (100.0, 200.0))],
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert!(!legs.iter().any(|l| l.starts_with("animate")));
    // The dy=0 case with dx=NaN — same (the || truthiness).
    let order2 = RefCell::new(Vec::new());
    run_ar(
        &order2,
        false,
        vec![1],
        vec![(1, 10)],
        vec![],
        vec![(10, (100.0, f64::NAN))],
        vec![(1, (100.0, 200.0))],
    );
    assert!(!order2.borrow().iter().any(|l| l.starts_with("animate")));
}

#[test]
fn branch_before_miss_no_rect() {
    // P2 (branch: miss): id present, before.get → None → the rect
    // is NEVER fetched (the guard precedes the rect — the
    // probe-P2 miss witness).
    let order = RefCell::new(Vec::new());
    run_ar(
        &order,
        false,
        vec![1],
        vec![(1, 10)],
        vec![],
        vec![],
        vec![(1, (1.0, 2.0))],
    );
    let legs = order.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("rect:")));
    assert!(legs.contains(&"beforeGet:10".to_string()));
}

#[test]
fn branch_no_id_skip() {
    // P2 (branch: no-id): BOTH id sources absent → old falsy →
    // skip (no rect — the probe-P2 no-id witness).
    let order = RefCell::new(Vec::new());
    run_ar(
        &order,
        false,
        vec![1],
        vec![],
        vec![],
        vec![],
        vec![(1, (1.0, 2.0))],
    );
    let legs = order.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("rect:")));
    assert!(legs.contains(&"closest:1:[id]".to_string()));
}

#[test]
fn verbatim_literals_and_purity() {
    // P2: the VERBATIM literals (180 + «ease-out» + the selector)
    // on EVERY animate leg; purity x1000 — the moving row ALWAYS
    // animates (dx=1, dy=1; no drift).
    let order = RefCell::new(Vec::new());
    run_ar(
        &order,
        false,
        vec![1],
        vec![(1, 10)],
        vec![],
        vec![(10, (101.0, 201.0))],
        vec![(1, (100.0, 200.0))],
    );
    assert!(order
        .borrow()
        .contains(&"animate:1:1:1:180:ease-out".to_string()));
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_ar(
            &order,
            false,
            vec![i],
            vec![(i, i)],
            vec![],
            vec![(i, ((i + 1) as f64, (i + 2) as f64))],
            vec![(i, (i as f64, (i + 1) as f64))],
        );
        let legs = order.borrow();
        assert_eq!(legs.len(), 5, "iteration {i}");
        assert_eq!(
            legs[4],
            format!("animate:{i}:1:1:180:ease-out"),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX row/id handles + f64 extremes: inf dx → truthy →
    // animate; -inf dy → truthy → animate.
    let order = RefCell::new(Vec::new());
    run_ar(
        &order,
        false,
        vec![u64::MAX],
        vec![(u64::MAX, u64::MAX)],
        vec![],
        vec![(u64::MAX, (f64::INFINITY, f64::NEG_INFINITY))],
        vec![(u64::MAX, (0.0, 0.0))],
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 5);
    assert!(legs[4].starts_with(&format!("animate:{}:inf:-inf", u64::MAX)));
    assert!(legs[4].ends_with(":180:ease-out"));
    // Zero handles — also fine.
    let zero = RefCell::new(Vec::new());
    run_ar(
        &zero,
        false,
        vec![0],
        vec![(0, 0)],
        vec![],
        vec![(0, (5.0, 5.0))],
        vec![(0, (0.0, 0.0))],
    );
    assert_eq!(zero.borrow()[4], "animate:0:5:5:180:ease-out");
}

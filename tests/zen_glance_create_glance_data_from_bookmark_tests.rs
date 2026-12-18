// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#createGlanceDataFromBookmark(event)`
// — `src/zen/glance/ZenGlanceManager.mjs:1984` (Q1292 — size 19):
// the getBoundsWithoutFlushing pair (target + tabpanels) + the
// NEGATIVE-NUMBER arithmetic quirk (the bookmark is likely outside
// the tabpanel) + the getSystemPrincipal leg + the 6-field return
// tuple (url, clientX = left, clientY = top, width, height,
// triggeringPrincipal — the JS field order). Citation:
// ZenGlanceManager.mjs:1984 — the queue row Q1292 (own line, exact,
// no range). Pins from probe b226_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::create_glance_data_from_bookmark;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_cgdfb(
    order: &RefCell<Vec<String>>,
    target: u64,
    tabpanels: u64,
    url: u64,
    rect: (f64, f64, f64, f64),
    panel: (f64, f64, f64, f64),
    principal: u64,
) -> (u64, f64, f64, f64, f64, u64) {
    create_glance_data_from_bookmark(
        target,
        tabpanels,
        url,
        |owner| {
            order
                .borrow_mut()
                .push(format!("getBoundsWithoutFlushing:{owner}"));
            if owner == target {
                rect
            } else {
                panel
            }
        },
        || {
            order.borrow_mut().push("getSystemPrincipal".to_string());
            principal
        },
    )
}

#[test]
fn unit_reference_tuple() {
    // P5: the reference arithmetic — rect (top 100, left 50, width
    // 200, height 30), panel (top 80, left 10) → top = 20; left =
    // 40; the tuple (url, clientX = left, clientY = top, width,
    // height, principal).
    let order = RefCell::new(Vec::new());
    let result = run_cgdfb(
        &order,
        11,
        22,
        33,
        (100.0, 50.0, 200.0, 30.0),
        (80.0, 10.0, 0.0, 0.0),
        44,
    );
    assert_eq!(result, (33, 40.0, 20.0, 200.0, 30.0, 44));
}

#[test]
fn order_exact_sequence() {
    // P5: the EXACT leg order — getBoundsWithoutFlushing(target) →
    // getBoundsWithoutFlushing(tabpanels) → getSystemPrincipal
    // (the JS source order; the principal leg LAST).
    let order = RefCell::new(Vec::new());
    run_cgdfb(
        &order,
        11,
        22,
        33,
        (1.0, 2.0, 3.0, 4.0),
        (5.0, 6.0, 7.0, 8.0),
        44,
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "getBoundsWithoutFlushing:11",
            "getBoundsWithoutFlushing:22",
            "getSystemPrincipal",
        ]
    );
}

#[test]
fn negative_number_quirk() {
    // P5: the NEGATIVE-NUMBER quirk — the bookmark ABOVE the
    // panel: rect.top 10 - panel.top 80 = -70; rect.left 5 -
    // panel.left 10 = -5 (the FINDINGS comment: «corrected
    // later» — НЕ чинить).
    let order = RefCell::new(Vec::new());
    let result = run_cgdfb(
        &order,
        1,
        2,
        3,
        (10.0, 5.0, 1.0, 2.0),
        (80.0, 10.0, 0.0, 0.0),
        4,
    );
    assert_eq!(result.2, -70.0); // clientY = top.
    assert_eq!(result.1, -5.0); // clientX = left.
}

#[test]
fn field_order_pinned() {
    // P5: the 6-field tuple ORDER — (url, clientX, clientY, width,
    // height, triggeringPrincipal) — clientX carries the LEFT
    // coordinate and clientY the TOP coordinate (the JS field
    // names are SWAPPED relative to the rect field names — pin).
    let order = RefCell::new(Vec::new());
    let result = run_cgdfb(
        &order,
        1,
        2,
        33,
        (100.0, 50.0, 200.0, 30.0),
        (0.0, 0.0, 0.0, 0.0),
        44,
    );
    // clientX = left = 50 - 0 = 50; clientY = top = 100 - 0 = 100.
    assert_eq!(result.1, 50.0); // clientX — the LEFT field.
    assert_eq!(result.2, 100.0); // clientY — the TOP field.
    assert_eq!(result.0, 33); // url FIRST.
    assert_eq!(result.5, 44); // principal LAST.
}

#[test]
fn bounds_pair_order() {
    // P5: the bounds pair — TARGET first, then the tabpanels (the
    // leg handles pin the order; the panel quadruple feeds the
    // subtraction).
    let order = RefCell::new(Vec::new());
    run_cgdfb(
        &order,
        111,
        222,
        1,
        (10.0, 10.0, 1.0, 1.0),
        (4.0, 4.0, 1.0, 1.0),
        2,
    );
    let legs = order.borrow();
    assert_eq!(legs[0], "getBoundsWithoutFlushing:111");
    assert_eq!(legs[1], "getBoundsWithoutFlushing:222");
}

#[test]
fn equal_rects_zero() {
    // P5: EQUAL rects → top = 0.0 and left = 0.0 EXACTLY (binary
    // subtraction — no epsilon needed; the 0.0 Display form is
    // «0» — B225 lesson).
    let order = RefCell::new(Vec::new());
    let result = run_cgdfb(
        &order,
        1,
        2,
        3,
        (64.0, 32.0, 16.0, 8.0),
        (64.0, 32.0, 0.0, 0.0),
        4,
    );
    assert_eq!(result.1, 0.0);
    assert_eq!(result.2, 0.0);
    assert_eq!(result.1.to_string(), "0");
    assert_eq!(result.2.to_string(), "0");
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 2 getBoundsWithoutFlushing + 1
    // getSystemPrincipal = 3 legs (ALWAYS — no conditional).
    let order = RefCell::new(Vec::new());
    run_cgdfb(
        &order,
        1,
        2,
        3,
        (1.0, 2.0, 3.0, 4.0),
        (5.0, 6.0, 7.0, 8.0),
        9,
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("getBoundsWithoutFlushing"))
            .count(),
        2
    );
    assert_eq!(
        legs.iter().filter(|l| *l == "getSystemPrincipal").count(),
        1
    );
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 3 legs; the tuple stable (equal
    // rects → 0/0 — no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let result = run_cgdfb(
            &order,
            i,
            i + 1,
            i + 2,
            (i as f64, i as f64, 1.0, 1.0),
            (i as f64, i as f64, 0.0, 0.0),
            i + 3,
        );
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        assert_eq!(result.1, 0.0, "iteration {i}");
        assert_eq!(result.2, 0.0, "iteration {i}");
        assert_eq!(result.0, i + 2, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim; f64 corners
    // stay binary-EXACT (1e10 / -0.5 / 1023.9375 — no rounding).
    let order = RefCell::new(Vec::new());
    let result = run_cgdfb(
        &order,
        u64::MAX,
        u64::MAX - 1,
        u64::MAX,
        (1e10, -0.5, 1023.9375, 0.25),
        (0.0, 0.0, 0.0, 0.0),
        u64::MAX,
    );
    let legs = order.borrow();
    assert_eq!(legs[0], format!("getBoundsWithoutFlushing:{}", u64::MAX));
    assert_eq!(result.1, -0.5);
    assert_eq!(result.2, 1e10);
    assert_eq!(result.3, 1023.9375);
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_cgdfb(
        &zero,
        0,
        0,
        0,
        (1.0, 1.0, 1.0, 1.0),
        (1.0, 1.0, 0.0, 0.0),
        0,
    );
    assert_eq!(zero.borrow().len(), 3);
}

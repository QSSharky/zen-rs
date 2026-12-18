// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#openGlanceForSearch(currentTab,
// parentTab)` — `src/zen/glance/ZenGlanceManager.mjs:2165`
// (Q1301 — size 22 — PRIVATE): the getBoundsWithoutFlushing
// (gBrowser.tabbox) bounds leg (the B226 quadruple — only
// width/height used) + the IN-PORT fallback arithmetic
// (_lastClickPosition || {clientX: width / 2, clientY: height / 2}
// — IEEE 754 /2 exact) + the openGlance delegation + the
// port-owned literals (url undefined — None; width 0; height 0;
// triggeringPrincipal host-side) — 2 legs. Citation:
// ZenGlanceManager.mjs:2165 — the queue row Q1301 (own line, exact,
// no range). Pins from probe b230_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::open_glance_for_search;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_ogfs(
    order: &RefCell<Vec<String>>,
    last_click: Option<(f64, f64)>,
    rect_width: f64,
    rect_height: f64,
) {
    open_glance_for_search(
        11, // currentTab handle.
        22, // parentTab handle.
        5,  // tabbox handle.
        9,  // principal handle.
        last_click,
        |tabbox| {
            order.borrow_mut().push(format!(
                "getBoundsWithoutFlushing:{tabbox}:{rect_width}:{rect_height}"
            ));
            (0.0, 0.0, rect_width, rect_height)
        },
        |url, cx, cy, w, h, principal, current, parent| {
            order.borrow_mut().push(format!(
                "openGlance:{url:?}:{cx}:{cy}:{w}:{h}:{principal}:{current}:{parent}"
            ));
        },
    );
}

#[test]
fn unit_reference_fallback() {
    // P4: the FALLBACK path (lastClick null) — 2 legs; cx = 10/2 =
    // 5; cy = 6/2 = 3 (the probe P4 fallback witness).
    let order = RefCell::new(Vec::new());
    run_ogfs(&order, None, 10.0, 6.0);
    assert_eq!(
        *order.borrow(),
        vec![
            "getBoundsWithoutFlushing:5:10:6",
            "openGlance:None:5:3:0:0:9:11:22",
        ]
    );
}

#[test]
fn order_exact_sequence() {
    // P4: the EXACT order — bounds leg FIRST, openGlance delegation
    // SECOND (the JS source order; ALWAYS 2 legs).
    let order = RefCell::new(Vec::new());
    run_ogfs(&order, None, 10.0, 6.0);
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert!(legs[0].starts_with("getBoundsWithoutFlushing:"));
    assert!(legs[1].starts_with("openGlance:"));
}

#[test]
fn fallback_arithmetic_odd() {
    // P4: odd dimensions — 7/2 = 3.5; 9/2 = 4.5 (the IEEE 754 half
    // — exact; the probe P4 odd witness).
    let order = RefCell::new(Vec::new());
    run_ogfs(&order, None, 7.0, 9.0);
    assert_eq!(order.borrow()[1], "openGlance:None:3.5:4.5:0:0:9:11:22");
}

#[test]
fn stored_position_flows() {
    // P4: the STORED position flows verbatim (7:8 — NOT the
    // fallback; the probe P4 stored witness).
    let order = RefCell::new(Vec::new());
    run_ogfs(&order, Some((7.0, 8.0)), 10.0, 6.0);
    assert_eq!(order.borrow()[1], "openGlance:None:7:8:0:0:9:11:22");
}

#[test]
fn verbatim_literals() {
    // P4: the port-owned literals — url None (the undefined form) +
    // width 0 + height 0 + the principal handle (the probe P4
    // witnesses).
    let order = RefCell::new(Vec::new());
    run_ogfs(&order, None, 10.0, 6.0);
    let leg = &order.borrow()[1];
    let parts: Vec<&str> = leg.split(':').collect();
    assert_eq!(parts[1], "None"); // url undefined.
    assert_eq!(parts[4], "0"); // width 0.
    assert_eq!(parts[5], "0"); // height 0.
    assert_eq!(parts[6], "9"); // principal.
}

#[test]
fn bounds_quadruple_usage() {
    // P4: the bounds quadruple (top, left, width, height) — only
    // width/height used (the top/left 0.0 flow into NOTHING; the
    // B226 convention).
    let order = RefCell::new(Vec::new());
    open_glance_for_search(
        11,
        22,
        5,
        9,
        None,
        |_tabbox| (100.0, 200.0, 10.0, 6.0), // top=100, left=200 UNUSED.
        |url, cx, cy, w, h, principal, current, parent| {
            order.borrow_mut().push(format!(
                "openGlance:{url:?}:{cx}:{cy}:{w}:{h}:{principal}:{current}:{parent}"
            ));
        },
    );
    // cx = 10/2 = 5; cy = 6/2 = 3 (NOT 100/200-based).
    assert_eq!(order.borrow()[0], "openGlance:None:5:3:0:0:9:11:22");
}

#[test]
fn literal_leg_counts() {
    // The count: ALWAYS 2 legs (no guard branches in this port).
    let order = RefCell::new(Vec::new());
    run_ogfs(&order, Some((1.0, 2.0)), 1.0, 1.0);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 2 legs; the fallback stable (even
    // dimensions — exact integers; no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_ogfs(&order, None, 2.0 * i as f64, 2.0 * (i + 1) as f64);
        let legs = order.borrow();
        assert_eq!(legs.len(), 2, "iteration {i}");
        assert_eq!(
            legs[1],
            format!("openGlance:None:{}:{}:0:0:9:11:22", i, i + 1),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim; f64 extreme
    // dimensions 1e15 (EXACT integer < 2^53 — the /2 stays exact).
    let order = RefCell::new(Vec::new());
    open_glance_for_search(
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        None,
        |_tabbox| (0.0, 0.0, 1e15, 2e15),
        |url, cx, cy, w, h, principal, current, parent| {
            order.borrow_mut().push(format!(
                "openGlance:{url:?}:{cx}:{cy}:{w}:{h}:{principal}:{current}:{parent}"
            ));
        },
    );
    let legs = order.borrow();
    // cx = 1e15/2 = 5e14; cy = 2e15/2 = 1e15.
    assert_eq!(legs[0], "openGlance:None:500000000000000:1000000000000000:0:0:18446744073709551615:18446744073709551615:18446744073709551615");
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `fillOverlay(browser)` —
// `src/zen/glance/ZenGlanceManager.mjs:419` (Q1224 — size 5 —
// PUBLIC method): the THREE closest() queries with the VERBATIM
// selectors (the assignments UNCONDITIONAL — null is a value) —
// 3 legs; the return tuple is the host-side field store.
// Citation: ZenGlanceManager.mjs:419 — the queue row Q1224 (own
// line, exact, no range). Pins from probe b220_probe.js P2 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::fill_overlay;
use std::cell::RefCell;

/// The IN-TEST reference — the 3-leg sequence.
fn ref_fo(browser: u64) -> Vec<String> {
    vec![
        format!("closest:{browser}:.browserSidebarContainer"),
        format!("closest:{browser}:.browserContainer"),
        format!("closest:{browser}:.browserStack"),
    ]
}

fn run_fo(
    order: &RefCell<Vec<String>>,
    browser: u64,
    sidebar: Option<u64>,
    container: Option<u64>,
    stack: Option<u64>,
) -> (Option<u64>, Option<u64>, Option<u64>) {
    let mut results = vec![sidebar, container, stack].into_iter();
    fill_overlay(browser, |b, sel| {
        order.borrow_mut().push(format!("closest:{b}:{sel}"));
        // The results come in the selector order.
        match sel {
            ".browserSidebarContainer" => results.next().flatten(),
            ".browserContainer" => results.next().flatten(),
            ".browserStack" => results.next().flatten(),
            _ => None,
        }
    })
}

#[test]
fn unit_reference_three_legs() {
    // P2: the reference 3-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_fo(&order, 11, Some(22), Some(33), Some(44));
    assert_eq!(*order.borrow(), ref_fo(11));
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT order — sidebar → container → stack (the JS
    // source order).
    let order = RefCell::new(Vec::new());
    run_fo(&order, 11, Some(22), Some(33), Some(44));
    assert_eq!(
        *order.borrow(),
        vec![
            "closest:11:.browserSidebarContainer",
            "closest:11:.browserContainer",
            "closest:11:.browserStack",
        ]
    );
}

#[test]
fn verbatim_selectors() {
    // P2: the THREE selectors are VERBATIM.
    let order = RefCell::new(Vec::new());
    run_fo(&order, 1, Some(2), Some(3), Some(4));
    let legs = order.borrow();
    assert!(legs.contains(&"closest:1:.browserSidebarContainer".to_string()));
    assert!(legs.contains(&"closest:1:.browserContainer".to_string()));
    assert!(legs.contains(&"closest:1:.browserStack".to_string()));
}

#[test]
fn tuple_payload_flow() {
    // P2: the return tuple carries (overlay, wrapper, stack) —
    // the field-store order.
    let order = RefCell::new(Vec::new());
    let tuple = run_fo(&order, 11, Some(22), Some(33), Some(44));
    assert_eq!(tuple, (Some(22), Some(33), Some(44)));
}

#[test]
fn null_closest_unconditional_legs() {
    // P2: the null-closest corner — the legs STILL run (the
    // assignments are UNCONDITIONAL — null is a value; the probe
    // P2 null witness).
    let order = RefCell::new(Vec::new());
    let tuple = run_fo(&order, 1, None, None, None);
    assert_eq!(order.borrow().len(), 3);
    assert_eq!(tuple, (None, None, None));
}

#[test]
fn partial_null_corner() {
    // P2: the MIXED corner — sidebar present, the rest null —
    // the tuple mirrors the per-selector results.
    let order = RefCell::new(Vec::new());
    let tuple = run_fo(&order, 5, Some(6), None, Some(8));
    assert_eq!(tuple, (Some(6), None, Some(8)));
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn browser_handle_flow() {
    // P2: the browser handle flows into ALL THREE legs (the same
    // receiver — the query source never changes).
    let order = RefCell::new(Vec::new());
    run_fo(&order, 999, Some(1), Some(2), Some(3));
    let legs = order.borrow();
    assert!(legs.iter().all(|l| l.starts_with("closest:999:")));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 3 legs; the tuple stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let tuple = run_fo(&order, i, Some(i + 1), Some(i + 2), Some(i + 3));
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        assert_eq!(
            tuple,
            (Some(i + 1), Some(i + 2), Some(i + 3)),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX browser + result handles.
    let order = RefCell::new(Vec::new());
    let tuple = run_fo(
        &order,
        u64::MAX,
        Some(u64::MAX),
        Some(u64::MAX),
        Some(u64::MAX),
    );
    assert_eq!(tuple, (Some(u64::MAX), Some(u64::MAX), Some(u64::MAX)));
    assert!(order.borrow()[0].starts_with(&format!("closest:{}:", u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    let tuple0 = run_fo(&zero, 0, Some(0), Some(0), Some(0));
    assert_eq!(tuple0, (Some(0), Some(0), Some(0)));
}

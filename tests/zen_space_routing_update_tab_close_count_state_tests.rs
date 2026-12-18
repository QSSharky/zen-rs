// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#updateTabCloseCountState(event)` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:65`
// (Q2345 — size 7 — PRIVATE): the getElementById leg + the l10n
// setArgs leg ({tabCount} options content via the seam) — ALWAYS
// 2 legs. Citation: ZenSpaceRoutingManager.sys.mjs:65 — the queue
// row Q2345 (own line, exact, no range). Pins from probe
// b232_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::space_routing::update_tab_close_count_state;
use std::cell::RefCell;

fn run_utc(order: &RefCell<Vec<String>>, tab_count: u64) {
    update_tab_close_count_state(
        tab_count,
        |id| {
            order.borrow_mut().push(format!("getElementById:{id}"));
            77
        },
        |el, count| {
            order.borrow_mut().push(format!("setArgs:{el}:{count}"));
        },
    );
}

fn reference_utc(order: &RefCell<Vec<String>>, tab_count: u64) {
    // Independent test reference for the original body
    // (ZenSpaceRoutingManager.sys.mjs:65-71): the getElementById
    // leg + the setArgs leg — ALWAYS 2.
    order
        .borrow_mut()
        .push("getElementById:context_zen-add-domain-to-routing".to_string());
    order.borrow_mut().push(format!("setArgs:77:{tab_count}"));
}

#[test]
fn unit_reference_pair() {
    // The port legs equal the independent reference (2 legs).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    run_utc(&port, 5);
    reference_utc(&reference, 5);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn order_exact_sequence() {
    // TWO legs in the EXACT JS order: getElementById FIRST,
    // setArgs SECOND (the probe P1 witness).
    let order = RefCell::new(Vec::new());
    run_utc(&order, 5);
    assert_eq!(
        *order.borrow(),
        vec![
            "getElementById:context_zen-add-domain-to-routing".to_string(),
            "setArgs:77:5".to_string(),
        ]
    );
}

#[test]
fn verbatim_id_pin() {
    // The VERBATIM element id rides leg 0.
    let order = RefCell::new(Vec::new());
    run_utc(&order, 1);
    assert_eq!(
        order.borrow()[0],
        "getElementById:context_zen-add-domain-to-routing"
    );
}

#[test]
fn tab_count_flow() {
    // The tabCount content flows verbatim (0 and large counts).
    let zero = RefCell::new(Vec::new());
    run_utc(&zero, 0);
    assert_eq!(zero.borrow()[1], "setArgs:77:0");
    let big = RefCell::new(Vec::new());
    run_utc(&big, 1000);
    assert_eq!(big.borrow()[1], "setArgs:77:1000");
}

#[test]
fn literal_leg_counts() {
    // The count: ALWAYS exactly 2 legs (no guard in this port).
    let order = RefCell::new(Vec::new());
    run_utc(&order, 42);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 2 legs; the id stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_utc(&order, i);
        assert_eq!(order.borrow().len(), 2, "iteration {i}");
        assert_eq!(
            order.borrow()[0],
            "getElementById:context_zen-add-domain-to-routing",
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX tab count flows verbatim (the seam carries it).
    let order = RefCell::new(Vec::new());
    run_utc(&order, u64::MAX);
    assert_eq!(order.borrow().len(), 2);
    assert_eq!(order.borrow()[1], format!("setArgs:77:{}", u64::MAX));
}

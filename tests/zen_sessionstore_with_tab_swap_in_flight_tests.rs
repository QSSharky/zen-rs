// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async #withTabSwapInFlight
// (aOurTab, aCallback)` — `src/zen/sessionstore/ZenWindowSync
// .sys.mjs:793` (Q2120 — size 8): the add→callback→delete leg
// chain (the FINALLY delete ALWAYS runs) + the result flow.
// Citation: ZenWindowSync.sys.mjs:793 — the queue row Q2120
// (own line, exact, no range). Pins from probe b239_probe.js P2
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::sessionstore::with_tab_swap_in_flight;
use std::cell::RefCell;

fn run_twif(order: &RefCell<Vec<String>>, tab_id: u64, result: u64) -> u64 {
    with_tab_swap_in_flight(
        tab_id,
        |id| {
            order.borrow_mut().push(format!("add:{id}"));
        },
        || {
            order.borrow_mut().push(format!("callback:{result}"));
            result
        },
        |id| {
            order.borrow_mut().push(format!("delete:{id}"));
        },
    )
}

fn reference_twif(order: &RefCell<Vec<String>>, tab_id: u64, result: u64) -> u64 {
    // Independent test reference for the original body
    // (ZenWindowSync.sys.mjs:793-800): the add leg + the
    // callback + the FINALLY delete + the result flow.
    order.borrow_mut().push(format!("add:{tab_id}"));
    order.borrow_mut().push(format!("callback:{result}"));
    order.borrow_mut().push(format!("delete:{tab_id}"));
    result
}

#[test]
fn unit_reference_matrix() {
    // The port legs + result equal the independent reference.
    let cases: [(u64, u64); 4] = [(42, 7), (0, 0), (u64::MAX, u64::MAX), (7, 0)];
    for (tab_id, result) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        let p = run_twif(&port, tab_id, result);
        let r = reference_twif(&reference, tab_id, result);
        assert_eq!(p, r);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn leg_order_chain() {
    // The EXACT leg order: add → callback → delete (the try/
    // finally mirror — the delete AFTER the callback; probe P2
    // order witness).
    let order = RefCell::new(Vec::new());
    run_twif(&order, 42, 7);
    assert_eq!(
        *order.borrow(),
        vec![
            "add:42".to_string(),
            "callback:7".to_string(),
            "delete:42".to_string(),
        ]
    );
}

#[test]
fn result_flow() {
    // The callback result FLOWS OUT verbatim (the await models
    // as the sequential call — probe P2 result witness).
    let order = RefCell::new(Vec::new());
    let out = run_twif(&order, 42, 999);
    assert_eq!(out, 999);
}

#[test]
fn falsy_result_flow() {
    // The FALSY result (0) flows out too — the guard does NOT
    // filter it (probe P2 falsy-result witness).
    let order = RefCell::new(Vec::new());
    let out = run_twif(&order, 7, 0);
    assert_eq!(out, 0);
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn delete_after_callback() {
    // The delete leg RECORDS AFTER the callback leg — the FINALLY
    // runs before the result flows out (the position witness).
    let order = RefCell::new(Vec::new());
    run_twif(&order, 5, 1);
    let legs = order.borrow();
    let callback_pos = legs.iter().position(|leg| leg.starts_with("callback:"));
    let delete_pos = legs.iter().position(|leg| leg.starts_with("delete:"));
    assert!(callback_pos.is_some());
    assert!(delete_pos.is_some());
    assert!(callback_pos < delete_pos);
}

#[test]
fn tab_id_verbatim() {
    // The tab id rides the add AND delete legs verbatim (u64::MAX).
    let order = RefCell::new(Vec::new());
    run_twif(&order, u64::MAX, 3);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("add:{}", u64::MAX));
    assert_eq!(legs[2], format!("delete:{}", u64::MAX));
}

#[test]
fn literal_leg_counts() {
    // The counts: ALWAYS 3 legs (add + callback + delete).
    let order = RefCell::new(Vec::new());
    run_twif(&order, 1, 1);
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let out = run_twif(&order, i, i.wrapping_add(1000));
        assert_eq!(out, i.wrapping_add(1000), "iteration {i}");
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        assert_eq!(order.borrow()[0], format!("add:{i}"), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX id + result flow verbatim through every leg.
    let order = RefCell::new(Vec::new());
    let out = run_twif(&order, u64::MAX, u64::MAX);
    assert_eq!(out, u64::MAX);
    assert_eq!(
        *order.borrow(),
        vec![
            format!("add:{}", u64::MAX),
            format!("callback:{}", u64::MAX),
            format!("delete:{}", u64::MAX),
        ]
    );
}

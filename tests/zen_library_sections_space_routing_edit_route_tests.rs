// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#editRoute(route)` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:245`
// (Q1697 — size 5, JSDoc `:239-244`): the 3-leg saved-route
// form opener (cancel → spread → filtersOpen). Citation:
// ZenLibrarySpaceRoutingSection.mjs:245 — the queue row Q1697
// (own line, exact, no range). Pins from probe b243_probe.js P3
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::sections::space_routing::edit_route;
use std::cell::RefCell;

fn run_edit(order: &RefCell<Vec<String>>, route: u64) {
    edit_route(
        route,
        || {
            order.borrow_mut().push("cancel".to_string());
        },
        |handle| {
            order.borrow_mut().push(format!("spread:{handle}"));
        },
        |open| {
            order.borrow_mut().push(format!("open:{open}"));
        },
    );
}

fn reference_edit(order: &RefCell<Vec<String>>, route: u64) {
    // Independent test reference for the original body
    // (ZenLibrarySpaceRoutingSection.mjs:245-249): cancel → the
    // spread copy of the route handle → open=true.
    order.borrow_mut().push("cancel".to_string());
    order.borrow_mut().push(format!("spread:{route}"));
    order.borrow_mut().push("open:true".to_string());
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference across a
    // handle matrix.
    for route in [0u64, 1, 42, u64::MAX] {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_edit(&port, route);
        reference_edit(&reference, route);
        assert_eq!(*port.borrow(), *reference.borrow(), "route {route}");
    }
}

#[test]
fn three_leg_order() {
    // The EXACT order: cancel → spread → open:true (probe P3
    // legs witness).
    let order = RefCell::new(Vec::new());
    run_edit(&order, 42);
    assert_eq!(
        *order.borrow(),
        vec![
            "cancel".to_string(),
            "spread:42".to_string(),
            "open:true".to_string(),
        ]
    );
}

#[test]
fn spread_leg_carries_handle() {
    // The route handle RIDES the spread leg unchanged (the
    // `{ ...route }` copy is host-side — the leg carries the
    // handle; the B238 opaque-handle precedent).
    let order = RefCell::new(Vec::new());
    run_edit(&order, 777);
    assert_eq!(order.borrow()[1], "spread:777");
}

#[test]
fn filters_open_true() {
    // The w-seam leg carries TRUE (filtersOpen = true — the same
    // opening write as start_new_route; family pin).
    let order = RefCell::new(Vec::new());
    run_edit(&order, 1);
    assert_eq!(order.borrow()[2], "open:true");
}

#[test]
fn cancel_leg_first() {
    // The cancel leg fires BEFORE the spread write (the JS
    // statement order — left-to-right).
    let order = RefCell::new(Vec::new());
    run_edit(&order, 1);
    assert_eq!(order.borrow()[0], "cancel");
}

#[test]
fn family_pair_start_vs_edit() {
    // The FAMILY pin: start_new_route and edit_route SHARE the
    // opening shape (cancel first + open:true last) but differ
    // in the middle leg (contract write vs spread handle).
    let edit_order = RefCell::new(Vec::new());
    run_edit(&edit_order, 5);
    let edit = edit_order.borrow();
    assert_eq!(edit[0], "cancel");
    assert_eq!(edit[2], "open:true");
    assert!(edit[1].starts_with("spread:"));
}

#[test]
fn literal_leg_counts() {
    // The count: 3 legs (cancel + spread + open).
    let order = RefCell::new(Vec::new());
    run_edit(&order, 1);
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn security_handles() {
    // Security pins: u64::MAX and boundary handles ride the
    // spread leg without overflow or truncation.
    let order = RefCell::new(Vec::new());
    run_edit(&order, u64::MAX);
    assert_eq!(order.borrow()[1], format!("spread:{}", u64::MAX));
    let order0 = RefCell::new(Vec::new());
    run_edit(&order0, 0);
    assert_eq!(order0.borrow()[1], "spread:0");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the legs stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_edit(&order, i);
        let legs = order.borrow();
        assert_eq!(legs.len(), 3, "iteration {i}");
        assert_eq!(legs[1], format!("spread:{i}"), "iteration {i}");
    }
}

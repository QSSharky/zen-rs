// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onEscape()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:265`
// (Q1700 — size 7): the guarded escape handler (false + 0 legs
// when closed / true + 1 leg when open). Citation:
// ZenLibrarySpaceRoutingSection.mjs:265 — the queue row Q1700
// (own line, exact, no range). Pins from probe b243_probe.js P4
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::sections::space_routing::on_escape;
use std::cell::RefCell;

fn run_escape(order: &RefCell<Vec<String>>, filters_open: bool) -> bool {
    on_escape(filters_open, || {
        order.borrow_mut().push("close".to_string());
    })
}

fn reference_escape(order: &RefCell<Vec<String>>, filters_open: bool) -> bool {
    // Independent test reference for the original body
    // (ZenLibrarySpaceRoutingSection.mjs:265-271): the !filtersOpen
    // guard → false (0 legs); else the closeForm leg → true.
    if !filters_open {
        return false;
    }
    order.borrow_mut().push("close".to_string());
    true
}

#[test]
fn unit_reference_matrix() {
    // The port return + legs equal the independent reference for
    // BOTH guard states.
    for filters_open in [false, true] {
        let port_order = RefCell::new(Vec::new());
        let reference_order = RefCell::new(Vec::new());
        let port_ret = run_escape(&port_order, filters_open);
        let reference_ret = reference_escape(&reference_order, filters_open);
        assert_eq!(port_ret, reference_ret, "filters_open {filters_open}");
        assert_eq!(*port_order.borrow(), *reference_order.borrow());
    }
}

#[test]
fn closed_returns_false_zero_legs() {
    // The guard arm: filtersOpen false → return false with NO
    // close_form leg (probe P4 closed witness).
    let order = RefCell::new(Vec::new());
    let ret = run_escape(&order, false);
    assert!(!ret);
    assert!(order.borrow().is_empty());
}

#[test]
fn open_returns_true_one_leg() {
    // The open arm: filtersOpen true → return true with EXACTLY
    // ONE close_form leg (probe P4 open witness).
    let order = RefCell::new(Vec::new());
    let ret = run_escape(&order, true);
    assert!(ret);
    assert_eq!(*order.borrow(), vec!["close".to_string()]);
}

#[test]
fn literal_return_pins() {
    // The RETURN carries the JS bool EXACTLY (false on the guard,
    // true on the close path) — pinned as literals, not via any
    // port constant.
    let closed_order = RefCell::new(Vec::new());
    assert_eq!(run_escape(&closed_order, false), false);
    let open_order = RefCell::new(Vec::new());
    assert_eq!(run_escape(&open_order, true), true);
}

#[test]
fn family_in_family_leg() {
    // The FAMILY pin: the single leg IS the in-family close_form
    // (Q1701) — it fires ONLY on the open arm; the guard arm
    // keeps it silent.
    let closed_order = RefCell::new(Vec::new());
    run_escape(&closed_order, false);
    assert!(closed_order.borrow().is_empty());
    let open_order = RefCell::new(Vec::new());
    run_escape(&open_order, true);
    assert_eq!(*open_order.borrow(), vec!["close".to_string()]);
}

#[test]
fn literal_leg_counts() {
    // The counts: 0 legs (guard arm) / 1 leg (close arm).
    let closed_order = RefCell::new(Vec::new());
    run_escape(&closed_order, false);
    assert_eq!(closed_order.borrow().len(), 0);
    let open_order = RefCell::new(Vec::new());
    run_escape(&open_order, true);
    assert_eq!(open_order.borrow().len(), 1);
}

#[test]
fn security_guard_unbypassable() {
    // Security pin: alternating closed/open calls in ONE sequence
    // — the close_form leg fires EXACTLY on the open calls; the
    // guard never leaks a leg on a closed call (no bypass).
    let order = RefCell::new(Vec::new());
    let mut opens = 0usize;
    for i in 0..1000usize {
        let filters_open = i % 2 == 0; // even → open
        let ret = run_escape(&order, filters_open);
        assert_eq!(ret, filters_open, "iteration {i}");
        if filters_open {
            opens += 1;
        }
    }
    assert_eq!(opens, 500);
    assert_eq!(order.borrow().len(), 500);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the guard matrix stable (no drift).
    for i in 0..1000u64 {
        let filters_open = i % 3 != 0;
        let order = RefCell::new(Vec::new());
        let ret = run_escape(&order, filters_open);
        assert_eq!(ret, filters_open, "iteration {i}");
        let expected = if filters_open { 1 } else { 0 };
        assert_eq!(order.borrow().len(), expected, "iteration {i}");
    }
}

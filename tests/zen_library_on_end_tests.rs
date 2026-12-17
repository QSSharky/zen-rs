// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `const onEnd = event => {...}` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:318`
// (Q1730 — size 5 — the INNER closure of #markResizing): the
// STRICT target reference equality + the «width» property-name
// literal + the && short-circuit + the done delegation — 0/1
// legs. Citation: ZenLibrarySpacesSection.mjs:318 — the queue
// row Q1730 (own line, exact, no range). Pins from probe
// b217_probe.js P4 (Node v24 host-language reimplementation;
// NOT original-code runs). The GENERIC canon name
// (collision-free at B217 time).
use rewritten_rust::zen::library::on_end;
use std::cell::RefCell;

/// The IN-TEST reference — the match decision.
fn ref_on_end(event_target: u64, library: u64, property_name: &str) -> bool {
    event_target == library && property_name == "width"
}

fn run_on_end(order: &RefCell<Vec<String>>, event_target: u64, library: u64, property_name: &str) {
    on_end(event_target, library, property_name, || {
        order.borrow_mut().push("done".to_string())
    });
}

#[test]
fn unit_reference_match() {
    // P4: the match (target === library && «width») → done; the
    // reference agrees.
    assert!(ref_on_end(44, 44, "width"));
    assert!(!ref_on_end(55, 44, "width"));
    assert!(!ref_on_end(44, 44, "height"));
    let order = RefCell::new(Vec::new());
    run_on_end(&order, 44, 44, "width");
    assert_eq!(*order.borrow(), vec!["done"]);
}

#[test]
fn order_match_one_leg() {
    // P4: the match path — EXACTLY 1 leg (the done delegation).
    let order = RefCell::new(Vec::new());
    run_on_end(&order, 44, 44, "width");
    assert_eq!(order.borrow().len(), 1);
    assert_eq!(order.borrow()[0], "done");
}

#[test]
fn verbatim_width_literal() {
    // P4: the «width» literal drives the branch (the port owns
    // it — the test passes the event property names).
    let width = RefCell::new(Vec::new());
    run_on_end(&width, 1, 1, "width");
    assert_eq!(width.borrow().len(), 1);
    let height = RefCell::new(Vec::new());
    run_on_end(&height, 1, 1, "height");
    assert!(height.borrow().is_empty());
}

#[test]
fn target_strict_equality() {
    // P4: the target mismatch → silent (the STRICT reference
    // equality — different handles never match).
    let order = RefCell::new(Vec::new());
    run_on_end(&order, 55, 44, "width");
    assert!(order.borrow().is_empty());
    // The reversed pair — also silent.
    let reversed = RefCell::new(Vec::new());
    run_on_end(&reversed, 44, 55, "width");
    assert!(reversed.borrow().is_empty());
}

#[test]
fn property_strict_near_misses() {
    // P4: the near-case «Width» / «WIDTH» / «width » (trailing
    // space) / «wid» — ALL silent (the STRICT ===).
    for name in ["Width", "WIDTH", "width ", "wid", ""] {
        let order = RefCell::new(Vec::new());
        run_on_end(&order, 44, 44, name);
        assert!(order.borrow().is_empty(), "near-miss {name:?}");
    }
}

#[test]
fn short_circuit_both_miss() {
    // P4: BOTH conditions false → silent (the && short-circuit:
    // the property compare never runs — the observable is the
    // leg count).
    let order = RefCell::new(Vec::new());
    run_on_end(&order, 55, 44, "height");
    assert!(order.borrow().is_empty());
    // The target match + property miss → silent.
    let order2 = RefCell::new(Vec::new());
    run_on_end(&order2, 44, 44, "height");
    assert!(order2.borrow().is_empty());
}

#[test]
fn family_done_delegation_once() {
    // The family pin: the done delegation fires EXACTLY ONCE on
    // the match (the host wires the Q1729 port).
    let calls = RefCell::new(0u32);
    on_end(44, 44, "width", || *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
    // The miss — ZERO calls.
    on_end(55, 44, "width", || *calls.borrow_mut() += 1);
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the match ALWAYS fires; the near-case
    // NEVER (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_on_end(&order, i, i, "width");
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        let near = RefCell::new(Vec::new());
        run_on_end(&near, i, i, "Width");
        assert!(near.borrow().is_empty(), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the equality corners (MAX === MAX
    // matches; MAX vs MAX-1 silent).
    let order = RefCell::new(Vec::new());
    run_on_end(&order, u64::MAX, u64::MAX, "width");
    assert_eq!(order.borrow().len(), 1);
    let miss = RefCell::new(Vec::new());
    run_on_end(&miss, u64::MAX, u64::MAX - 1, "width");
    assert!(miss.borrow().is_empty());
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_on_end(&zero, 0, 0, "width");
    assert_eq!(zero.borrow().len(), 1);
}

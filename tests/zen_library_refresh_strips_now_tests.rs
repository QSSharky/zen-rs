// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::refresh_strips_now;
use std::cell::RefCell;

#[test]
fn unit_immediate_rebuild_flag_literal_true() {
    // The unit: one invocation ⇒ one seam call, and the argument is
    // the literal `true` — the immediate-rebuild flag of `#fillStrips`
    // (`:714`).
    let args: RefCell<Vec<bool>> = RefCell::new(Vec::new());
    refresh_strips_now(|flag| args.borrow_mut().push(flag));
    assert_eq!(*args.borrow(), vec![true]);
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Independent reference: the expected recording is the invocation
    // count of `true` values — plain vector construction, a distinct
    // code path from the unit's closure recording.
    for invocations in 0..8usize {
        let args: RefCell<Vec<bool>> = RefCell::new(Vec::new());
        for _ in 0..invocations {
            refresh_strips_now(|flag| args.borrow_mut().push(flag));
        }
        let expected: Vec<bool> = vec![true; invocations];
        assert_eq!(*args.borrow(), expected);
    }
}

#[test]
fn purity_repeatability_and_no_hidden_state() {
    // Two fresh recorders, same invocation pattern ⇒ same recording;
    // the unit keeps no state between invocations.
    let first: RefCell<Vec<bool>> = RefCell::new(Vec::new());
    let second: RefCell<Vec<bool>> = RefCell::new(Vec::new());
    for _ in 0..3 {
        refresh_strips_now(|flag| first.borrow_mut().push(flag));
        refresh_strips_now(|flag| second.borrow_mut().push(flag));
    }
    assert_eq!(*first.borrow(), *second.borrow());
    // A fourth invocation still adds exactly one `true`.
    refresh_strips_now(|flag| first.borrow_mut().push(flag));
    assert_eq!(first.borrow().len(), 4);
}

#[test]
fn edge_zero_and_single_invocation() {
    // Zero invocations ⇒ empty recording.
    let args: RefCell<Vec<bool>> = RefCell::new(Vec::new());
    assert!(args.borrow().is_empty());
    // One invocation ⇒ exactly one `true`.
    refresh_strips_now(|flag| args.borrow_mut().push(flag));
    assert_eq!(*args.borrow(), vec![true]);
}

#[test]
fn security_side_effects_passthrough_exactly_once() {
    // A seam that rebuilds state (ordered recording): the unit passes
    // the effect through exactly once per invocation, in order — no
    // duplication, no reordering, no swallowing.
    let log: RefCell<Vec<usize>> = RefCell::new(Vec::new());
    for i in 0..5usize {
        refresh_strips_now(|_| log.borrow_mut().push(i));
    }
    assert_eq!(*log.borrow(), vec![0, 1, 2, 3, 4]);
}

#[test]
fn family_single_row_and_defaults_not_fabricated() {
    // Family pin: the queue holds exactly one row with the name
    // `refreshStripsNow` (Q1715) — no sisters; the port is the
    // canonical position.
    // Defaults pin: the callee's defaults (`uuids = null`,
    // `cards = this.#cards`, `:417`) belong to the strip-rebuild
    // position (Q1707), not this one — the seam receives only the
    // single boolean argument; no uuid/card carrier is fabricated.
    let args: RefCell<Vec<bool>> = RefCell::new(Vec::new());
    refresh_strips_now(|flag| args.borrow_mut().push(flag));
    refresh_strips_now(|flag| args.borrow_mut().push(flag));
    // Exactly two entries, each a bare flag — the argument shape is
    // pinned to the single-boolean projection.
    assert_eq!(args.borrow().len(), 2);
    assert!(args.borrow().iter().all(|&f| f));
}

#[test]
fn consumer_order_pin_rebuild_before_read() {
    // The consumer (`:719`, `beginTabLanding`) rebuilds BEFORE the
    // copy's rect is read — the order is load-bearing (a just-moved
    // tab's new copy must exist to read). Pinned by reproducing the
    // consumer's shape: the rebuild marker precedes the read marker.
    let log: RefCell<Vec<&'static str>> = RefCell::new(Vec::new());
    refresh_strips_now(|_| log.borrow_mut().push("rebuilt"));
    log.borrow_mut().push("read-rect");
    assert_eq!(*log.borrow(), vec!["rebuilt", "read-rect"]);
}

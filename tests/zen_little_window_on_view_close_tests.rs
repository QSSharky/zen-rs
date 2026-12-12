// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::little_window::on_view_close;
use std::cell::RefCell;

/// Counting seam — the guarded close as an observable side effect.
fn counter_seam(counter: &RefCell<u32>) {
    *counter.borrow_mut() += 1;
}

#[test]
fn unit_single_delegation() {
    // The unit: one invocation ⇒ exactly one guarded-close call.
    let counter = RefCell::new(0);
    on_view_close(|| counter_seam(&counter));
    assert_eq!(*counter.borrow(), 1);
}

#[test]
fn behavioral_matches_independent_reference_over_domain_sample() {
    // Independent reference: the expected call count is the invocation
    // count itself — a distinct code path (plain arithmetic) from the
    // unit's closure counting.
    for invocations in 0..10u32 {
        let counter = RefCell::new(0);
        for _ in 0..invocations {
            on_view_close(|| counter_seam(&counter));
        }
        assert_eq!(*counter.borrow(), invocations);
    }
}

#[test]
fn purity_repeatability_and_no_hidden_state() {
    // Two fresh counters, same invocation pattern ⇒ same result; the
    // unit keeps no state between invocations.
    let first = RefCell::new(0);
    let second = RefCell::new(0);
    for _ in 0..3 {
        on_view_close(|| counter_seam(&first));
        on_view_close(|| counter_seam(&second));
    }
    assert_eq!(*first.borrow(), *second.borrow());
    // A fourth invocation on a used counter still adds exactly one.
    on_view_close(|| counter_seam(&first));
    assert_eq!(*first.borrow(), 4);
}

#[test]
fn edge_zero_and_single_invocation() {
    // Zero invocations ⇒ zero calls.
    let counter = RefCell::new(0);
    assert_eq!(*counter.borrow(), 0);
    // One invocation ⇒ exactly one call — the guard decision
    // (`!urlbarOnly || isNavigating || isWaitingToShow`) belongs to
    // the seam target (Q1773), not this position: the hook delegates
    // unconditionally.
    on_view_close(|| counter_seam(&counter));
    assert_eq!(*counter.borrow(), 1);
}

#[test]
fn security_side_effects_passthrough_exactly_once() {
    // A seam with an observable side effect (ordered recording): the
    // unit passes the effect through exactly once per invocation, in
    // order — no duplication, no reordering, no swallowing.
    let log: RefCell<Vec<u32>> = RefCell::new(Vec::new());
    for i in 0..5u32 {
        on_view_close(|| log.borrow_mut().push(i));
    }
    assert_eq!(*log.borrow(), vec![0, 1, 2, 3, 4]);
}

#[test]
fn family_single_row_and_no_super_pin() {
    // Family pin: the queue holds exactly one row with the name
    // `onViewClose` (Q1769) — no sisters; the port is the canonical
    // position.
    // No-super pin: the base class (`nsZenDOMOperatedFeature`) does
    // not define `onViewClose` and no other `src/` site references
    // the name (recorded as an observation) — the unit has exactly
    // one collaborator; the body cannot reach a second one.
    let counter = RefCell::new(0);
    on_view_close(|| counter_seam(&counter));
    on_view_close(|| counter_seam(&counter));
    // Two invocations, two calls — one call each, never two.
    assert_eq!(*counter.borrow(), 2);
}

#[test]
fn edge_no_deferred_close_at_this_position() {
    // The seam target defers the actual close (`setTimeout(0)` with
    // the `window.closed`/`#isNavigating` re-check, `:465-474`) —
    // that deferral belongs to Q1773, not this position: the hook
    // delegates synchronously and returns. Rapid consecutive
    // invocations each trigger an immediate delegation — no
    // coalescing at this position.
    let counter = RefCell::new(0);
    for _ in 0..50 {
        on_view_close(|| counter_seam(&counter));
    }
    assert_eq!(*counter.borrow(), 50);
}

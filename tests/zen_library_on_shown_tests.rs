// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::on_shown;
use std::cell::RefCell;

/// Counting seam — the width update as an observable side effect.
fn counter_seam(counter: &RefCell<u32>) {
    *counter.borrow_mut() += 1;
}

#[test]
fn unit_single_delegation() {
    // The unit: one invocation ⇒ exactly one width-update call.
    let counter = RefCell::new(0);
    on_shown(|| counter_seam(&counter));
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
            on_shown(|| counter_seam(&counter));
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
        on_shown(|| counter_seam(&first));
        on_shown(|| counter_seam(&second));
    }
    assert_eq!(*first.borrow(), *second.borrow());
    // A fourth invocation on a used counter still adds exactly one.
    on_shown(|| counter_seam(&first));
    assert_eq!(*first.borrow(), 4);
}

#[test]
fn edge_zero_and_single_invocation() {
    // Zero invocations ⇒ zero calls.
    let counter = RefCell::new(0);
    assert_eq!(*counter.borrow(), 0);
    // One invocation ⇒ exactly one call — no batching, no warm-up.
    on_shown(|| counter_seam(&counter));
    assert_eq!(*counter.borrow(), 1);
}

#[test]
fn security_side_effects_passthrough_exactly_once() {
    // A seam with an observable side effect (ordered recording): the
    // unit passes the effect through exactly once per invocation, in
    // order — no duplication, no reordering, no swallowing.
    let log: RefCell<Vec<u32>> = RefCell::new(Vec::new());
    for i in 0..5u32 {
        on_shown(|| log.borrow_mut().push(i));
    }
    assert_eq!(*log.borrow(), vec![0, 1, 2, 3, 4]);
    // A seam that panics internally is the seam's business; the unit
    // adds no wrapping that would change its propagation (compile-time
    // pin: the seam is called directly, no catch/unwind layer here).
}

#[test]
fn family_divergent_canonical_single_seam_pin() {
    // Family pin: this port is the canonical Q1691 position of the
    // divergent `onShown` family (sisters Q1516/Q1657/Q1647 keep their
    // own shapes — WeakSet reset + requestUpdate, route re-snapshot,
    // async fade — none of which appear here). The contract: exactly
    // one seam parameter — the width update — and nothing else; the
    // function body cannot reach a second collaborator.
    let counter = RefCell::new(0);
    on_shown(|| counter_seam(&counter));
    on_shown(|| counter_seam(&counter));
    // Two invocations, two calls — one call each, never two.
    assert_eq!(*counter.borrow(), 2);
}

#[test]
fn edge_no_debounce_coalescing() {
    // Rapid consecutive invocations each trigger an immediate call —
    // no debouncing or coalescing at this position (the sizing timer
    // and the hidden-hook cleanup belong to other positions, `:220-224`
    // and `:112`).
    let counter = RefCell::new(0);
    for _ in 0..50 {
        on_shown(|| counter_seam(&counter));
    }
    assert_eq!(*counter.borrow(), 50);
}

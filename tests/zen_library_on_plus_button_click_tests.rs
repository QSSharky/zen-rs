// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::on_plus_button_click;
use std::cell::RefCell;

/// Counting seam — the workspace-creation opener as an observable
/// side effect.
fn counter_seam(counter: &RefCell<u32>) {
    *counter.borrow_mut() += 1;
}

#[test]
fn unit_single_delegation() {
    // The unit: one invocation ⇒ exactly one opener call.
    let counter = RefCell::new(0);
    on_plus_button_click(|| counter_seam(&counter));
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
            on_plus_button_click(|| counter_seam(&counter));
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
        on_plus_button_click(|| counter_seam(&first));
        on_plus_button_click(|| counter_seam(&second));
    }
    assert_eq!(*first.borrow(), *second.borrow());
    // A fourth invocation on a used counter still adds exactly one.
    on_plus_button_click(|| counter_seam(&first));
    assert_eq!(*first.borrow(), 4);
}

#[test]
fn edge_zero_and_single_invocation() {
    // Zero invocations ⇒ zero calls.
    let counter = RefCell::new(0);
    assert_eq!(*counter.borrow(), 0);
    // One invocation ⇒ exactly one call — no batching, no warm-up.
    on_plus_button_click(|| counter_seam(&counter));
    assert_eq!(*counter.borrow(), 1);
}

#[test]
fn security_side_effects_passthrough_exactly_once() {
    // A seam with an observable side effect (ordered recording): the
    // unit passes the effect through exactly once per invocation, in
    // order — no duplication, no reordering, no swallowing. The seam
    // returning a value is not the unit's business (the original's
    // call result is discarded at `:1115` — the handler returns
    // nothing).
    let log: RefCell<Vec<u32>> = RefCell::new(Vec::new());
    for i in 0..5u32 {
        on_plus_button_click(|| log.borrow_mut().push(i));
    }
    assert_eq!(*log.borrow(), vec![0, 1, 2, 3, 4]);
}

#[test]
fn family_single_row_and_consumer_binding_pin() {
    // Family pin: the queue holds exactly one row with the name
    // `onPlusButtonClick` (Q1736) — no sisters; the port is the
    // canonical position.
    // Consumer pin: the click binding `@click=${this.#onPlusButtonClick}`
    // (`:1123`) passes the handler reference itself; each click
    // invokes it once. Reproducing the consumer's shape: two clicks
    // (two invocations) ⇒ two calls.
    let counter = RefCell::new(0);
    let handler = || counter_seam(&counter);
    handler(); // first click
    handler(); // second click
    on_plus_button_click(handler);
    // Two direct invocations plus one through the unit ⇒ three.
    assert_eq!(*counter.borrow(), 3);
}

#[test]
fn edge_no_async_await_at_this_position() {
    // The seam target is async (`openWorkspaceCreation` is declared
    // `async`, Q2652) but the handler discards the result — the port
    // stays synchronous at this position (the `impl Fn()` seam cannot
    // carry a future; the original's fire-and-forget shape is
    // preserved: call and return). Rapid consecutive invocations each
    // trigger an immediate call — no coalescing at this position.
    let counter = RefCell::new(0);
    for _ in 0..50 {
        on_plus_button_click(|| counter_seam(&counter));
    }
    assert_eq!(*counter.borrow(), 50);
}

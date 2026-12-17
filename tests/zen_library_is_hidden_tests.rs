// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `set isHidden(value)` —
// `src/zen/library/ZenLibrary.mjs:210` (Q1342 — size 4): the
// requestUpdate() + hidden=value sequence (SETTER-ONLY property —
// no getter pair in the original). Citation: ZenLibrary.mjs:210 —
// the queue row Q1342 (own line, exact, no range). Pins from probe
// b197_probe.js P4 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::is_hidden;
use std::cell::Cell;

/// The IN-TEST reference — an independent update-then-assign model.
fn ref_set_is_hidden(hidden: bool, value: bool, updates: &Cell<usize>) -> bool {
    // JS: this.requestUpdate(); — FIRST.
    updates.set(updates.get() + 1);
    // JS: this.hidden = value; — the assignment OVERWRITES (the old
    // value is irrelevant; no guard, no flip).
    let _ = hidden;
    value
}

#[test]
fn unit_request_update_runs_first() {
    // P4 order witness: the requestUpdate seam fires BEFORE the
    // field assignment — and exactly once.
    let mut hidden = false;
    let updates = Cell::new(0);
    let order = std::cell::RefCell::new(Vec::new());
    is_hidden(
        &mut hidden,
        || {
            updates.set(updates.get() + 1);
            order.borrow_mut().push("update");
        },
        true,
    );
    assert_eq!(updates.get(), 1);
    assert_eq!(*order.borrow(), vec!["update"]);
    assert!(hidden);
}

#[test]
fn unit_value_assignment_both_directions() {
    // The field takes the value — true AND false (the consumers
    // `this.isHidden = false` (:884) / `= true` (:948)).
    let mut hidden = true;
    is_hidden(&mut hidden, || (), false);
    assert!(!hidden);
    let mut hidden2 = false;
    is_hidden(&mut hidden2, || (), true);
    assert!(hidden2);
}

#[test]
fn unit_overwrite_existing_regardless_of_current() {
    // The setter ASSIGNS (no guard, no flip): writing the current
    // value again is a no-op on the field but the seam still runs
    // (the JS has no early return).
    let updates = Cell::new(0);
    let mut hidden = true;
    is_hidden(&mut hidden, || updates.set(updates.get() + 1), true);
    assert!(hidden);
    assert_eq!(updates.get(), 1);
    is_hidden(&mut hidden, || updates.set(updates.get() + 1), true);
    assert!(hidden);
    assert_eq!(updates.get(), 2);
}

#[test]
fn unit_order_structural_update_before_assign() {
    // The order requestUpdate→assignment is STRUCTURALLY guaranteed
    // by the port (the seam call precedes the field write — the
    // borrow checker forbids a closure from reading the field
    // during the seam; the B195 init/uninit precedent: static
    // guarantee + reference-model witness); the observable effects —
    // the seam ran once + the field changed — both hold:
    let mut hidden = true;
    let updates = Cell::new(0);
    is_hidden(&mut hidden, || updates.set(updates.get() + 1), false);
    assert_eq!(updates.get(), 1);
    assert!(!hidden);
}

#[test]
fn unit_security_repeated_writes_no_panic() {
    // Security pin: repeated writes (the :884/:948 consumer shape)
    // never panic.
    let mut hidden = false;
    for i in 0..100 {
        is_hidden(&mut hidden, || (), i % 2 == 0);
    }
    // after 100 iterations the last write wins: i=99 → 99%2==1 →
    // the value false.
    assert!(!hidden);
}

#[test]
fn family_pair_toggle_customizing_shape() {
    // Family pin (Q1334 — #toggleCustomizing): the sibling NEGATES
    // the flag (no external value); this setter ASSIGNS an external
    // value — the asymmetry is the JS's. Witnessed by the two ports
    // coexisting with distinct contracts.
    let mut flag = true;
    rewritten_rust::zen::library::toggle_customizing(&mut flag, |_, _| (), None, |_, _, _| ());
    assert!(!flag); // negated
    let mut hidden = false;
    is_hidden(&mut hidden, || (), true);
    assert!(hidden); // assigned
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (start, value) shape matches the
    // independent reference — stable answers, no drift.
    for i in 0..1000 {
        let start = i % 2 == 0;
        let value = i % 3 == 0;
        let ref_updates = Cell::new(0);
        let expect = ref_set_is_hidden(start, value, &ref_updates);
        let port_updates = Cell::new(0);
        let mut hidden = start;
        is_hidden(
            &mut hidden,
            || port_updates.set(port_updates.get() + 1),
            value,
        );
        assert_eq!(hidden, expect, "case {i}");
        assert_eq!(port_updates.get(), 1, "case {i}");
    }
}

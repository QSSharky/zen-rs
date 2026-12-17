// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#onPointerMove(event)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:882`
// (Q1757 — size 7): `if (this.#dragIndex === -1) { return; }
// this.#lastPointerX = event.clientX; this.#updateDrag();` — the
// STRICT -1 sentinel guard + the write → update order. Citation:
// ZenLibrarySpacesSection.mjs:882 — the queue row Q1757 (own line,
// exact, no range). Pins from probe b214_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::{on_pointer_move, on_rename_key_down};
use std::cell::RefCell;

/// The IN-TEST reference — an independent sentinel model.
fn ref_pointer_move(client_x: f64, drag_index: i64) -> Vec<String> {
    // JS: the -1 sentinel guard, then write → update.
    if drag_index == -1 {
        return Vec::new();
    }
    vec![format!("write:{client_x}"), "update".to_string()]
}

fn run(order: &RefCell<Vec<String>>, client_x: f64, drag_index: i64) {
    on_pointer_move(
        client_x,
        drag_index,
        |x| order.borrow_mut().push(format!("write:{x}")),
        || order.borrow_mut().push("update".to_string()),
    );
}

#[test]
fn unit_sentinel_minus_one_silent() {
    // P2: the -1 sentinel → ZERO legs (the strict guard).
    let order = RefCell::new(Vec::new());
    run(&order, 5.0, -1);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_zero_runs() {
    // P2: 0 is NOT the sentinel → the full path runs.
    let order = RefCell::new(Vec::new());
    run(&order, 5.0, 0);
    assert_eq!(
        *order.borrow(),
        vec!["write:5".to_string(), "update".to_string()]
    );
}

#[test]
fn unit_minus_two_runs() {
    // P2 STRICTNESS: -2 is NOT the sentinel (only -1 is).
    let order = RefCell::new(Vec::new());
    run(&order, 1.0, -2);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn unit_float_client_x_verbatim() {
    // The float clientX forwards verbatim (7.5 → "write:7.5").
    let order = RefCell::new(Vec::new());
    run(&order, 7.5, 3);
    assert_eq!(order.borrow()[0], "write:7.5");
}

#[test]
fn unit_order_write_then_update() {
    // The order witness: the clientX write FIRST, the updateDrag
    // delegation SECOND.
    let order = RefCell::new(Vec::new());
    run(&order, 2.0, 1);
    assert_eq!(
        *order.borrow(),
        vec!["write:2".to_string(), "update".to_string()]
    );
}

#[test]
fn unit_each_leg_exactly_once() {
    // One call in — one write + one update (no duplication).
    let writes = std::cell::Cell::new(0);
    let updates = std::cell::Cell::new(0);
    on_pointer_move(
        1.0,
        4,
        |_| writes.set(writes.get() + 1),
        || updates.set(updates.get() + 1),
    );
    assert_eq!(writes.get(), 1);
    assert_eq!(updates.get(), 1);
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: the extreme clientX + the i64::MIN index (NOT
    // the sentinel) → the full path runs cleanly.
    let order = RefCell::new(Vec::new());
    run(&order, f64::MAX, i64::MIN);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn family_pair_strict_comparison_gates() {
    // Family pin: the STRICT-comparison gates — the B213
    // on_rename_key_down gates on the EXACT key literals (any
    // other key silent); this port gates on the EXACT -1 index
    // (any other index runs); witness: both ports use strict
    // equality as the leg gate, with different silent-vs-run
    // defaults.
    let key_legs = std::cell::Cell::new(0);
    on_rename_key_down(
        "Tab",
        || key_legs.set(key_legs.get() + 1),
        || key_legs.set(key_legs.get() + 1),
    );
    assert_eq!(key_legs.get(), 0, "key gate: unknown key silent");
    let order = RefCell::new(Vec::new());
    run(&order, 1.0, -2);
    assert_eq!(order.borrow().len(), 2, "index gate: -2 runs");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%2 spread covers
    // the sentinel vs the running index).
    for i in 0..1000 {
        let client_x = i as f64 % 7.0;
        let drag_index = if i % 2 == 0 { -1 } else { i as i64 };
        let expect = ref_pointer_move(client_x, drag_index);
        let order = RefCell::new(Vec::new());
        run(&order, client_x, drag_index);
        assert_eq!(*order.borrow(), expect, "case {i}");
    }
}

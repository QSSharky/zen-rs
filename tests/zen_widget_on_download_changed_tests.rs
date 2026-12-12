// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::library::on_download_changed;

#[test]
fn unit_change_dispatches_one_update() {
    // `:510-512`: `this.#update();` — one dispatch per change event.
    let count = Cell::new(0usize);
    on_download_changed(&|| count.set(count.get() + 1));
    assert_eq!(count.get(), 1);
}

#[test]
fn unit_repeated_changes_dispatch_repeatedly() {
    // The handler carries no dedup guard — the body is the bare call.
    let count = Cell::new(0usize);
    for _ in 0..3 {
        on_download_changed(&|| count.set(count.get() + 1));
    }
    assert_eq!(count.get(), 3);
}

#[test]
fn edge_the_target_sees_no_arguments() {
    // The delegation is zero-argument (the `#update` signature,
    // `:522`); the target's own state rides in its capture, not
    // through the unit.
    let flag = Cell::new(false);
    on_download_changed(&|| flag.set(true));
    assert!(flag.get());
}

#[test]
fn edge_a_side_gate_inside_the_target_still_decides() {
    // The `#update` gate's `#inBatch` guard (`:526`) is the target's
    // concern: the unit forwards unconditionally; the target decides.
    let in_batch = Cell::new(true);
    let dispatched = Cell::new(false);
    on_download_changed(&|| {
        if !in_batch.get() {
            dispatched.set(true);
        }
    });
    assert!(!dispatched.get()); // batch active — the gate suppresses

    let open = Cell::new(false);
    let dispatched_open = Cell::new(false);
    on_download_changed(&|| {
        if !open.get() {
            dispatched_open.set(true);
        }
    });
    assert!(dispatched_open.get()); // no batch — the gate passes
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference: a direct call of the target — the dispatch
    // counts must match over repeated events.
    fn reference_dispatch(update: &dyn Fn()) {
        update();
    }
    let unit_count = Cell::new(0usize);
    let reference_count = Cell::new(0usize);
    for _ in 0..5 {
        on_download_changed(&|| unit_count.set(unit_count.get() + 1));
        reference_dispatch(&|| reference_count.set(reference_count.get() + 1));
    }
    assert_eq!(unit_count.get(), reference_count.get());
    assert_eq!(unit_count.get(), 5);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // The unit takes no arguments at all: the inert payload table
    // (`<script>`, `javascript:`, `; rm -rf /`) has no surface — the
    // zero-argument target signature pins it. Recorded, not dropped.
    let count = Cell::new(0usize);
    for _payload in ["<script>", "javascript:", "; rm -rf /"] {
        on_download_changed(&|| count.set(count.get() + 1));
    }
    assert_eq!(count.get(), 3);
}

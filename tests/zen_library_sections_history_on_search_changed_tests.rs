// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onSearchChanged()` —
// `src/zen/library/sections/ZenLibraryHistorySection.mjs:328`
// (Q1602 — size 3): the history-section search-changed handler —
// ONE delegation dispatch into `#resetAndFetch` (ported in the
// SAME batch — Q1605), NO return value.
// Citation: ZenLibraryHistorySection.mjs:328 — the queue row Q1602
// (own line, exact, no range). Siblings (name-only — the B169
// audit lesson): the boosts/space-routing twins (Q1513/Q1685), the
// downloads limit-reset variant (Q1534), the base empty hook
// (Q1661) — their own binaries; the batch-sibling reset routine
// (Q1605 — its own binary).
// Pins from probe b189_probe.js P3/IO/Purity (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::history::on_search_changed;
use std::cell::Cell;

/// The IN-TEST reference — an independent dispatch-counter model.
fn ref_handler(dispatches: &Cell<usize>) {
    dispatches.set(dispatches.get() + 1);
}

#[test]
fn unit_one_delegation_per_call() {
    // P3: EXACTLY ONE delegation dispatch per search change.
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    on_search_changed(&bump);
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_no_return_value() {
    // P3: the JS expression evaluates to undefined — the port
    // returns `()` (the type-level pin: binding the call as ()
    // compiles, or the port grew a value).
    let r: () = on_search_changed(&|| {});
    let _ = r;
}

#[test]
fn unit_dispatch_tracks_calls() {
    // P3: per-call, NOT per-section — the count tracks every call.
    let dispatches = Cell::new(0usize);
    for _ in 0..100 {
        let bump = || dispatches.set(dispatches.get() + 1);
        on_search_changed(&bump);
    }
    assert_eq!(dispatches.get(), 100);
}

#[test]
fn unit_reference_equivalence() {
    // The port's dispatch count equals the IN-TEST reference's.
    let port = Cell::new(0usize);
    let reference = Cell::new(0usize);
    for _ in 0..50 {
        let bump = || port.set(port.get() + 1);
        on_search_changed(&bump);
        ref_handler(&reference);
    }
    assert_eq!(port.get(), reference.get());
    assert_eq!(port.get(), 50);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the count tracks calls exactly (the
    // port holds no state, no ordering dependence).
    let dispatches = Cell::new(0usize);
    for i in 0..1000 {
        let bump = || dispatches.set(dispatches.get() + 1);
        on_search_changed(&bump);
        assert_eq!(dispatches.get(), i as usize + 1);
    }
}

#[test]
fn unit_integration_with_reset_and_fetch() {
    // IO (probe): the FULL chain — the search-changed handler
    // delegates into the batch-sibling reset routine (Q1605 —
    // same batch), which resets the pair and dispatches fetch
    // exactly once.
    use rewritten_rust::zen::library::sections::history::{reset_and_fetch, HistoryResetState};
    let state = Cell::new(HistoryResetState {
        limit: 250,
        exhausted: true,
    });
    let fetches = Cell::new(0usize);
    let delegate = || {
        let current = state.get();
        state.set(reset_and_fetch(current, &|| {
            fetches.set(fetches.get() + 1);
        }));
    };
    on_search_changed(&delegate);
    assert_eq!(state.get().limit, 100);
    assert_eq!(state.get().exhausted, false);
    assert_eq!(fetches.get(), 1);
}

#[test]
fn unit_family_shape_one_dispatch() {
    // FAMILY (shape-only — the B169 audit lesson): the B177
    // ONE-dispatch precedent (on_download_changed — full-path
    // sibling) shares the shape: one injected dispatch per call.
    let port = Cell::new(0usize);
    let twin = Cell::new(0usize);
    for _ in 0..10 {
        let bump_a = || port.set(port.get() + 1);
        let bump_b = || twin.set(twin.get() + 1);
        on_search_changed(&bump_a);
        rewritten_rust::zen::library::sections::downloads::on_download_changed(&bump_b);
    }
    assert_eq!(port.get(), twin.get());
    assert_eq!(port.get(), 10);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port takes ONLY the seam closure — no data
    // path exists; the closure receives NOTHING (the `&dyn Fn()`
    // shape is the pin: if the port grew a data argument, the
    // zero-argument closure below would not compile). No DOM, no
    // FFI beyond the single injected dispatch, no panic.
    let ran = Cell::new(false);
    on_search_changed(&|| ran.set(true));
    assert!(ran.get());
}

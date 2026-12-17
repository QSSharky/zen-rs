// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#scheduleUpdate()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:181`
// (Q1542 — size 5): the download-list-section private
// render-schedule guard — the dispatch is SUPPRESSED while a batch
// is in flight (`!#inBatch`), ONE dispatch otherwise, NO return
// value. Citation: ZenLibraryDownloadsSection.mjs:181 — the queue
// row Q1542 (own line, exact, no range). CALLED BY: the
// download-change handler (Q1540 — same file, already ported).
// Siblings (name-only — the B169 audit lesson): the batch-state
// handlers (Q1537/Q1538 — their own binaries). Pins from probe
// b190_probe.js P2/IO/Purity (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::{
    on_download_changed, schedule_update, DownloadsBatchState,
};
use std::cell::Cell;

/// The IN-TEST reference — an independent guard model.
fn ref_guard(in_batch: bool, dispatches: &Cell<usize>) {
    if !in_batch {
        dispatches.set(dispatches.get() + 1);
    }
}

#[test]
fn unit_suppressed_in_batch() {
    // P2: in_batch=true → ZERO dispatches (the guard suppresses).
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    schedule_update(DownloadsBatchState { in_batch: true }, &bump);
    assert_eq!(dispatches.get(), 0);
}

#[test]
fn unit_dispatch_outside_batch() {
    // P2: in_batch=false → EXACTLY ONE dispatch.
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    schedule_update(DownloadsBatchState { in_batch: false }, &bump);
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_no_return_value() {
    // D2 (the B177 precedent): the JS body evaluates to undefined —
    // the port returns `()` (the type-level pin).
    let r: () = schedule_update(DownloadsBatchState { in_batch: false }, &|| {});
    let _ = r;
}

#[test]
fn unit_reference_equivalence() {
    // The port's dispatch pattern equals the IN-TEST reference's.
    let port = Cell::new(0usize);
    let reference = Cell::new(0usize);
    for in_batch in [true, false, true, false] {
        let bump = || port.set(port.get() + 1);
        schedule_update(DownloadsBatchState { in_batch }, &bump);
        ref_guard(in_batch, &reference);
    }
    assert_eq!(port.get(), reference.get());
    assert_eq!(port.get(), 2, "only the two false-flags dispatch");
}

#[test]
fn unit_state_untouched() {
    // D1: the guard READS the flag only — the carrier value passes
    // through unchanged (Copy — the pin is that the port cannot
    // mutate anything observable).
    let state = DownloadsBatchState { in_batch: true };
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    schedule_update(state, &bump);
    assert!(state.in_batch, "flag unchanged");
    assert_eq!(dispatches.get(), 0);
}

#[test]
fn unit_family_called_by_on_download_changed() {
    // Family (Q1540 — same file): the download-change handler
    // injects THIS position as its seam — one change event → one
    // guard pass → one dispatch (outside a batch).
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    for _ in 0..10 {
        on_download_changed(&|| schedule_update(DownloadsBatchState { in_batch: false }, &bump));
    }
    assert_eq!(dispatches.get(), 10);
    // ...and INSIDE a batch the same chain is suppressed.
    let suppressed = Cell::new(0usize);
    let bump2 = || suppressed.set(suppressed.get() + 1);
    on_download_changed(&|| schedule_update(DownloadsBatchState { in_batch: true }, &bump2));
    assert_eq!(suppressed.get(), 0);
}

#[test]
fn unit_family_io_chain_batch_guards_dispatch() {
    // IO-chain (probe IO): batch ON → suppressed; batch OFF →
    // dispatched — the guard tracks the batch-state family
    // (Q1537/Q1538 carriers).
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    let on = DownloadsBatchState { in_batch: true };
    let off = DownloadsBatchState { in_batch: false };
    schedule_update(on, &bump);
    assert_eq!(dispatches.get(), 0, "on: suppressed");
    schedule_update(off, &bump);
    assert_eq!(dispatches.get(), 1, "off: dispatched");
    schedule_update(on, &bump);
    schedule_update(off, &bump);
    assert_eq!(dispatches.get(), 2, "pattern repeats");
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds alternating flags — the count tracks the
    // guard exactly (the port holds no state).
    let dispatches = Cell::new(0usize);
    for i in 0..1000 {
        let bump = || dispatches.set(dispatches.get() + 1);
        schedule_update(
            DownloadsBatchState {
                in_batch: i % 2 == 0,
            },
            &bump,
        );
        // even flags (in_batch=true) suppress; odd flags dispatch —
        // after round i the count is the odd numbers in 0..=i.
        assert_eq!(dispatches.get(), (i + 1) / 2);
    }
    assert_eq!(dispatches.get(), 500);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the seam closure receives NOTHING (the `&dyn Fn()`
    // shape is the pin). No DOM, no FFI beyond the single injected
    // dispatch, no panic.
    let ran = Cell::new(false);
    schedule_update(DownloadsBatchState { in_batch: false }, &|| ran.set(true));
    assert!(ran.get());
}

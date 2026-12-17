// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onDownloadChanged()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:166`
// (Q1540 — size 3): the download-list-section change handler — ONE
// schedule dispatch per change event, NO return value.
// Citation: ZenLibraryDownloadsSection.mjs:166 — the queue row
// Q1540 (own line, exact, no range). Siblings (name-only — the
// B169 audit lesson): the widget-side twin (Q1490 — its own
// binary) and the batch-start/file members (their own binaries).
// Pins from probe b177_probe.js D2/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::on_download_changed;
use std::cell::Cell;

/// The IN-TEST reference — an independent dispatch-counter model.
fn ref_changed(dispatches: &Cell<usize>) {
    dispatches.set(dispatches.get() + 1);
}

#[test]
fn unit_one_dispatch_per_call() {
    // D2: EXACTLY ONE schedule dispatch per change event.
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    on_download_changed(&bump);
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_no_return_value() {
    // D2: the JS expression evaluates to undefined — the port
    // returns `()` (the type-level pin: binding the call as ()
    // compiles, or the port grew a value).
    let r: () = on_download_changed(&|| {});
    let _ = r;
}

#[test]
fn unit_dispatch_tracks_calls() {
    // D2: per-call, NOT per-batch — the count tracks every call.
    let dispatches = Cell::new(0usize);
    for _ in 0..100 {
        let bump = || dispatches.set(dispatches.get() + 1);
        on_download_changed(&bump);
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
        on_download_changed(&bump);
        ref_changed(&reference);
    }
    assert_eq!(port.get(), reference.get());
    assert_eq!(port.get(), 50);
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 rounds — the count tracks calls exactly.
    let dispatches = Cell::new(0usize);
    for i in 0..1000 {
        let bump = || dispatches.set(dispatches.get() + 1);
        on_download_changed(&bump);
        assert_eq!(dispatches.get(), i as usize + 1);
    }
}

#[test]
fn unit_family_interleaving_never_crosses() {
    // P-T2: adversarial interleaving with the section's OTHER two
    // members (full-path sibling calls — the B174/B175 precedent) —
    // the dispatch count, the flip answer and the constructed path
    // stay independent (no cross-talk).
    use rewritten_rust::zen::library::sections::downloads as sib;
    use std::cell::RefCell;
    let dispatches = Cell::new(0usize);
    let last_path = RefCell::new(String::new());
    for i in 0..100 {
        let bump = || dispatches.set(dispatches.get() + 1);
        on_download_changed(&bump);
        let flip = sib::on_download_batch_starting(sib::DownloadsBatchState {
            in_batch: i % 2 == 0,
        });
        assert!(flip.in_batch);
        let tag = sib::file(
            |p: &str| {
                *last_path.borrow_mut() = p.to_string();
                i
            },
            sib::DownloadPathRow {
                target: sib::DownloadTargetPath {
                    path: format!("p{i}"),
                },
            },
        );
        assert_eq!(dispatches.get(), i as usize + 1);
        assert_eq!(tag, i);
        assert_eq!(*last_path.borrow(), format!("p{i}"));
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port takes ONLY the seam closure — no data
    // path exists; the closure receives NOTHING (the `&dyn Fn()`
    // shape is the pin: if the port grew a data argument, the
    // zero-argument closure below would not compile). No DOM, no
    // FFI beyond the single injected dispatch, no panic.
    let ran = Cell::new(false);
    on_download_changed(&|| ran.set(true));
    assert!(ran.get());
}

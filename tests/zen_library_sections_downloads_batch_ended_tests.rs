// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onDownloadBatchEnded()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:150`
// (Q1538 — size 5): the download-list-section batch-end handler —
// `#inBatch` + `#loaded` BOTH TOTAL flips + ONE render-schedule
// dispatch (`requestUpdate` — MozLitElement base, host-side seam).
// Citation: ZenLibraryDownloadsSection.mjs:150 — the queue row Q1538
// (own line, exact, no range). Sibling (name-only — the B169 audit
// lesson): the batch-starting handler (Q1537 —
// zen_library_sections_downloads_batch_starting_tests.rs;
// AS-contrast pin below). Pins from probe b190_probe.js P1/AS/IO/
// Purity (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::sections::downloads::{
    on_download_batch_ended, on_download_batch_starting, schedule_update, DownloadsBatchEndState,
    DownloadsBatchState,
};
use std::cell::Cell;

/// The IN-TEST reference — an independent batch-end model (the two
/// literals are written HERE, not imported).
fn ref_batch_ended(in_batch: bool, loaded: bool, dispatches: &Cell<usize>) -> (bool, bool) {
    dispatches.set(dispatches.get() + 1);
    let _ = (in_batch, loaded);
    (false, true)
}

#[test]
fn unit_total_flips_from_all_combos() {
    // P1: from EVERY initial combo — in_batch true→false AND
    // false→false; loaded false→true AND true→true (TOTAL flips).
    for in_batch in [true, false] {
        for loaded in [true, false] {
            let dispatches = Cell::new(0usize);
            let bump = || dispatches.set(dispatches.get() + 1);
            let out = on_download_batch_ended(DownloadsBatchEndState { in_batch, loaded }, &bump);
            assert!(!out.in_batch, "in_batch {in_batch}");
            assert!(out.loaded, "loaded {loaded}");
            assert_eq!(dispatches.get(), 1, "combo {in_batch}/{loaded}");
        }
    }
}

#[test]
fn unit_one_dispatch_per_call() {
    // P1: EXACTLY ONE render-schedule dispatch per call.
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    on_download_batch_ended(
        DownloadsBatchEndState {
            in_batch: true,
            loaded: false,
        },
        &bump,
    );
    assert_eq!(dispatches.get(), 1);
}

#[test]
fn unit_input_untouched_d1() {
    // D1 (probe P1): the incoming slot is NOT mutated — the answer
    // is a NEW state (the B177 precedent).
    let input = DownloadsBatchEndState {
        in_batch: true,
        loaded: false,
    };
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    let out = on_download_batch_ended(input, &bump);
    assert!(input.in_batch, "input in_batch untouched");
    assert!(!input.loaded, "input loaded untouched");
    assert!(!out.in_batch && out.loaded, "answer is new");
}

#[test]
fn unit_reference_equivalence() {
    // The port's flips + dispatch count equal the IN-TEST
    // reference's, for every combo.
    let port = Cell::new(0usize);
    let reference = Cell::new(0usize);
    for in_batch in [true, false] {
        for loaded in [true, false] {
            let bump = || port.set(port.get() + 1);
            let out = on_download_batch_ended(DownloadsBatchEndState { in_batch, loaded }, &bump);
            let (r_in, r_loaded) = ref_batch_ended(in_batch, loaded, &reference);
            assert_eq!((out.in_batch, out.loaded), (r_in, r_loaded));
        }
    }
    assert_eq!(port.get(), reference.get());
    assert_eq!(port.get(), 4);
}

#[test]
fn unit_family_contrast_batch_starting() {
    // AS-contrast (probe AS): the batch-STARTING handler (Q1537 —
    // full-path sibling) sets in_batch TRUE, leaves loaded UNTOUCHED
    // and dispatches NOTHING — the ended handler differs on all
    // three counts.
    let start = on_download_batch_starting(DownloadsBatchState { in_batch: false });
    assert!(start.in_batch, "starting flips in_batch true");
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    let ended = on_download_batch_ended(
        DownloadsBatchEndState {
            in_batch: start.in_batch,
            loaded: false,
        },
        &bump,
    );
    assert!(!ended.in_batch, "ended flips back");
    assert!(ended.loaded, "ended sets loaded (starting cannot)");
    assert_eq!(dispatches.get(), 1, "ended dispatches (starting does not)");
}

#[test]
fn unit_family_io_chain_batch_guards_dispatch() {
    // IO-chain (probe IO): starting → the scheduleUpdate guard
    // (Q1542) SUPPRESSES the dispatch; ended → the guard DISPATCHES
    // (the batch is over). The chain closes inside the family.
    let dispatches = Cell::new(0usize);
    let bump = || dispatches.set(dispatches.get() + 1);
    let st = on_download_batch_starting(DownloadsBatchState { in_batch: false });
    schedule_update(
        DownloadsBatchState {
            in_batch: st.in_batch,
        },
        &bump,
    );
    assert_eq!(dispatches.get(), 0, "suppressed while batching");
    let ended = on_download_batch_ended(
        DownloadsBatchEndState {
            in_batch: st.in_batch,
            loaded: false,
        },
        &bump,
    );
    assert_eq!(dispatches.get(), 1, "ended dispatches");
    schedule_update(
        DownloadsBatchState {
            in_batch: ended.in_batch,
        },
        &bump,
    );
    assert_eq!(dispatches.get(), 2, "after the batch the guard passes");
}

#[test]
fn unit_literal_loaded_always_true() {
    // The `#loaded` answer is the literal true from EVERY input —
    // the flip is TOTAL (probe P1).
    for in_batch in [true, false] {
        for loaded in [true, false] {
            let dispatches = Cell::new(0usize);
            let bump = || dispatches.set(dispatches.get() + 1);
            let out = on_download_batch_ended(DownloadsBatchEndState { in_batch, loaded }, &bump);
            assert!(out.loaded);
        }
    }
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the flips and the dispatch count are
    // exact every round (the port holds no state).
    let dispatches = Cell::new(0usize);
    for i in 0..1000 {
        let bump = || dispatches.set(dispatches.get() + 1);
        let out = on_download_batch_ended(
            DownloadsBatchEndState {
                in_batch: true,
                loaded: false,
            },
            &bump,
        );
        assert!(!out.in_batch && out.loaded);
        assert_eq!(dispatches.get(), i as usize + 1);
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the seam closure receives NOTHING (the `&dyn Fn()`
    // shape is the pin). No DOM, no FFI beyond the single injected
    // dispatch, no panic.
    let ran = Cell::new(false);
    on_download_batch_ended(
        DownloadsBatchEndState {
            in_batch: true,
            loaded: false,
        },
        &|| ran.set(true),
    );
    assert!(ran.get());
}

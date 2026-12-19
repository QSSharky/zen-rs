// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onDownloadBatchEnded()` —
// `src/zen/library/ZenLibraryWidget.sys.mjs:488` (Q1488 — size
// 5): `this.#inBatch = false; this.#loaded = true; this.#update();`
// — BOTH TOTAL flips + ONE update dispatch (the Q1490 update-seam
// precedent). Citation: ZenLibraryWidget.sys.mjs:488 — the queue
// row Q1488 (own line, exact, no range). Pins from probe
// b338_probe.js BE1-BE6 (Node host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::library::widget::{
    on_download_batch_ended, on_download_batch_starting, BatchEndState, DownloadBatchState,
};
use std::cell::RefCell;

fn run_batch_ended(state: BatchEndState, update: &dyn Fn()) -> BatchEndState {
    on_download_batch_ended(state, update)
}

/// The IN-TEST reference — an independent total-flip model: the
/// batch-end transition lands on (false, true) from EVERY combo.
fn ref_batch_ended() -> BatchEndState {
    BatchEndState {
        in_batch: false,
        loaded: true,
    }
}

#[test]
fn unit_main_behavior() {
    // BE1: (true, false) -> (false, true); update exactly once.
    let updates = RefCell::new(0u32);
    let res = run_batch_ended(
        BatchEndState {
            in_batch: true,
            loaded: false,
        },
        &|| *updates.borrow_mut() += 1,
    );
    assert_eq!(res.in_batch, false);
    assert_eq!(res.loaded, true);
    assert_eq!(*updates.borrow(), 1);
}

#[test]
fn unit_total_flip_matrix() {
    // BE2/BE3/BE4: EVERY initial combo lands on (false, true).
    let combos = [
        (false, false),
        (false, true),
        (true, false),
        (true, true),
    ];
    for (in_batch, loaded) in combos {
        let res = run_batch_ended(
            BatchEndState { in_batch, loaded },
            &|| {},
        );
        assert_eq!(res.in_batch, false, "combo ({}, {})", in_batch, loaded);
        assert_eq!(res.loaded, true, "combo ({}, {})", in_batch, loaded);
    }
}

#[test]
fn behavioral_domain_reference() {
    // The reference: the output NEVER depends on the input —
    // (false, true) is the only reachable state.
    let expected = ref_batch_ended();
    for in_batch in [false, true] {
        for loaded in [false, true] {
            let res = run_batch_ended(
                BatchEndState { in_batch, loaded },
                &|| {},
            );
            assert_eq!(res.in_batch, expected.in_batch);
            assert_eq!(res.loaded, expected.loaded);
        }
    }
}

#[test]
fn edge_input_purity() {
    // BE5: the incoming slot UNTOUCHED — the pure transition
    // (Copy semantics: the original variable keeps its values).
    let input = BatchEndState {
        in_batch: true,
        loaded: false,
    };
    let _res = run_batch_ended(input, &|| {});
    assert_eq!(input.in_batch, true);
    assert_eq!(input.loaded, false);
}

#[test]
fn edge_update_exactly_once() {
    // BE6: ONE dispatch per invocation — two invocations, two.
    let updates = RefCell::new(0u32);
    run_batch_ended(
        BatchEndState {
            in_batch: true,
            loaded: false,
        },
        &|| *updates.borrow_mut() += 1,
    );
    run_batch_ended(
        BatchEndState {
            in_batch: false,
            loaded: false,
        },
        &|| *updates.borrow_mut() += 1,
    );
    assert_eq!(*updates.borrow(), 2);
}

#[test]
fn family_contrast_batch_starting() {
    // The Q1487 sibling (on_download_batch_starting — same file,
    // DONE): in_batch true ONLY, NO loaded member, NO update leg
    // (the AS-contrast — the batch-start handler is state-only).
    let updates = RefCell::new(0u32);
    let start = on_download_batch_starting(DownloadBatchState { in_batch: false });
    assert_eq!(start.in_batch, true);
    assert_eq!(*updates.borrow(), 0, "starting has NO dispatch leg");
    // The ended handler on the SAME input family: flip + dispatch.
    let end = run_batch_ended(
        BatchEndState {
            in_batch: true,
            loaded: false,
        },
        &|| *updates.borrow_mut() += 1,
    );
    assert_eq!(end.in_batch, false);
    assert_eq!(end.loaded, true);
    assert_eq!(*updates.borrow(), 1);
}

#[test]
fn purity_1000_calls() {
    // x1000: identical result every call; update every call.
    let updates = RefCell::new(0u32);
    for _ in 0..1000 {
        let res = run_batch_ended(
            BatchEndState {
                in_batch: true,
                loaded: false,
            },
            &|| *updates.borrow_mut() += 1,
        );
        assert_eq!(res.in_batch, false);
        assert_eq!(res.loaded, true);
    }
    assert_eq!(*updates.borrow(), 1000);
}
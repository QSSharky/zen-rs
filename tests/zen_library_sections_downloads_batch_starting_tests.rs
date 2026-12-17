// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onDownloadBatchStarting()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:146`
// (Q1537 — size 3): the download-list-section batch-start flip.
// Citation: ZenLibraryDownloadsSection.mjs:146 — the queue row
// Q1537 (own line, exact, no range). Siblings (name-only — the
// B169 audit lesson): the widget-side twin (Q1487 — its own
// binary) and the batch-end/removed handlers (their own units).
// Pins from probe b177_probe.js D1/P-L/P-T2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::{
    on_download_batch_starting, DownloadsBatchState,
};

/// The IN-TEST reference — an independent model of the TOTAL flip:
/// the answer's flag is constant true regardless of the input
/// (structurally distinct from the port's field overwrite).
fn ref_start(_: bool) -> bool {
    true
}

fn state(in_batch: bool) -> DownloadsBatchState {
    DownloadsBatchState { in_batch }
}

#[test]
fn unit_flip_from_false() {
    // D1: the flag flips false→true — the batch-start transition.
    let out = on_download_batch_starting(state(false));
    assert!(out.in_batch);
}

#[test]
fn unit_idempotent_from_true() {
    // D1: a SECOND start while the flag already holds is
    // idempotent — the flip is total over the domain.
    let out = on_download_batch_starting(state(true));
    assert!(out.in_batch);
}

#[test]
fn unit_input_slot_untouched() {
    // D1 purity: the incoming slot is NOT mutated — the answer is
    // a NEW state; the original binding keeps its value.
    let before = state(false);
    let _answer = on_download_batch_starting(before);
    assert!(!before.in_batch);
}

#[test]
fn unit_reference_equivalence() {
    // The port equals the IN-TEST reference (the constant-true
    // model) across the whole domain.
    for start in [false, true] {
        assert_eq!(
            on_download_batch_starting(state(start)).in_batch,
            ref_start(start)
        );
    }
}

#[test]
fn unit_purity_x1000() {
    // P-L: 1000 rounds — the answer is byte-stable (always true).
    for _ in 0..1000 {
        assert!(on_download_batch_starting(state(false)).in_batch);
    }
}

#[test]
fn unit_family_interleaving_never_crosses() {
    // P-T2: adversarial interleaving with the section's OTHER two
    // members (full-path sibling calls — the B174/B175 precedent) —
    // the flip answer, the dispatch count and the constructed path
    // stay independent (no cross-talk).
    use rewritten_rust::zen::library::sections::downloads as sib;
    use std::cell::{Cell, RefCell};
    let dispatches = Cell::new(0usize);
    let last_path = RefCell::new(String::new());
    for i in 0..100 {
        let flip = on_download_batch_starting(state(i % 2 == 0));
        assert!(flip.in_batch);
        let bump = || dispatches.set(dispatches.get() + 1);
        sib::on_download_changed(&bump);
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
fn security_inert_payloads_have_no_surface() {
    // The carrier's only surface is the `bool` flag: the inert
    // payload table (`<script>`, `javascript:`, `; rm -rf /`) is
    // not representable — pinned by the type. Recorded, not
    // dropped (the widget-twin precedent — name-only).
    let payloads = ["<script>", "javascript:", "; rm -rf /"];
    for _payload in payloads {
        assert!(on_download_batch_starting(state(false)).in_batch);
    }
}

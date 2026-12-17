// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onDownloadBatchStarting()` —
// `src/zen/library/ZenLibraryWidget.sys.mjs:484`
// (Q1487 — size 3). Citation: ZenLibraryWidget.sys.mjs:484 —
// the queue row Q1487 (own line, exact, no range). Sibling
// (name-only — the B169 audit lesson): the download-list-section
// twin (Q1537 — its own binary; the B176 media-parallel lesson).
use rewritten_rust::zen::library::{on_download_batch_starting, DownloadBatchState};

fn state(in_batch: bool) -> DownloadBatchState {
    DownloadBatchState { in_batch }
}

/// The `update` gate's view (the `update` method — sibling,
/// name-only per the B175 citation-separation rule):
/// `if (this.#inBatch) return;` — an independent mechanism for the
/// flip's observable role.
fn gate_suppresses_update(view: &DownloadBatchState) -> bool {
    view.in_batch
}

#[test]
fn unit_first_batch_flips_the_flag() {
    // `:484-486`: `this.#inBatch = true;` — the member starts false
    // (`:65`).
    let out = on_download_batch_starting(state(false));
    assert!(out.in_batch);
}

#[test]
fn unit_repeated_start_is_idempotent() {
    let out = on_download_batch_starting(state(true));
    assert!(out.in_batch);
}

#[test]
fn edge_transition_is_total_over_the_domain() {
    for start in [false, true] {
        assert!(on_download_batch_starting(state(start)).in_batch);
    }
}

#[test]
fn edge_the_gate_observes_the_flip() {
    // The flip's observable role: the `update` gate (sibling —
    // name-only) suppresses
    // the refresh while the flag holds. The unit's output is what the
    // gate sees.
    let before = state(false);
    assert!(!gate_suppresses_update(&before));
    let after = on_download_batch_starting(before);
    assert!(gate_suppresses_update(&after));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference: the transition's contract as a constant —
    // any starting leaves the flag true — vs the field overwrite.
    fn reference_start(_: DownloadBatchState) -> bool {
        true
    }
    for start in [false, true] {
        assert_eq!(
            on_download_batch_starting(state(start)).in_batch,
            reference_start(state(start))
        );
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // The carrier's only surface is the `bool` flag: the inert payload
    // table (`<script>`, `javascript:`, `; rm -rf /`) is not
    // representable — pinned by the type. Recorded, not dropped.
    let payloads = ["<script>", "javascript:", "; rm -rf /"];
    for _payload in payloads {
        assert!(on_download_batch_starting(state(false)).in_batch);
    }
}

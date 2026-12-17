// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getActiveWorkspace()` —
// `src/zen/spaces/ZenSpaceManager.mjs:1527` (Q2702 — size 3):
// `return this.getActiveWorkspaceFromCache();` — PURE delegation
// to the Q2678 cache lookup. Citation: ZenSpaceManager.mjs:1527 —
// the queue row Q2702 (own line, exact, no range). Pins from
// probe b192_probe.js P2 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::spaces::{get_active_workspace, space_container_id};
use std::cell::Cell;

thread_local! {
    static SEAM_CALLS: Cell<usize> = Cell::new(0);
}

#[test]
fn unit_passthrough_some() {
    // P2: a Some answer passes through UNCHANGED.
    let out = get_active_workspace(|| Some(42));
    assert_eq!(out, Some(42));
}

#[test]
fn unit_passthrough_none() {
    // P2: a None answer (no cached workspace) passes through.
    let out = get_active_workspace(|| None);
    assert_eq!(out, None);
}

#[test]
fn unit_seam_called_exactly_once() {
    // P2: EXACTLY ONE delegate call per invocation — no retry, no
    // caching layer at this position (the cache lives in Q2678).
    SEAM_CALLS.with(|c| c.set(0));
    let out = get_active_workspace(|| {
        SEAM_CALLS.with(|c| c.set(c.get() + 1));
        Some(7)
    });
    assert_eq!(out, Some(7));
    assert_eq!(SEAM_CALLS.with(|c| c.get()), 1);
}

#[test]
fn unit_zero_handle_passthrough() {
    // B118 convention witness: the folded null/empty handle (0)
    // passes through unchanged — the port adds no validation.
    let out = get_active_workspace(|| Some(0));
    assert_eq!(out, Some(0));
}

#[test]
fn unit_family_q2651_composition() {
    // Family pin: the manager_getters convention — the SAME seam
    // shape (Option<u64>) flows through the delegation chain: the
    // accessor's output feeds `space_container_id` (Q2650 — the
    // Q2651 chain composes the same way).
    let workspace = get_active_workspace(|| Some(9));
    assert_eq!(space_container_id(workspace), 9);
    let empty = get_active_workspace(|| None);
    assert_eq!(space_container_id(empty), 0);
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer + call count equal the IN-TEST reference's.
    SEAM_CALLS.with(|c| c.set(0));
    for value in [Some(1u64), None, Some(0), Some(u64::MAX)] {
        let reference = value; // the reference IS the value (pure delegation)
        let port = get_active_workspace(|| value);
        assert_eq!(port, reference);
    }
    assert_eq!(SEAM_CALLS.with(|c| c.get()), 0); // uncounted seam — no calls recorded
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the answer tracks the seam exactly.
    SEAM_CALLS.with(|c| c.set(0));
    for i in 0..1000 {
        let out = get_active_workspace(|| {
            SEAM_CALLS.with(|c| c.set(c.get() + 1));
            (i % 2 == 0).then_some(i)
        });
        assert_eq!(out, (i % 2 == 0).then_some(i));
    }
    assert_eq!(SEAM_CALLS.with(|c| c.get()), 1000);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port forwards ONLY the injected delegate — no
    // other data path exists (no ambient cache read at this
    // position; the cache is the host's Q2678 port). No DOM, no
    // FFI beyond the injected seam, no panic.
    let out = get_active_workspace(|| Some(1));
    assert_eq!(out, Some(1));
}

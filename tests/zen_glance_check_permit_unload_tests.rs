// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#checkPermitUnload()` —
// `src/zen/glance/ZenGlanceManager.mjs:1137` (Q1255 — size 4): the
// permitUnload FFI read + destructuring (host-side; the port is the
// documented forwarding). Citation: ZenGlanceManager.mjs:1137 — the
// queue row Q1255 (own line, exact, no range). Pins from probe
// b201_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::glance::check_permit_unload;
use std::cell::Cell;

/// The IN-TEST reference — an independent forwarding model.
fn ref_check_permit_unload(permit_unload_value: bool) -> bool {
    // JS: const { permitUnload } = this.#currentBrowser.permitUnload();
    //     return permitUnload; — the host resolves FFI + destructuring.
    permit_unload_value
}

#[test]
fn unit_true_forwards() {
    // P2: the seam yields true — the port returns true.
    assert!(check_permit_unload(|| true));
}

#[test]
fn unit_false_forwards() {
    // P2: the seam yields false — the port returns false.
    assert!(!check_permit_unload(|| false));
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one FFI leg out (no retry loops, no duplication).
    let calls = Cell::new(0);
    let out = check_permit_unload(|| {
        calls.set(calls.get() + 1);
        true
    });
    assert!(out);
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_seam_side_effect_runs_before_return() {
    // The FFI leg (permitUnload — a side-effecting browser call)
    // RUNS (the witness: the counter moved) before the value
    // returns.
    let ran = Cell::new(false);
    let out = check_permit_unload(|| {
        ran.set(true);
        false
    });
    assert!(ran.get());
    assert!(!out);
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — repeated calls forward the seam's
    // current answer each time.
    let mut seq = vec![true, false, true];
    for expected in seq.drain(..) {
        let out = check_permit_unload(move || expected);
        assert_eq!(out, expected);
    }
}

#[test]
fn unit_security_seam_bool_domain() {
    // Security pin: the bool domain has exactly two values — both
    // forward cleanly (no third state to mishandle).
    assert_eq!(check_permit_unload(|| true), true);
    assert_eq!(check_permit_unload(|| false), false);
}

#[test]
fn family_pair_ffa_forwarding_shape() {
    // Family pin: the FFI-forwarding family — the B198
    // max_essential_tabs passthrough (the ambient lazy-read resolved
    // host-side) shares this shape; this port's distinct shape: the
    // seam is SIDE-EFFECTING (the browser permitUnload call), not a
    // pure read.
    assert_eq!(check_permit_unload(|| true), true);
    let max = rewritten_rust::zen::tabs::max_essential_tabs(12);
    assert_eq!(max, 12);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every seam value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let value = i % 2 == 0;
        assert_eq!(
            check_permit_unload(|| value),
            ref_check_permit_unload(value),
            "case {i}"
        );
    }
}

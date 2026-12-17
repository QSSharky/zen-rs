// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#topBrowsingContext()` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/common/sys/ZenPGOTraining.sys.mjs:493` (Q0910 — size 3):
// `return this.#window.gBrowser.selectedBrowser?.browsingContext?.top
// ?? null;` — the chain + `?? null` fallback resolve host-side (the
// seam IS the resolved Option; None = null). Citation:
// ZenPGOTraining.sys.mjs:493 — the queue row Q0910 (own line, exact,
// no range). Pins from probe b205_probe.js P6 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::common::top_browsing_context;
use std::cell::Cell;

/// The IN-TEST reference — an independent Option-forwarding model.
fn ref_top(value: Option<u64>) -> Option<u64> {
    // JS: ...?.top ?? null — the host resolves the chain.
    value
}

#[test]
fn unit_some_forwards() {
    // P6: a resolved context handle forwards unchanged.
    assert_eq!(top_browsing_context(|| Some(7)), Some(7));
}

#[test]
fn unit_none_forwards() {
    // P6: the null fallback (the chain broke) forwards as None.
    assert_eq!(top_browsing_context(|| None), None);
}

#[test]
fn unit_zero_handle_forwards() {
    // The handle 0 (edge) is SOME — it forwards as Some(0) (no
    // falsy quirk; the port forwards the Option, not the handle).
    assert_eq!(top_browsing_context(|| Some(0)), Some(0));
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one chain read out (no caching).
    let calls = Cell::new(0);
    top_browsing_context(|| {
        calls.set(calls.get() + 1);
        Some(1)
    });
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_repeated_calls_independent() {
    // The port carries no state — repeated calls forward the seam's
    // current answer each time.
    let mut seq = vec![Some(1u64), None, Some(u64::MAX)];
    for expected in seq.drain(..) {
        let out = top_browsing_context(move || expected);
        assert_eq!(out, expected);
    }
}

#[test]
fn unit_security_max_handle_no_panic() {
    // Security pin: the extreme handle (u64::MAX) forwards cleanly.
    assert_eq!(top_browsing_context(|| Some(u64::MAX)), Some(u64::MAX));
}

#[test]
fn family_pair_option_forwarding_shape() {
    // Family pin: the Option-forwarding family — the B204
    // browser_background_element port forwards a BARE u64 handle
    // (no null case); this port forwards the Option<u64> (the ??
    // null fallback IS observable — witness: None passes through).
    let bare = rewritten_rust::zen::spaces::browser_background_element(|| 5);
    assert_eq!(bare, 5);
    assert_eq!(top_browsing_context(|| None), None);
    assert_eq!(top_browsing_context(|| Some(5)), Some(5));
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every seam value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let value = if i % 3 == 0 { None } else { Some(i as u64) };
        assert_eq!(
            top_browsing_context(move || value),
            ref_top(value),
            "case {i}"
        );
    }
}

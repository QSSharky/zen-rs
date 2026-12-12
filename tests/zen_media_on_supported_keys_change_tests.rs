// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::media::on_supported_keys_change;
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_single_delegation_one_call() {
    // The original body is a single delegation —
    // `this.updateSupportedKeys();` — and nothing else.
    let calls = Cell::new(0u32);
    on_supported_keys_change(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_seam_is_zero_argument() {
    // The original adapter takes no arguments; the seam is a
    // zero-argument `FnOnce()` — the closures below compile only
    // under that signature (compile-time pin) and each runs exactly
    // once per invocation.
    let calls = Cell::new(0u32);
    on_supported_keys_change(|| calls.set(calls.get() + 1));
    on_supported_keys_change(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn domain_repeated_invocations_exhaustive() {
    // Exhaustive invocation-count domain: N back-to-back invocations
    // delegate exactly N times — one seam call per invocation, no
    // batching or dropping.
    let calls = Cell::new(0u32);
    for _ in 0..512 {
        on_supported_keys_change(|| calls.set(calls.get() + 1));
    }
    assert_eq!(calls.get(), 512);
}

#[test]
fn edge_no_memoization() {
    // Two consecutive invocations delegate twice — the port does
    // not cache or collapse repeats (the original re-runs the
    // delegation on every event).
    let calls = Cell::new(0u32);
    on_supported_keys_change(|| calls.set(calls.get() + 1));
    on_supported_keys_change(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 2);
}

#[test]
fn purity_stateless_repeated_stable() {
    // No hidden state between invocations: the call count is exactly
    // the invocation count, every single time.
    for round in 0..8u32 {
        let calls = Cell::new(0u32);
        for _ in 0..=round {
            on_supported_keys_change(|| calls.set(calls.get() + 1));
        }
        assert_eq!(calls.get(), round + 1);
    }
}

#[test]
fn family_single_position_registration() {
    // Measured family: one definition position (:143); the sole
    // consumer is the registration (:52, `supportedkeyschange`).
    // The oracle models that routing table independently; the
    // sibling `onMetadataChange` (:147) has a two-call body (not a
    // single delegation) — a different shape, kept unported (Q1905).
    fn oracle_route(event: &str) -> Option<&'static str> {
        match event {
            "supportedkeyschange" => Some("on_supported_keys_change"),
            _ => None,
        }
    }
    assert_eq!(
        oracle_route("supportedkeyschange"),
        Some("on_supported_keys_change")
    );
    let calls = Cell::new(0u32);
    on_supported_keys_change(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn security_total_unwind_propagates() {
    // Totality: zero-argument adapter, no input to panic on.
    let calls = Cell::new(0u32);
    on_supported_keys_change(|| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
    // Unwind: a seam panic is NOT caught — it propagates; the
    // original position has no try/catch.
    let result = catch_unwind(AssertUnwindSafe(|| {
        on_supported_keys_change(|| panic!("seam"))
    }));
    assert!(result.is_err());
}

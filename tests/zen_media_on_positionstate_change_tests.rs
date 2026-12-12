// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::media::on_positionstate_change;
use std::cell::Cell;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_single_delegation_one_call() {
    // The original body is a single delegation —
    // `this.updatePositionState(event);` — and nothing else.
    let calls = Cell::new(0u32);
    on_positionstate_change(7, |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_handle_passthrough_identical() {
    // The event handle must reach the seam unchanged (identity pin).
    let seen = Cell::new(u64::MAX);
    on_positionstate_change(42, |ev| seen.set(ev));
    assert_eq!(seen.get(), 42);
}

#[test]
fn domain_exhaustive_handle_scan() {
    // Exhaustive small-domain scan with an independent oracle: the
    // expected behaviour is modelled directly (record the handle,
    // expect exactly one seam call per invocation).
    for ev in 0..=1023u64 {
        let calls = Cell::new(0u32);
        let seen = Cell::new(u64::MAX);
        on_positionstate_change(ev, |x| {
            calls.set(calls.get() + 1);
            seen.set(x);
        });
        assert_eq!(calls.get(), 1);
        assert_eq!(seen.get(), ev);
    }
}

#[test]
fn edge_u64_boundary_handles() {
    // Boundary handles pass through unchanged — the port performs
    // no arithmetic on the handle, so no wrap/overflow edge exists.
    for &ev in &[u64::MIN, 1, u64::MAX - 1, u64::MAX] {
        let seen = Cell::new(u64::MAX);
        on_positionstate_change(ev, |x| seen.set(x));
        assert_eq!(seen.get(), ev);
    }
}

#[test]
fn purity_repeated_invocations_independent() {
    // No hidden state: each invocation delegates exactly once with
    // its own handle; repeated calls do not accumulate or leak.
    let calls = Cell::new(0u32);
    on_positionstate_change(11, |_| calls.set(calls.get() + 1));
    on_positionstate_change(22, |ev| {
        calls.set(calls.get() + 1);
        assert_eq!(ev, 22);
    });
    assert_eq!(calls.get(), 2);
}

#[test]
fn family_single_position_registration() {
    // Measured family: one definition position (:134); the sole
    // consumer is the `#controllerListeners` registration (:50,
    // `positionstatechange`). The oracle below models that routing
    // table independently; sibling adapters have different shapes
    // (e.g. `onPlaybackstateChange`, :138: classList toggle +
    // `updatePosition` — not a single delegation), kept unported
    // (Q1903).
    fn oracle_route(event: &str) -> Option<&'static str> {
        match event {
            "positionstatechange" => Some("on_positionstate_change"),
            _ => None,
        }
    }
    assert_eq!(
        oracle_route("positionstatechange"),
        Some("on_positionstate_change")
    );
    let mut seen = Vec::new();
    on_positionstate_change(5, |x| seen.push(x));
    assert_eq!(seen, vec![5u64]);
}

#[test]
fn security_total_unwind_propagates() {
    // Totality: the adapter itself never panics for any handle.
    for &ev in &[0u64, 1, u64::MIN, u64::MAX] {
        on_positionstate_change(ev, |_| {});
    }
    // Unwind: a seam panic is NOT caught — it propagates; the
    // original position has no try/catch.
    let result = catch_unwind(AssertUnwindSafe(|| {
        on_positionstate_change(1, |_| panic!("seam failure"));
    }));
    assert!(result.is_err());
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#currentStamp()` —
// `src/zen/sync/ZenSpacesSyncModel.sys.mjs:165` (Q2946 — size 3):
// the sidebar lastCollected read + the `|| 0` falsy guard. Citation:
// ZenSpacesSyncModel.sys.mjs:165 — the queue row Q2946 (own line,
// exact, no range). Pins from probe b333_probe.js S1-S6 (Node
// host-language reimplementation; NOT original-code runs). IN-CLUSTER:
// the stamp pair (appliedStampNow delegates currentStamp — the
// companion bin sync_model_applied_stamp_now_tests.rs).
use rewritten_rust::zen::sync::model::current_stamp;

// S1: a resolved value — passthrough.
#[test]
fn stamp_value_kept() {
    assert_eq!(current_stamp(|| Some(12345)), 12345);
}

// S2: the absent chain (undefined) → 0.
#[test]
fn stamp_absent_chain_zero() {
    assert_eq!(current_stamp(|| None), 0);
}

// S3: 0 → 0 (the falsy `|| 0` is value-wise a no-op).
#[test]
fn stamp_zero_stays() {
    assert_eq!(current_stamp(|| Some(0)), 0);
}

// S4: the large timestamp rides VERBATIM (u64 domain).
#[test]
fn stamp_large_value() {
    assert_eq!(current_stamp(|| Some(u64::MAX)), u64::MAX);
}

// S5: one → 1 (the minimal truthy value).
#[test]
fn stamp_one() {
    assert_eq!(current_stamp(|| Some(1)), 1);
}

// S6: the resolver fires EXACTLY ONCE per call.
#[test]
fn stamp_resolver_once() {
    let mut calls = 0;
    let out = current_stamp(|| {
        calls += 1;
        Some(7)
    });
    assert_eq!(out, 7);
    assert_eq!(calls, 1);
}

// S7: the resolver fires EXACTLY ONCE even on the None path.
#[test]
fn stamp_resolver_once_none_path() {
    let mut calls = 0;
    let out = current_stamp(|| {
        calls += 1;
        None
    });
    assert_eq!(out, 0);
    assert_eq!(calls, 1);
}

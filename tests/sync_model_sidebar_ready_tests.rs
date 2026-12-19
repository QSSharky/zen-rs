// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#sidebarReady()` —
// `src/zen/sync/ZenSpacesSyncModel.sys.mjs:820` (Q2977 — size 3):
// the `!!getSidebarData()?.spaces?.length` truthiness guard.
// Citation: ZenSpacesSyncModel.sys.mjs:820 — the queue row Q2977
// (own line, exact, no range). Pins from probe b333_probe.js R1-R6
// (Node host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::sync::model::sidebar_ready;

// R1: a positive length → true.
#[test]
fn ready_positive_true() {
    assert!(sidebar_ready(|| Some(3)));
}

// R2: 0 → false (!!0 — the empty spaces array).
#[test]
fn ready_zero_false() {
    assert!(!sidebar_ready(|| Some(0)));
}

// R3: the absent chain (undefined) → false.
#[test]
fn ready_absent_chain_false() {
    assert!(!sidebar_ready(|| None));
}

// R4: 1 → true (the minimal positive length).
#[test]
fn ready_one_true() {
    assert!(sidebar_ready(|| Some(1)));
}

// R5: the resolver fires EXACTLY ONCE per call.
#[test]
fn ready_resolver_once() {
    let mut calls = 0;
    let out = sidebar_ready(|| {
        calls += 1;
        Some(2)
    });
    assert!(out);
    assert_eq!(calls, 1);
}

// R6: the resolver fires EXACTLY ONCE on the None path too.
#[test]
fn ready_resolver_once_none() {
    let mut calls = 0;
    let out = sidebar_ready(|| {
        calls += 1;
        None
    });
    assert!(!out);
    assert_eq!(calls, 1);
}

// R7: the large length → true (usize domain, no overflow concerns —
// the length is a non-negative count).
#[test]
fn ready_large_true() {
    assert!(sidebar_ready(|| Some(usize::MAX)));
}

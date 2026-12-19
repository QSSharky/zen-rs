// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B355 (2026-12-19): backs queue Q1898 serialize — original
// src/zen/live-folders/providers/RssLiveFolder.sys.mjs:311.
// Ground truth: probe b355_probe.js 52/52 (pins S1-S7). The
// Github-provider sibling (Q1884 :425 — a DIFFERENT body) is
// name-only (the B348 lesson).
#![forbid(unsafe_code)]

use rewritten_rust::zen::live_folders::serialize;

#[test]
fn unit_wrapper_shape() {
    // S1 — the wrapper shape: {state}.
    let out = serialize(42);
    assert_eq!(out.state, 42);
}

#[test]
fn behavioral_identity_passthrough() {
    // S2 — the identity pass-through (the SAME handle).
    let h = 7;
    assert_eq!(serialize(h).state, h);
}

#[test]
fn unit_distinct_states() {
    // S3 — different states serialize differently.
    assert_ne!(serialize(1).state, serialize(2).state);
}

#[test]
fn purity_deterministic() {
    // S4 — purity x2.
    assert_eq!(serialize(9), serialize(9));
}

#[test]
fn behavioral_wrapper_fields() {
    // S5 — the wrapper adds NO other fields (the struct has
    // exactly one field — the shape is pinned by the type).
    let out = serialize(0);
    assert_eq!(out.state, 0);
    // The zero handle round-trips (the envelope does not inspect).
    assert_eq!(serialize(out.state), out);
}

#[test]
fn edge_zero_handle() {
    // S6 — a zero/empty handle still wraps (the wrapper does NOT
    // inspect the state — no truthiness leg).
    assert_eq!(serialize(0).state, 0);
    assert_eq!(serialize(u64::MAX).state, u64::MAX);
}

#[test]
fn behavioral_untouched() {
    // S7 — the state is passed through UNTOUCHED (the identity —
    // the host handle is never cloned/mutated by the port).
    let s = 123456789;
    let out = serialize(s);
    assert_eq!(out.state, s);
    assert_eq!(serialize(out.state).state, s);
}

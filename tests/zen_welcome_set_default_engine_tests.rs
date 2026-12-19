// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B330 (2026-12-19): backs queue Q3170 setDefaultEngine — original
// ZenWelcome.mjs:522. Ground truth: probe b330_probe.js 31/31 (cases
// E1-E4). IN-CLUSTER: the ClonedEngine carrier is clone_engine's
// output (Q3168 — the originalEngine back-reference, :512).
#![forbid(unsafe_code)]

use rewritten_rust::zen::welcome::{clone_engine, set_default_engine, ClonedEngine, EngineFields};

fn cloned(handle: u64, original: u64) -> ClonedEngine {
    // the back-ref chain :512 — the clone's originalEngine IS the
    // original handle; `original` overrides it here to SIMULATE a
    // carrier whose back-ref differs from the clone handle (E1 pins
    // that the seam reads originalEngine, not the clone handle).
    let _ = handle;
    ClonedEngine {
        name: Some("Google".into()),
        alias: None,
        icon_uri: None,
        hidden: None,
        original_engine: original,
    }
}

// E1: the seam receives originalEngine — the ORIGINAL handle (:524),
// NOT the clone itself.
#[test]
fn set_default_engine_passes_original() {
    let original = 77;
    let c = cloned(5, original); // clone handle 5, back-ref 77
    let mut got = u64::MAX;
    set_default_engine(&c, |h| got = h);
    assert_eq!(got, original); // 77 — the back-ref, not 5
    assert_ne!(got, 5);
}

// E2: the seam is called EXACTLY ONCE (E3 — one await, one call).
#[test]
fn set_default_engine_called_once() {
    let c = cloned(1, 2);
    let mut calls = 0;
    set_default_engine(&c, |_| calls += 1);
    assert_eq!(calls, 1);
}

// E3: an engine NOT produced by clone_engine carries no originalEngine
// — the host maps the missing field to handle 0 (the falsy
// convention; probe E4: JS setDefault(undefined, USER)).
#[test]
fn set_default_engine_missing_original_zero_handle() {
    let c = cloned(9, 0); // host-mapped missing originalEngine → 0
    let mut got = u64::MAX;
    set_default_engine(&c, |h| got = h);
    assert_eq!(got, 0);
}

// E4 (IN-CLUSTER): clone_engine output feeds set_default_engine —
// the back-reference chain :512 → :524 end to end.
#[test]
fn set_default_engine_in_cluster_chain() {
    let original = 100;
    let c = clone_engine(
        original, // _cloneEngine(original) — the back-ref IS original
        &EngineFields {
            name: Some("DuckDuckGo".into()),
            alias: None,
            icon_uri: None,
            hidden: Some(false),
        },
    );
    let mut got = u64::MAX;
    set_default_engine(&c, |h| got = h);
    assert_eq!(got, original); // :524 reads .originalEngine → 100
}

// E5: purity — the clone is UNMODIFIED after the call (the port only
// READS the back-ref; the seam may do anything host-side).
#[test]
fn set_default_engine_leaves_clone_untouched() {
    let c = cloned(3, 42);
    let before = c.clone();
    let mut sink = u64::MAX;
    set_default_engine(&c, |h| sink = h);
    assert_eq!(c, before);
    assert_eq!(sink, 42);
}

// E6: the seam value is EXACTLY the handle (u64 identity — no
// transformation; CHANGE_REASON.USER rides host-side).
#[test]
fn set_default_engine_handle_identity() {
    for handle in [0u64, 1, u64::MAX / 2] {
        let c = cloned(handle, handle);
        let mut seen = Vec::new();
        set_default_engine(&c, |h| seen.push(h));
        assert_eq!(seen, vec![handle]);
    }
}

// E7: two clones → two independent seam calls, each with its OWN
// back-ref (no cross-talk).
#[test]
fn set_default_engine_two_clones_independent() {
    let a = cloned(10, 100);
    let b = cloned(20, 200);
    let mut seq = Vec::new();
    set_default_engine(&a, |h| seq.push(h));
    set_default_engine(&b, |h| seq.push(h));
    assert_eq!(seq, vec![100, 200]);
}

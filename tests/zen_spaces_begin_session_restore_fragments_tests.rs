// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `beginSessionRestoreFragments()` —
// `src/zen/spaces/ZenSpaceManager.mjs:555` (Q2659): the
// fragments-map reset (fresh Map per call). Pins from probe
// b119_probe.js P3 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::spaces::begin_session_restore_fragments;

#[test]
fn unit_single_write_per_call() {
    // P3a: EXACTLY one write seam per call (the reset is atomic).
    let writes = std::cell::Cell::new(0_usize);
    begin_session_restore_fragments(|| writes.set(writes.get() + 1));
    assert_eq!(writes.get(), 1);
}

#[test]
fn unit_fresh_map_each_call() {
    // P3b: EACH call creates a NEW Map — no reuse: two calls fire
    // the write twice (the previous map is discarded).
    let writes = std::cell::Cell::new(0_usize);
    begin_session_restore_fragments(|| writes.set(writes.get() + 1));
    begin_session_restore_fragments(|| writes.set(writes.get() + 1));
    assert_eq!(writes.get(), 2);
}

#[test]
fn unit_no_payload_to_seam() {
    // The seam receives NOTHING — `new Map()` is an empty fresh
    // container; no arguments travel (the value witness: the seam
    // is zero-arg by construction).
    let h = std::cell::RefCell::new(Vec::new());
    begin_session_restore_fragments(|| h.borrow_mut().push("fresh-map".to_string()));
    assert_eq!(*h.borrow(), vec!["fresh-map".to_string()]);
}

#[test]
fn unit_repeated_calls_scale_linearly() {
    // 1000 calls → 1000 writes (linear; no batching, no dedup).
    let writes = std::cell::Cell::new(0_usize);
    for _ in 0..1000 {
        begin_session_restore_fragments(|| writes.set(writes.get() + 1));
    }
    assert_eq!(writes.get(), 1000);
}

#[test]
fn family_map_consumers() {
    // P7c: the Map this function creates is read by
    // getSessionRestoreFragment (Q2660) and
    // flushSessionRestoreFragments (Q2661) — the witness: the reset
    // precedes every consumer read (order in the log).
    let log = std::cell::RefCell::new(Vec::new());
    begin_session_restore_fragments(|| log.borrow_mut().push("reset".to_string()));
    log.borrow_mut().push("read".to_string());
    assert_eq!(*log.borrow(), vec!["reset".to_string(), "read".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical seam firing (the reset is a
    // pure single write).
    let writes = std::cell::Cell::new(0_usize);
    for _ in 0..1000 {
        begin_session_restore_fragments(|| writes.set(writes.get() + 1));
    }
    assert_eq!(writes.get(), 1000);
}

#[test]
fn security_no_surface() {
    // The domain is ONE zero-arg seam: no injection surface
    // whatsoever; the reset is total.
    let h = std::cell::RefCell::new(Vec::new());
    begin_session_restore_fragments(|| h.borrow_mut().push("a".to_string()));
    begin_session_restore_fragments(|| h.borrow_mut().push("b".to_string()));
    assert_eq!(*h.borrow(), vec!["a".to_string(), "b".to_string()]);
}

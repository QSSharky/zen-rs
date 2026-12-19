// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B368 (2026-12-20): backs queue Q0776 toastContainer — original
// ZenToasts.mjs:15. Ground truth: probe b368_probe.js 24/24
// (pins G1-G7). The hide sibling (Q0779) and the clearTimer
// sibling (Q0781) are name-only (the B348 self-citation
// discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::toast_container;

#[test]
fn behavioral_cache_miss() {
    // G1 — the cache miss: the seam fires with the VERBATIM id
    // and the cache populates (:16-17).
    let mut cache: Option<u64> = None;
    let ids = std::cell::RefCell::new(Vec::<String>::new());
    let out = toast_container(&mut cache, |id| {
        ids.borrow_mut().push(id.to_string());
        Some(42)
    });
    assert_eq!(out, Some(42));
    assert_eq!(*ids.borrow(), vec!["zen-toast-container".to_string()]);
    assert_eq!(cache, Some(42));
}

#[test]
fn behavioral_cache_hit() {
    // G2 — the cache hit: the seam NEVER fires; the cached value
    // returns (:16 falsy-check skips).
    let mut cache: Option<u64> = Some(42);
    let calls = std::cell::Cell::new(0u32);
    let out = toast_container(&mut cache, |_| {
        calls.set(calls.get() + 1);
        Some(99)
    });
    assert_eq!(out, Some(42));
    assert_eq!(calls.get(), 0);
}

#[test]
fn edge_null_fetch() {
    // G3 — the null fetch: the cache stays None (a null element
    // is NOT cached as a hit — :16-17 falsy semantics).
    let mut cache: Option<u64> = None;
    let out = toast_container(&mut cache, |_| None);
    assert_eq!(out, None);
    assert_eq!(cache, None);
}

#[test]
fn edge_retry_after_null() {
    // G4 — the retry: after a null fetch the NEXT call fires the
    // seam AGAIN (the cache stayed falsy — :16).
    let mut cache: Option<u64> = None;
    let calls = std::cell::Cell::new(0u32);
    toast_container(&mut cache, |_| {
        calls.set(calls.get() + 1);
        None
    });
    let out = toast_container(&mut cache, |_| {
        calls.set(calls.get() + 1);
        Some(7)
    });
    assert_eq!(out, Some(7));
    assert_eq!(calls.get(), 2);
}

#[test]
fn behavioral_cache_writeback() {
    // G5 — the cache write-back: the fetch result LANDS in the
    // caller-owned cache (:17 — the B089 convention).
    let mut cache: Option<u64> = None;
    toast_container(&mut cache, |_| Some(55));
    assert_eq!(cache, Some(55));
}

#[test]
fn purity_deterministic() {
    // G6 — purity: identical cache states, identical answers
    // (x2, fresh caches).
    let run = || {
        let mut cache: Option<u64> = None;
        toast_container(&mut cache, |_| Some(42))
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_verbatim_id() {
    // G7 — the VERBATIM id: the seam argument is EXACTLY the
    // literal "zen-toast-container" (:17).
    let mut cache: Option<u64> = None;
    let seen = std::cell::RefCell::new(String::new());
    toast_container(&mut cache, |id| {
        *seen.borrow_mut() = id.to_string();
        Some(1)
    });
    assert_eq!(*seen.borrow(), "zen-toast-container");
}

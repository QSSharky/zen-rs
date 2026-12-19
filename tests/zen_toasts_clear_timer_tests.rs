// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B368 (2026-12-20): backs queue Q0781 clearTimer — original
// ZenToasts.mjs:101. Ground truth: probe b368_probe.js 24/24
// (pins T1-T7). The hide sibling (Q0779) and the toastContainer
// sibling (Q0776) are name-only (the B348 self-citation
// discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{clear_timer, TimerHandle, ToastTimeoutStore};

fn store_with_a() -> ToastTimeoutStore {
    let mut store = ToastTimeoutStore::new();
    store.timeouts.insert("a".to_string(), TimerHandle);
    store
}

#[test]
fn edge_guard_skip() {
    // T1 — the guard skip: no timer for the id -> NO seam call,
    // NO delete (store untouched — :103).
    let mut store = store_with_a();
    let calls = std::cell::Cell::new(0u32);
    clear_timer(&mut store, "missing", |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
    assert_eq!(store.timeouts.len(), 1);
    assert!(store.timeouts.contains_key("a"));
}

#[test]
fn behavioral_guard_pass() {
    // T2 — the guard pass: the seam fires with the stored handle
    // and the entry is deleted (:104/:105).
    let mut store = store_with_a();
    let calls = std::cell::Cell::new(0u32);
    clear_timer(&mut store, "a", |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
    assert!(store.timeouts.is_empty());
}

#[test]
fn behavioral_other_keys_intact() {
    // T3 — the other keys stay intact (the delete is per-key —
    // :105).
    let mut store = ToastTimeoutStore::new();
    store.timeouts.insert("a".to_string(), TimerHandle);
    store.timeouts.insert("b".to_string(), TimerHandle);
    clear_timer(&mut store, "a", |_| {});
    assert_eq!(store.timeouts.len(), 1);
    assert!(store.timeouts.contains_key("b"));
}

#[test]
fn edge_idempotent() {
    // T4 — idempotent: the second call is a no-op (the entry is
    // gone — the guard skips — :103).
    let mut store = store_with_a();
    let calls = std::cell::Cell::new(0u32);
    clear_timer(&mut store, "a", |_| calls.set(calls.get() + 1));
    clear_timer(&mut store, "a", |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 1);
    assert!(store.timeouts.is_empty());
}

#[test]
fn behavioral_handle_passthrough() {
    // T5 — the handle passthrough: the seam fires (received SOME
    // handle — TimerHandle is an opaque unit marker, the
    // indistinguishability limitation is recorded in the port
    // doc; the forward is witnessed by the call — :104).
    let mut store = store_with_a();
    let seen = std::cell::Cell::new(false);
    clear_timer(&mut store, "a", |_| seen.set(true));
    assert!(seen.get());
}

#[test]
fn purity_deterministic() {
    // T6 — purity: identical inputs, identical store outcomes
    // (x2).
    let run = || {
        let mut store = store_with_a();
        let calls = std::cell::Cell::new(0u32);
        clear_timer(&mut store, "a", |_| calls.set(calls.get() + 1));
        (calls.get(), store.timeouts.len())
    };
    assert_eq!(run(), run());
}

#[test]
fn edge_empty_store() {
    // T7 — the empty store: the guard skips (nothing to clear —
    // :103).
    let mut store = ToastTimeoutStore::new();
    let calls = std::cell::Cell::new(0u32);
    clear_timer(&mut store, "a", |_| calls.set(calls.get() + 1));
    assert_eq!(calls.get(), 0);
    assert!(store.timeouts.is_empty());
}

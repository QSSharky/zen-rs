// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B368 (2026-12-20): backs queue Q0779 hide — original
// ZenToasts.mjs:72. Ground truth: probe b368_probe.js 24/24
// (pins H1-H7, W1-W3). The clearTimer sibling (Q0781) and the
// toastContainer sibling (Q0776) are name-only in the doc
// comments (the B348 self-citation discipline); the W-pins
// import their canonical names as delegation witnesses.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{
    clear_timer, hide, toast_container, TimerHandle, ToastTimeoutStore,
};

fn store_with_a() -> ToastTimeoutStore {
    let mut store = ToastTimeoutStore::new();
    store.timeouts.insert("a".to_string(), TimerHandle);
    store
}

#[test]
fn behavioral_full_chain() {
    // H1 — the full chain: the timer present + the toast found ->
    // the clear leg fires (seam + delete) AND the hide leg fires
    // (:73 + :77-78).
    let mut store = store_with_a();
    let order = std::cell::RefCell::new(Vec::new());
    hide(
        &mut store,
        "a",
        true,
        |_| order.borrow_mut().push("clear"),
        || order.borrow_mut().push("hide"),
    );
    assert_eq!(*order.borrow(), vec!["clear", "hide"]);
    assert!(store.timeouts.is_empty());
}

#[test]
fn behavioral_guard_skip() {
    // H2 — the guard skip: the toast NOT found -> the hideToast
    // seam NEVER fires (:77-78); the clear leg still runs (:73 —
    // the timer present so the guard passes).
    let mut store = store_with_a();
    let order = std::cell::RefCell::new(Vec::new());
    hide(
        &mut store,
        "a",
        false,
        |_| order.borrow_mut().push("clear"),
        || order.borrow_mut().push("hide"),
    );
    assert_eq!(*order.borrow(), vec!["clear"]);
    assert!(store.timeouts.is_empty());
}

#[test]
fn behavioral_guard_pass() {
    // H3 — the guard pass: the toast found -> the seam fires
    // ONCE (:78).
    let mut store = ToastTimeoutStore::new();
    let hides = std::cell::Cell::new(0u32);
    hide(&mut store, "a", true, |_| {}, || hides.set(hides.get() + 1));
    assert_eq!(hides.get(), 1);
}

#[test]
fn edge_timer_absent() {
    // H4 — the timer absent: the clearTimer guard skips (no seam,
    // no delete — :103 via the :73 delegation); the hide leg is
    // independent (:77).
    let mut store = ToastTimeoutStore::new();
    store.timeouts.insert("b".to_string(), TimerHandle);
    let order = std::cell::RefCell::new(Vec::new());
    hide(
        &mut store,
        "a",
        true,
        |_| order.borrow_mut().push("clear"),
        || order.borrow_mut().push("hide"),
    );
    assert_eq!(*order.borrow(), vec!["hide"]);
    assert_eq!(store.timeouts.len(), 1);
    assert!(store.timeouts.contains_key("b"));
}

#[test]
fn behavioral_leg_order() {
    // H5 — the leg ORDER: the clear leg (:73) runs BEFORE the
    // find guard (:77) and the hide leg (:78).
    let mut store = store_with_a();
    let order = std::cell::RefCell::new(Vec::new());
    hide(
        &mut store,
        "a",
        true,
        |_| order.borrow_mut().push(1),
        || order.borrow_mut().push(2),
    );
    assert_eq!(*order.borrow(), vec![1, 2]);
}

#[test]
fn behavioral_id_passthrough() {
    // H6 — the message_id passthrough: the clear leg targets the
    // hide messageId (:73 — the delegation is per-id; the key
    // selectivity is store-observable — TimerHandle is an opaque
    // unit marker, the value limitation is recorded in the port
    // doc).
    let mut store = ToastTimeoutStore::new();
    store.timeouts.insert("x".to_string(), TimerHandle);
    store.timeouts.insert("y".to_string(), TimerHandle);
    let clears = std::cell::Cell::new(0u32);
    hide(
        &mut store,
        "y",
        false,
        |_| clears.set(clears.get() + 1),
        || {},
    );
    assert_eq!(clears.get(), 1);
    assert_eq!(store.timeouts.len(), 1);
    assert!(store.timeouts.contains_key("x"));
}

#[test]
fn purity_deterministic() {
    // H7 — purity: identical inputs, identical outcomes (x2).
    let run = || {
        let mut store = store_with_a();
        let order = std::cell::RefCell::new(Vec::new());
        hide(
            &mut store,
            "a",
            true,
            |_| order.borrow_mut().push("c"),
            || order.borrow_mut().push("h"),
        );
        let order_vec = order.borrow().clone();
        (order_vec, store.timeouts.len())
    };
    assert_eq!(run(), run());
}

#[test]
fn purity_family() {
    // W1 — family purity: the whole family x2 identical on fresh
    // stores/caches (deep equal).
    let run = || {
        let mut store = ToastTimeoutStore::new();
        store.timeouts.insert("a".to_string(), TimerHandle);
        let mut cache: Option<u64> = None;
        let order = std::cell::RefCell::new(Vec::<String>::new());
        let container = toast_container(&mut cache, |_| Some(42));
        hide(
            &mut store,
            "a",
            true,
            |_| order.borrow_mut().push("c".to_string()),
            || order.borrow_mut().push(format!("h{}", container.is_some())),
        );
        let order_vec = order.borrow().clone();
        (order_vec, store.timeouts.len(), cache)
    };
    assert_eq!(run(), run());
}

#[test]
fn behavioral_delegation_faithfulness() {
    // W2 — the delegation faithfulness: the hide clear leg and
    // the standalone clearTimer produce the IDENTICAL store
    // outcome for the SAME facts (:73 link).
    let mut s1 = ToastTimeoutStore::new();
    s1.timeouts.insert("a".to_string(), TimerHandle);
    s1.timeouts.insert("b".to_string(), TimerHandle);
    clear_timer(&mut s1, "a", |_| {});
    let mut s2 = ToastTimeoutStore::new();
    s2.timeouts.insert("a".to_string(), TimerHandle);
    s2.timeouts.insert("b".to_string(), TimerHandle);
    hide(&mut s2, "a", false, |_| {}, || {});
    assert_eq!(s1.timeouts.len(), s2.timeouts.len());
    assert!(s1.timeouts.contains_key("b"));
    assert!(s2.timeouts.contains_key("b"));
}

#[test]
fn behavioral_cache_handoff() {
    // W3 — the cache hand-off: a first miss populates the cache;
    // a LATER container read hits it (the cache survives —
    // :16-18).
    let mut cache: Option<u64> = None;
    let calls = std::cell::Cell::new(0u32);
    let seam = |id: &str| {
        calls.set(calls.get() + 1);
        Some(42 + id.len() as u64)
    };
    toast_container(&mut cache, seam);
    let out = toast_container(&mut cache, |id| {
        calls.set(calls.get() + 1);
        Some(42 + id.len() as u64)
    });
    assert_eq!(out, Some(42 + "zen-toast-container".len() as u64));
    assert_eq!(calls.get(), 1);
}

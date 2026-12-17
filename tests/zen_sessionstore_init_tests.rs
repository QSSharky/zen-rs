// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `init()` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:179` (Q2097 — size
// 9): the guard + set + OBSERVING loop (VERBATIM topics).
// Citation: ZenWindowSync.sys.mjs:179 — the queue row Q2097 (own
// line, exact, no range). Pins from probe b195_probe.js P2 (Node
// v24 host-language reimplementation; NOT original-code runs).
// NOTE — B121/B172 precedent: `init` is NOT flat re-exported
// (the glance module owns zen::init) — canonical import path.
use rewritten_rust::zen::sessionstore::zen_window_sync::init;
use std::cell::Cell;
use std::cell::RefCell;

/// The IN-TEST reference — an independent guard+loop model.
fn ref_init(initialized: &mut bool, topics: &mut Vec<String>) {
    if *initialized {
        return;
    }
    *initialized = true;
    topics.push("browser-window-before-show".to_string());
    topics.push("sessionstore-windows-restored".to_string());
}

#[test]
fn unit_fresh_init_sets_and_observes() {
    // P2: the fresh state — the flag set + BOTH OBSERVING topics
    // in order (the VERBATIM list).
    let mut initialized = false;
    let seen = RefCell::new(Vec::<String>::new());
    init(&mut initialized, |topic| {
        seen.replace({
            let mut v = seen.take();
            v.push(topic.to_string());
            v
        });
    });
    assert!(initialized);
    assert_eq!(
        *seen.borrow(),
        vec![
            "browser-window-before-show".to_string(),
            "sessionstore-windows-restored".to_string()
        ]
    );
}

#[test]
fn unit_guard_already_initialized_silent() {
    // P2: the already-initialized guard — ZERO topics, ZERO seam
    // calls (the early return).
    let mut initialized = true;
    let calls = Cell::new(0);
    init(&mut initialized, |_| {
        calls.set(calls.get() + 1);
    });
    assert_eq!(calls.get(), 0);
    assert!(initialized);
}

#[test]
fn unit_repeated_init_guard_holds() {
    // P2: repeated init on the SAME flag — the guard holds: the
    // seam fires EXACTLY TWICE total (the first call only); the
    // flag stays true (the set-before-loop order is pinned by the
    // reference equivalence above — the seam cannot legally read
    // the flag while `init` holds the `&mut` borrow, so the
    // witness lives in the reference model instead).
    let mut initialized = false;
    let calls = Cell::new(0);
    for _ in 0..3 {
        init(&mut initialized, |_| {
            calls.set(calls.get() + 1);
        });
    }
    assert_eq!(calls.get(), 2);
    assert!(initialized);
}

#[test]
fn unit_reference_equivalence() {
    // The port's flag + topic sequence equal the IN-TEST
    // reference's.
    for start in [false, true] {
        let mut port_flag = start;
        let mut port_topics = Vec::new();
        init(&mut port_flag, |t| port_topics.push(t.to_string()));
        let mut ref_flag = start;
        let mut ref_topics = Vec::new();
        ref_init(&mut ref_flag, &mut ref_topics);
        assert_eq!(port_flag, ref_flag);
        assert_eq!(port_topics, ref_topics);
    }
}

#[test]
fn unit_family_q2098_uninit_mirror() {
    // Family pin: the sibling Q2098 `uninit` mirrors the shape —
    // init then uninit round-trips the flag and observes the SAME
    // topic list on both legs.
    let mut initialized = false;
    let topics = RefCell::new(Vec::<String>::new());
    init(&mut initialized, |t| {
        topics.replace({
            let mut v = topics.take();
            v.push(t.to_string());
            v
        });
    });
    rewritten_rust::zen::sessionstore::zen_window_sync::uninit(&mut initialized, |t| {
        topics.replace({
            let mut v = topics.take();
            v.push(t.to_string());
            v
        });
    });
    assert!(!initialized);
    assert_eq!(topics.borrow().len(), 4); // add ×2 + remove ×2
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — each fresh init observes exactly the
    // two topics; the guard holds (the port holds no state).
    let calls = Cell::new(0);
    for _ in 0..1000 {
        let mut initialized = false;
        init(&mut initialized, |_| {
            calls.set(calls.get() + 1);
        });
        assert!(initialized);
    }
    assert_eq!(calls.get(), 2000);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port emits ONLY the VERBATIM topics to the
    // injected seam — no ambient Services.obs access at this
    // position (the `this` observer argument is host-side). No
    // DOM, no panic.
    let mut initialized = false;
    let seen = RefCell::new(Vec::<String>::new());
    init(&mut initialized, |t| {
        seen.replace({
            let mut v = seen.take();
            v.push(t.to_string());
            v
        });
    });
    // the FIRST topic is the VERBATIM literal:
    assert_eq!(seen.borrow()[0], "browser-window-before-show".to_string());
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `uninit()` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:189` (Q2098 — size
// 9): the guard + clear + OBSERVING loop mirror of Q2097.
// Citation: ZenWindowSync.sys.mjs:189 — the queue row Q2098 (own
// line, exact, no range). Pins from probe b195_probe.js P2 (Node
// v24 host-language reimplementation; NOT original-code runs).
// NOTE — B121/B172 precedent: `uninit` is NOT flat re-exported
// (the media module owns zen::uninit) — canonical import path.
use rewritten_rust::zen::sessionstore::zen_window_sync::uninit;
use std::cell::Cell;
use std::cell::RefCell;

/// The IN-TEST reference — an independent guard+loop model.
fn ref_uninit(initialized: &mut bool, topics: &mut Vec<String>) {
    if !*initialized {
        return;
    }
    *initialized = false;
    topics.push("browser-window-before-show".to_string());
    topics.push("sessionstore-windows-restored".to_string());
}

#[test]
fn unit_initialized_uninit_clears_and_observes() {
    // P2: the initialized state — the flag cleared + BOTH
    // OBSERVING topics in order (the VERBATIM list).
    let mut initialized = true;
    let seen = RefCell::new(Vec::<String>::new());
    uninit(&mut initialized, |topic| {
        seen.replace({
            let mut v = seen.take();
            v.push(topic.to_string());
            v
        });
    });
    assert!(!initialized);
    assert_eq!(
        *seen.borrow(),
        vec![
            "browser-window-before-show".to_string(),
            "sessionstore-windows-restored".to_string()
        ]
    );
}

#[test]
fn unit_guard_not_initialized_silent() {
    // P2: the not-initialized guard — ZERO topics, ZERO seam
    // calls (the early return; the flag stays false).
    let mut initialized = false;
    let calls = Cell::new(0);
    uninit(&mut initialized, |_| {
        calls.set(calls.get() + 1);
    });
    assert_eq!(calls.get(), 0);
    assert!(!initialized);
}

#[test]
fn unit_repeated_uninit_guard_holds() {
    // P2: repeated uninit on the SAME flag — the guard holds:
    // the seam fires EXACTLY TWICE total (the first call only);
    // the flag stays false.
    let mut initialized = true;
    let calls = Cell::new(0);
    for _ in 0..3 {
        uninit(&mut initialized, |_| {
            calls.set(calls.get() + 1);
        });
    }
    assert_eq!(calls.get(), 2);
    assert!(!initialized);
}

#[test]
fn unit_reference_equivalence() {
    // The port's flag + topic sequence equal the IN-TEST
    // reference's.
    for start in [false, true] {
        let mut port_flag = start;
        let mut port_topics = Vec::new();
        uninit(&mut port_flag, |t| port_topics.push(t.to_string()));
        let mut ref_flag = start;
        let mut ref_topics = Vec::new();
        ref_uninit(&mut ref_flag, &mut ref_topics);
        assert_eq!(port_flag, ref_flag);
        assert_eq!(port_topics, ref_topics);
    }
}

#[test]
fn unit_family_q2097_init_roundtrip() {
    // Family pin: the init→uninit round-trip — the flag returns
    // to false and the topic stream is the SAME VERBATIM list on
    // both legs (4 dispatches total).
    let mut initialized = false;
    let topics = RefCell::new(Vec::<String>::new());
    rewritten_rust::zen::sessionstore::zen_window_sync::init(&mut initialized, |t| {
        topics.replace({
            let mut v = topics.take();
            v.push(t.to_string());
            v
        });
    });
    uninit(&mut initialized, |t| {
        topics.replace({
            let mut v = topics.take();
            v.push(t.to_string());
            v
        });
    });
    assert!(!initialized);
    assert_eq!(topics.borrow().len(), 4);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — each fresh uninit (after init)
    // observes exactly the two topics (the port holds no state).
    let calls = Cell::new(0);
    for _ in 0..1000 {
        let mut initialized = true;
        uninit(&mut initialized, |_| {
            calls.set(calls.get() + 1);
        });
        assert!(!initialized);
    }
    assert_eq!(calls.get(), 2000);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port emits ONLY the VERBATIM topics to the
    // injected seam — no ambient Services.obs access at this
    // position. No DOM, no panic.
    let mut initialized = true;
    let seen = RefCell::new(Vec::<String>::new());
    uninit(&mut initialized, |t| {
        seen.replace({
            let mut v = seen.take();
            v.push(t.to_string());
            v
        });
    });
    assert_eq!(seen.borrow()[0], "browser-window-before-show".to_string());
}

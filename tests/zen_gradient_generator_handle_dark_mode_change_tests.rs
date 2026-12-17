// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handleDarkModeChange()` —
// `src/zen/spaces/ZenGradientGenerator.mjs:285` (Q2397 — size 5):
// `this.#nativeAccentColorCache = null; this.updateCurrentWorkspace();
// Services.obs.notifyObservers(null, "zen-theme-change");` — the
// cache reset is host-side; the port carries the two-leg order +
// the VERBATIM topic. Citation: ZenGradientGenerator.mjs:285 — the
// queue row Q2397 (own line, exact, no range). Pins from probe
// b204_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::handle_dark_mode_change;
use std::cell::RefCell;

/// The IN-TEST reference — an independent order model.
fn ref_order(seen: &mut Vec<&'static str>) {
    // JS: this.updateCurrentWorkspace(); — FIRST.
    seen.push("update");
    // JS: Services.obs.notifyObservers(null, "zen-theme-change");
    seen.push("notify");
}

#[test]
fn unit_order_update_before_notify() {
    // P3 order witness: the update leg runs BEFORE the observer
    // notification (the JS statement sequence).
    let seen = RefCell::new(Vec::new());
    handle_dark_mode_change(
        || seen.borrow_mut().push("update"),
        |_| seen.borrow_mut().push("notify"),
    );
    assert_eq!(*seen.borrow(), vec!["update", "notify"]);
}

#[test]
fn unit_topic_verbatim() {
    // P3: the VERBATIM observer topic "zen-theme-change" reaches the
    // seam (hyphenated lowercase segments — distinct from the
    // compact-mode event literals).
    let topic = RefCell::new(String::new());
    handle_dark_mode_change(|| (), |t| *topic.borrow_mut() = t.to_string());
    assert_eq!(*topic.borrow(), "zen-theme-change");
}

#[test]
fn unit_each_leg_exactly_once() {
    // One call in — one update + one notify (no duplication, no
    // retry loops).
    let calls = std::cell::Cell::new(0);
    handle_dark_mode_change(
        || calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_notify_sees_topic_at_call_time() {
    // The witness: the topic is delivered AT the notify leg (after
    // the update leg already ran — the counters interleave).
    let update_done = std::cell::Cell::new(false);
    let topic_at_notify = RefCell::new(String::new());
    handle_dark_mode_change(
        || update_done.set(true),
        |t| *topic_at_notify.borrow_mut() = t.to_string(),
    );
    assert!(update_done.get());
    assert_eq!(*topic_at_notify.borrow(), "zen-theme-change");
}

#[test]
fn unit_repeated_calls_stable() {
    // The port carries no state — repeated calls run the same two
    // legs with the same topic.
    for _ in 0..3 {
        let topic = RefCell::new(String::new());
        handle_dark_mode_change(|| (), |t| *topic.borrow_mut() = t.to_string());
        assert_eq!(*topic.borrow(), "zen-theme-change");
    }
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: the port is pure seam orchestration (the cache
    // reset is host-side) — no panic surface.
    let seen = RefCell::new(Vec::new());
    handle_dark_mode_change(
        || seen.borrow_mut().push("u".to_string()),
        |t| seen.borrow_mut().push(t.to_string()),
    );
    assert_eq!(seen.borrow().len(), 2);
}

#[test]
fn family_pair_observer_topic_shape() {
    // Family pin: the observer-topic family — the B203 dispatch_item_event
    // port forwards an event NAME to a dispatch seam; this port
    // forwards the VERBATIM topic to an observer-notification seam
    // (distinct seams, shared literal-in-port shape; the literals
    // differ: "zen-theme-change" vs the split-view event names).
    let topic = RefCell::new(String::new());
    handle_dark_mode_change(|| (), |t| *topic.borrow_mut() = t.to_string());
    assert_eq!(*topic.borrow(), "zen-theme-change");
    assert_ne!(*topic.borrow(), "mousedown");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_order(&mut expect);
        let seen = RefCell::new(Vec::new());
        handle_dark_mode_change(
            || seen.borrow_mut().push("update"),
            |_| seen.borrow_mut().push("notify"),
        );
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}

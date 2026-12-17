// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#toggleCompactMode()` — the
// leading-`#` private convention DROPPED (B171) —
// `src/zen/common/sys/ZenPGOTraining.sys.mjs:373` (Q0898 — size 5):
// `const toggled = this.#event("ZenCompactMode:Toggled");
// this.#window.gZenCompactModeManager.toggle(); await toggled;` —
// the await is host-side. Citation: ZenPGOTraining.sys.mjs:373 — the
// queue row Q0898 (own line, exact, no range). Pins from probe
// b205_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::common::toggle_compact_mode;
use std::cell::RefCell;

/// The IN-TEST reference — an independent order model.
fn ref_order(seen: &mut Vec<&'static str>) {
    // JS: const toggled = this.#event("ZenCompactMode:Toggled");
    seen.push("event");
    // JS: this.#window.gZenCompactModeManager.toggle();
    seen.push("toggle");
    // JS: await toggled; — host-side completion.
}

#[test]
fn unit_topic_verbatim() {
    // P3: the VERBATIM topic "ZenCompactMode:Toggled" reaches the
    // event seam (PascalCase + colon — DISTINCT from the B202
    // "ZenCompactMode:LayoutUpdate").
    let topic = RefCell::new(String::new());
    toggle_compact_mode(|t| *topic.borrow_mut() = t.to_string(), || ());
    assert_eq!(*topic.borrow(), "ZenCompactMode:Toggled");
}

#[test]
fn unit_order_event_before_toggle() {
    // P3 order witness: the event leg runs FIRST, the toggle leg
    // SECOND (the JS statement sequence; the await follows
    // host-side).
    let seen = RefCell::new(Vec::new());
    toggle_compact_mode(
        |_| seen.borrow_mut().push("event"),
        || seen.borrow_mut().push("toggle"),
    );
    assert_eq!(*seen.borrow(), vec!["event", "toggle"]);
}

#[test]
fn unit_each_leg_exactly_once() {
    // One call in — one event + one toggle (no duplication).
    let calls = std::cell::Cell::new(0);
    toggle_compact_mode(
        |_| calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_toggle_runs_after_topic_delivered() {
    // The witness: the toggle leg sees the topic ALREADY delivered
    // (the counters interleave in order).
    let topic_done = std::cell::Cell::new(false);
    let toggle_at = std::cell::Cell::new(-1);
    toggle_compact_mode(
        |_| topic_done.set(true),
        || {
            if topic_done.get() {
                toggle_at.set(0);
            } else {
                toggle_at.set(1);
            }
        },
    );
    assert_eq!(toggle_at.get(), 0);
}

#[test]
fn unit_repeated_calls_stable() {
    // The port carries no state — repeated calls run the same two
    // legs with the same topic.
    for _ in 0..3 {
        let topic = RefCell::new(String::new());
        toggle_compact_mode(|t| *topic.borrow_mut() = t.to_string(), || ());
        assert_eq!(*topic.borrow(), "ZenCompactMode:Toggled");
    }
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: the port is pure seam orchestration (the await
    // is host-side) — no panic surface.
    let seen = RefCell::new(Vec::new());
    toggle_compact_mode(
        |t| seen.borrow_mut().push(t.to_string()),
        || seen.borrow_mut().push("t".to_string()),
    );
    assert_eq!(seen.borrow().len(), 2);
}

#[test]
fn family_pair_compact_mode_event_topic() {
    // Family pin: the compact-mode topic family — the B202
    // dispatch_layout_update port carries "ZenCompactMode:
    // LayoutUpdate" (the LAYOUT event); this port carries
    // "ZenCompactMode:Toggled" (the TOGGLED event) — same
    // PascalCase+colon shape, DIFFERENT suffixes (witness: the two
    // literals coexist and differ).
    let topic = RefCell::new(String::new());
    toggle_compact_mode(|t| *topic.borrow_mut() = t.to_string(), || ());
    assert_eq!(*topic.borrow(), "ZenCompactMode:Toggled");
    let layout = RefCell::new(String::new());
    rewritten_rust::zen::compact_mode::dispatch_layout_update(|t| {
        *layout.borrow_mut() = t.to_string();
    });
    assert_eq!(*layout.borrow(), "ZenCompactMode:LayoutUpdate");
    assert_ne!(*topic.borrow(), *layout.borrow());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_order(&mut expect);
        let seen = RefCell::new(Vec::new());
        toggle_compact_mode(
            |_| seen.borrow_mut().push("event"),
            || seen.borrow_mut().push("toggle"),
        );
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}

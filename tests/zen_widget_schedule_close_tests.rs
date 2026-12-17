// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#scheduleClose()` — the leading-`#`
// private convention DROPPED (B171) —
// `src/zen/library/ZenLibraryWidget.sys.mjs:158` (Q1469 — size 8):
// `this.#window.clearTimeout(this.#closeTimer); this.#closeTimer =
// this.#window.setTimeout(() => { if (!this.#contextMenuOpen) {
// this.#close(); } }, CLOSE_DELAY_MS);` — the TWO synchronous legs
// (the timer callback body is host-side). Citation:
// ZenLibraryWidget.sys.mjs:158 — the queue row Q1469 (own line,
// exact, no range). Pins from probe b208_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::{schedule_close, CLOSE_DELAY_MS};

#[test]
fn unit_order_clear_before_schedule() {
    // P3 order witness: the clear leg runs FIRST (the previous
    // timer is cancelled before re-scheduling).
    let seen = std::cell::RefCell::new(Vec::new());
    schedule_close(
        || seen.borrow_mut().push("clear"),
        |_| seen.borrow_mut().push("schedule"),
    );
    assert_eq!(*seen.borrow(), vec!["clear", "schedule"]);
}

#[test]
fn unit_delay_verbatim_200() {
    // P3: the VERBATIM delay constant 200 (CLOSE_DELAY_MS, :28)
    // reaches the setTimeout seam.
    let delay = std::cell::Cell::new(0);
    schedule_close(|| (), |d| delay.set(d));
    assert_eq!(delay.get(), 200);
}

#[test]
fn unit_constant_matches_observed_literal() {
    // The port constant equals the observed original literal
    // (`const CLOSE_DELAY_MS = 200;` — ZenLibraryWidget.sys.mjs:28).
    assert_eq!(CLOSE_DELAY_MS, 200);
}

#[test]
fn unit_each_leg_exactly_once() {
    // One call in — one clear + one schedule (no duplication).
    let calls = std::cell::Cell::new(0);
    schedule_close(
        || calls.set(calls.get() + 1),
        |_| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn unit_repeated_calls_stable() {
    // The re-schedule pattern: repeated calls repeat the SAME two
    // legs in the SAME order (the JS scheduleClose is called on
    // every activity — each call clears then re-schedules).
    for _ in 0..5 {
        let seen = std::cell::RefCell::new(Vec::new());
        schedule_close(
            || seen.borrow_mut().push("c"),
            |d| {
                assert_eq!(d, 200);
                seen.borrow_mut().push("s");
            },
        );
        assert_eq!(*seen.borrow(), vec!["c", "s"]);
    }
}

#[test]
fn unit_security_no_input_surface_no_panic() {
    // Security pin: the port has NO input surface (the timer-id
    // field + the closure body are host-side) — every invocation
    // is identical.
    let calls = std::cell::Cell::new(0);
    for _ in 0..100 {
        schedule_close(
            || calls.set(calls.get() + 1),
            |_| calls.set(calls.get() + 1),
        );
    }
    assert_eq!(calls.get(), 200);
}

#[test]
fn family_pair_ordered_legs_shape() {
    // Family pin: the ordered-legs orchestration family — the B207
    // disable_all_pickers port fires TWO notify legs in strict
    // order (zap THEN picker); this port fires TWO timer legs in
    // strict order (clear THEN schedule) — witness: both record
    // their legs in the JS statement sequence.
    let boosts_seen = std::cell::RefCell::new(Vec::new());
    rewritten_rust::zen::boosts::disable_all_pickers(|_, topic| {
        boosts_seen.borrow_mut().push(topic.to_string());
    });
    assert_eq!(
        *boosts_seen.borrow(),
        vec![
            "zen-boosts-disable-zap".to_string(),
            "zen-boosts-disable-picker".to_string()
        ]
    );
    let widget_seen = std::cell::RefCell::new(Vec::new());
    schedule_close(
        || widget_seen.borrow_mut().push("clear"),
        |_| widget_seen.borrow_mut().push("schedule"),
    );
    assert_eq!(*widget_seen.borrow(), vec!["clear", "schedule"]);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let seen = std::cell::RefCell::new(Vec::new());
        schedule_close(
            || seen.borrow_mut().push("clear"),
            |d| {
                assert_eq!(d, 200);
                seen.borrow_mut().push("schedule");
            },
        );
        assert_eq!(*seen.borrow(), vec!["clear", "schedule"], "case {i}");
    }
}

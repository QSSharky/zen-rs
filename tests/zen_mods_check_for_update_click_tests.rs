// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::mods::check_for_update_click;

type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn prevent_default_handle(log: &Log) -> impl FnMut() {
    let l = log.clone();
    move || l.borrow_mut().push("prevent_default".to_string())
}

fn theme_updates_handle(log: &Log) -> impl FnMut(&str) {
    let l = log.clone();
    move |e: &str| l.borrow_mut().push(format!("theme_updates:{e}"))
}

fn reference_check_for_update_click(log: &mut Vec<String>, guard: bool, event: &str) {
    // Independent test reference for the observed contract
    // `const checkForUpdateClick = event => { if (event.target ===
    // checkForUpdates) { event.preventDefault();
    // this._checkForThemeUpdates(event); } }` (zen-settings.js:47-53):
    // guard-true → prevent_default once, then the event forwarded once;
    // guard-false → nothing at all.
    if guard {
        log.push("prevent_default".to_string());
        log.push(format!("theme_updates:{event}"));
    }
}

#[test]
fn unit_guard_true_prevents_default_then_forwards_once() {
    // Observed contract (zen-settings.js:47-53, Q0002): when the click
    // target IS the check-for-updates button (`event.target ===
    // checkForUpdates`, :48 — the element read at :13-15 is host-side),
    // the closure calls event.preventDefault() exactly once, then
    // this._checkForThemeUpdates(event) exactly once; otherwise NOTHING
    // happens. The gZenMarketplaceManager-local closure is ported as a
    // free function with FnOnce handles; the log IS the exactly-once
    // witness: the expected sequence appears exactly once, nothing else.
    let log = new_log();
    check_for_update_click(
        true,
        "click-event",
        prevent_default_handle(&log),
        theme_updates_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        ["prevent_default", "theme_updates:click-event"]
    );
    let log2 = new_log();
    check_for_update_click(
        false,
        "click-event",
        prevent_default_handle(&log2),
        theme_updates_handle(&log2),
    );
    assert!(log2.borrow().is_empty());
}

#[test]
fn contract_pinned_order_and_verbatim_event() {
    // Pin the order: prevent_default FIRST, dispatch SECOND, each exactly
    // once on the guard-true path; the event reaches the dispatch handle
    // verbatim (no trimming, no wrapping, no normalization); the
    // guard-false path stays silent — no prevent_default either.
    let log = new_log();
    check_for_update_click(
        true,
        "  spaced-event  ",
        prevent_default_handle(&log),
        theme_updates_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        ["prevent_default", "theme_updates:  spaced-event  "]
    );
}

#[test]
fn edge_case_guard_and_event_domain_vs_reference() {
    // Witness domain for the guard (true/false) crossed with the event
    // token (empty/ASCII/unicode/emoji/long/control/traversal): every
    // combination is compared against the independent reference model.
    let long_event = "x".repeat(1000);
    let events = [
        "",
        "a",
        "zenThemeMarketplaceCheckForUpdates",
        "мод-юникод-тест",
        "🦀emoji-event",
        long_event.as_str(),
        "line\nbreak",
        "tab\there",
        "../traversal/id",
    ];
    for guard in [true, false] {
        for event in events {
            let log = new_log();
            check_for_update_click(
                guard,
                event,
                prevent_default_handle(&log),
                theme_updates_handle(&log),
            );
            let mut expected = Vec::new();
            reference_check_for_update_click(&mut expected, guard, event);
            assert_eq!(log.borrow().as_slice(), expected.as_slice());
        }
    }
}

#[test]
fn no_state_deterministic() {
    // No hidden state: repeated calls with the same inputs yield the same
    // sequence every time — no memoization, no once-latching (the
    // register/remove symmetry at :55/:89 is host-side), no batching, no
    // carry-over between calls.
    let log = new_log();
    for _ in 0..3 {
        check_for_update_click(
            true,
            "evt",
            prevent_default_handle(&log),
            theme_updates_handle(&log),
        );
    }
    assert_eq!(
        log.borrow().as_slice(),
        [
            "prevent_default",
            "theme_updates:evt",
            "prevent_default",
            "theme_updates:evt",
            "prevent_default",
            "theme_updates:evt",
        ]
    );
}

#[test]
fn behavioral_consumer_click_listener_witness() {
    // Independent witness (distinct code path): init() registers the
    // closure via checkForUpdates.addEventListener("click",
    // checkForUpdateClick) (zen-settings.js:55) and removes the same
    // reference on unload (:89) — the DOM wiring and the
    // event.target===checkForUpdates comparison (:48) are host-side; the
    // unit sees only the guard result and the event token.
    let event_from_dom = "click-event-witness-3"; // stands in for the DOM event
    let log = new_log();
    check_for_update_click(
        true,
        event_from_dom,
        prevent_default_handle(&log),
        theme_updates_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        ["prevent_default", "theme_updates:click-event-witness-3"]
    );
}

#[test]
fn family_pin_guard_false_zero_side_effects() {
    // Family pin: the guard-false branch performs ZERO side effects — no
    // prevent_default, no dispatch — while guard-true performs exactly one
    // of each in that order. Contrast (observation only): the sibling
    // "ZenModsMarketplace:CheckForUpdatesFinished" listener (:59) is
    // unguarded — the guard shape belongs to the click closure alone.
    let log = new_log();
    check_for_update_click(
        false,
        "a",
        prevent_default_handle(&log),
        theme_updates_handle(&log),
    );
    check_for_update_click(
        true,
        "b",
        prevent_default_handle(&log),
        theme_updates_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        ["prevent_default", "theme_updates:b"]
    );
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Security: adversarial event tokens are DATA forwarded verbatim — the
    // unit performs no parsing, escaping, normalization or interpolation;
    // no DOM, no FFI, no string interpretation, no panic on any input
    // (guard-true forwards, guard-false stays silent).
    let payloads = [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
        "\" OR 1=1 --",
        "../../etc/passwd",
        "\u{0}nul\u{0}",
        "\u{200B}zwsp",
    ];
    for payload in payloads {
        let log = new_log();
        check_for_update_click(
            true,
            payload,
            prevent_default_handle(&log),
            theme_updates_handle(&log),
        );
        let expected = format!("theme_updates:{payload}");
        assert_eq!(
            log.borrow().as_slice(),
            ["prevent_default", expected.as_str()]
        );
        let log2 = new_log();
        check_for_update_click(
            false,
            payload,
            prevent_default_handle(&log2),
            theme_updates_handle(&log2),
        );
        assert!(log2.borrow().is_empty());
    }
}

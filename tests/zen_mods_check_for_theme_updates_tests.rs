// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::mods::check_for_theme_updates;

type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn disable_target_handle(log: &Log) -> impl FnMut(&str, bool) {
    let l = log.clone();
    move |e: &str, b: bool| l.borrow_mut().push(format!("disable:{e}:{b}"))
}

fn dispatch_handle(log: &Log) -> impl FnMut(&str) {
    let l = log.clone();
    move |name: &str| l.borrow_mut().push(format!("dispatch:{name}"))
}

fn reference_check_for_theme_updates(log: &mut Vec<String>, event: &str) {
    // Independent test reference for the observed contract
    // `_checkForThemeUpdates(event) { event.target.disabled = true;
    // document.dispatchEvent(new CustomEvent("ZenCheckForModUpdates")); }`
    // (zen-settings.js:148-153): one disabled-write carrying the
    // literal true, then one dispatch of the verbatim event name.
    log.push(format!("disable:{event}:true"));
    log.push("dispatch:ZenCheckForModUpdates".to_string());
}

#[test]
fn unit_writes_disabled_then_dispatches_exactly_once() {
    // Observed contract (zen-settings.js:148-153, Q0006): the member
    // writes event.target.disabled = true (the DOM write is host-side
    // through the handle; the literal true is ported verbatim), THEN
    // dispatches CustomEvent("ZenCheckForModUpdates") (the document and
    // CustomEvent mechanism are host-side). The event token is opaque
    // (E: ?Sized — B062 precedent); the log IS the exactly-once witness:
    // the expected sequence appears exactly once, in this order.
    let log = new_log();
    check_for_theme_updates(
        "click-event",
        disable_target_handle(&log),
        dispatch_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        ["disable:click-event:true", "dispatch:ZenCheckForModUpdates"]
    );
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pin the verbatim strings the unit owns: the disabled-write value
    // is exactly `true` (:150) and the dispatched event name is exactly
    // "ZenCheckForModUpdates" (:152 — the child-side listener of the
    // same name lives in ZenModsMarketplaceChild, :23, host-side); the
    // write happens BEFORE the dispatch (:150 before :152).
    let log = new_log();
    check_for_theme_updates(
        "  spaced-event  ",
        disable_target_handle(&log),
        dispatch_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        [
            "disable:  spaced-event  :true",
            "dispatch:ZenCheckForModUpdates"
        ]
    );
}

#[test]
fn edge_case_event_domain_vs_reference() {
    // Witness domain for the event token (empty/ASCII/unicode/emoji/
    // long/control/traversal): every token reaches the disable handle
    // verbatim; the independent reference model re-derives the expected
    // log per call.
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
    for event in events {
        let log = new_log();
        check_for_theme_updates(event, disable_target_handle(&log), dispatch_handle(&log));
        let mut expected = Vec::new();
        reference_check_for_theme_updates(&mut expected, event);
        assert_eq!(log.borrow().as_slice(), expected.as_slice());
    }
}

#[test]
fn no_state_deterministic() {
    // No hidden state: repeated calls each perform one write + one
    // dispatch — no memoization, no once-latching, no batching, no
    // carry-over between calls.
    let log = new_log();
    for event in ["a", "b", "a"] {
        check_for_theme_updates(event, disable_target_handle(&log), dispatch_handle(&log));
    }
    assert_eq!(
        log.borrow().as_slice(),
        [
            "disable:a:true",
            "dispatch:ZenCheckForModUpdates",
            "disable:b:true",
            "dispatch:ZenCheckForModUpdates",
            "disable:a:true",
            "dispatch:ZenCheckForModUpdates",
        ]
    );
}

#[test]
fn behavioral_consumer_check_click_dispatch_witness() {
    // Independent witness (distinct code path): the member is invoked
    // by the checkForUpdateClick closure (:51 — ported in B062, which
    // forwards its own event token here); the disabled-write target
    // (event.target) and the CustomEvent mechanism are host-side DOM;
    // the unit sees only the opaque event token and the two literals.
    let event_from_closure = "check-click-event-5"; // stands in for :51 forwarding
    let log = new_log();
    check_for_theme_updates(
        event_from_closure,
        disable_target_handle(&log),
        dispatch_handle(&log),
    );
    assert_eq!(
        log.borrow().as_slice(),
        [
            "disable:check-click-event-5:true",
            "dispatch:ZenCheckForModUpdates"
        ]
    );
}

#[test]
fn family_pin_unconditional_write_then_dispatch_shape() {
    // Family pin: the member is UNCONDITIONAL (no guard — contrast the
    // guarded checkForUpdateClick closure shape, :47-53, B062) and
    // always performs write-then-dispatch in that fixed order; repeated
    // calls yield one pair each — the shape every consumer sees.
    let log = new_log();
    check_for_theme_updates("x", disable_target_handle(&log), dispatch_handle(&log));
    check_for_theme_updates("y", disable_target_handle(&log), dispatch_handle(&log));
    assert_eq!(
        log.borrow().as_slice(),
        [
            "disable:x:true",
            "dispatch:ZenCheckForModUpdates",
            "disable:y:true",
            "dispatch:ZenCheckForModUpdates",
        ]
    );
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Security: adversarial event tokens are DATA recorded verbatim —
    // the unit performs no parsing, escaping, normalization or
    // interpolation; no DOM, no FFI, no string interpretation, no panic
    // on any input; the two owned literals never vary.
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
        check_for_theme_updates(payload, disable_target_handle(&log), dispatch_handle(&log));
        let expected = format!("disable:{payload}:true");
        assert_eq!(
            log.borrow().as_slice(),
            [expected.as_str(), "dispatch:ZenCheckForModUpdates"]
        );
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{start_zapping_overlay, ZapBarStatePayload};

// The observed log: every seam effect rides as a tagged string, in
// call order (the order-witness carrier — the family convention).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn push(log: &Log, entry: &str) {
    log.borrow_mut().push(entry.to_string());
}

// The per-tag entry selector: the legs SHARE one order-witness log
// (the B406 family convention) — the per-leg witnesses filter the
// tagged entries instead of separate carriers.
fn entries_with(log: &Log, prefix: &str) -> Vec<String> {
    log.borrow()
        .iter()
        .filter(|e| e.starts_with(prefix))
        .cloned()
        .collect()
}

fn mode_tag(mode: &str) -> String {
    format!("overlay:{}", mode)
}

// The full-leg recorder set: (zapbar, overlay, listeners, notify).
struct Legs {
    log: Log,
    zapbar: Log,
    overlay: Log,
    listeners: Log,
    notify: Log,
}

fn new_legs() -> Legs {
    let log = new_log();
    Legs {
        zapbar: Rc::clone(&log),
        overlay: Rc::clone(&log),
        listeners: Rc::clone(&log),
        notify: Rc::clone(&log),
        log,
    }
}

#[test]
fn unit_zap_state_guard_zero_legs() {
    // Observed contract (:283-285): the `=== STATES.ZAP` guard —
    // ZERO legs, NO writes, the None return signals the guard pass
    // for the host wiring (QUIRK 1/2 — probe Z1 pin).
    let legs = new_legs();
    let r = start_zapping_overlay(
        "zap",
        Some("focus"),
        |t, p| push(&legs.zapbar, &format!("zapbar:{}:{}", t, p.visible)),
        |m| push(&legs.overlay, &mode_tag(m)),
        || push(&legs.listeners, "listeners"),
        |t| push(&legs.notify, &format!("notify:{}", t)),
    );
    assert_eq!(r, None);
    assert!(legs.log.borrow().is_empty());
}

#[test]
fn unit_none_state_full_legs_order() {
    // Observed contract (:286-296): the «none» state takes the FULL
    // path — the written state Some(«zap») + the fixed leg order:
    // zap-bar → construct → listeners → notify (QUIRK 6 written-state
    // return — probe Z2 pin).
    let legs = new_legs();
    let r = start_zapping_overlay(
        "none",
        Some("zap"),
        |t, p| push(&legs.zapbar, &format!("zapbar:{}:{}", t, p.visible)),
        |m| push(&legs.overlay, &mode_tag(m)),
        || push(&legs.listeners, "listeners"),
        |t| push(&legs.notify, &format!("notify:{}", t)),
    );
    assert_eq!(r, Some("zap"));
    assert_eq!(
        legs.log.borrow().join("|"),
        "zapbar:ZenBoost:ZapBarState:true|overlay:zap|listeners|notify:zap-state-update"
    );
}

#[test]
fn unit_picker_state_takes_full_path() {
    // Observed contract (:283 GATE): the guard is `=== STATES.ZAP`
    // ONLY — the «picker» state TAKES the full path (the state-
    // machine quirk — probe Z3 pin; the disable_picker U5c analogue
    // mirrored).
    let legs = new_legs();
    let r = start_zapping_overlay(
        "picker",
        Some("zap"),
        |t, p| push(&legs.zapbar, &format!("zapbar:{}:{}", t, p.visible)),
        |m| push(&legs.overlay, &mode_tag(m)),
        || push(&legs.listeners, "listeners"),
        |t| push(&legs.notify, &format!("notify:{}", t)),
    );
    assert_eq!(r, Some("zap"));
    assert_eq!(
        entries_with(&legs.log, "zapbar:"),
        vec!["zapbar:ZenBoost:ZapBarState:true"]
    );
}

#[test]
fn unit_none_mode_defaults_zap_fires_gate() {
    // Observed contract (:282 default PARAMETER): the mode None
    // resolves to «zap» BEFORE the :289 gate — the None leg FIRES
    // the zap-bar leg and the construction dispatch receives the
    // RESOLVED «zap» (QUIRK 3 — probe Z4 pin — the B406 T9 None
    // passthrough now lands on the port-side default).
    let legs = new_legs();
    let r = start_zapping_overlay(
        "none",
        None,
        |t, p| push(&legs.zapbar, &format!("zapbar:{}:{}", t, p.visible)),
        |m| push(&legs.overlay, &mode_tag(m)),
        || push(&legs.listeners, "listeners"),
        |t| push(&legs.notify, &format!("notify:{}", t)),
    );
    assert_eq!(r, Some("zap"));
    assert_eq!(
        entries_with(&legs.log, "zapbar:"),
        vec!["zapbar:ZenBoost:ZapBarState:true"]
    );
    assert_eq!(entries_with(&legs.log, "overlay:"), vec!["overlay:zap"]);
}

#[test]
fn unit_focus_mode_skips_zapbar() {
    // Observed contract (:289-291 gate FALSE): the «focus» mode
    // SKIPS the zap-bar leg; the mode rides VERBATIM (resolved or
    // not) into the construction dispatch (probe Z5 pin).
    let legs = new_legs();
    let r = start_zapping_overlay(
        "none",
        Some("focus"),
        |t, p| push(&legs.zapbar, &format!("zapbar:{}:{}", t, p.visible)),
        |m| push(&legs.overlay, &mode_tag(m)),
        || push(&legs.listeners, "listeners"),
        |t| push(&legs.notify, &format!("notify:{}", t)),
    );
    assert_eq!(r, Some("zap"));
    assert!(entries_with(&legs.log, "zapbar:").is_empty());
    assert_eq!(entries_with(&legs.log, "overlay:"), vec!["overlay:focus"]);
}

#[test]
fn unit_uppercase_zap_skips_zapbar_strict() {
    // Observed contract (:289 STRICT `===`): «ZAP» is NOT the gate
    // value — the zap-bar leg SKIPS; the mode rides verbatim (QUIRK
    // 4 — probe Z6 pin — the B406 strict-compares family).
    let legs = new_legs();
    let r = start_zapping_overlay(
        "none",
        Some("ZAP"),
        |t, p| push(&legs.zapbar, &format!("zapbar:{}:{}", t, p.visible)),
        |m| push(&legs.overlay, &mode_tag(m)),
        || push(&legs.listeners, "listeners"),
        |t| push(&legs.notify, &format!("notify:{}", t)),
    );
    assert_eq!(r, Some("zap"));
    assert!(entries_with(&legs.log, "zapbar:").is_empty());
    assert_eq!(entries_with(&legs.log, "overlay:"), vec!["overlay:ZAP"]);
}

#[test]
fn unit_empty_mode_skips_zapbar() {
    // Observed contract (:289 STRICT `===`): «» is NOT «zap» — the
    // zap-bar leg SKIPS (probe Z7 pin — the falsy-mode differential:
    // the DEFAULT applies ONLY to the absent (None) mode, NOT to an
    // explicit empty string — the B301 unwrap_or shape).
    let legs = new_legs();
    let _r = start_zapping_overlay(
        "none",
        Some(""),
        |t, p| push(&legs.zapbar, &format!("zapbar:{}:{}", t, p.visible)),
        |m| push(&legs.overlay, &mode_tag(m)),
        || push(&legs.listeners, "listeners"),
        |t| push(&legs.notify, &format!("notify:{}", t)),
    );
    assert!(entries_with(&legs.log, "zapbar:").is_empty());
    assert_eq!(entries_with(&legs.log, "overlay:"), vec!["overlay:"]);
}

#[test]
fn unit_zapbar_payload_verbatim() {
    // Payload pin: the topic «ZenBoost:ZapBarState» + the payload
    // `{ visible: true }` ride VERBATIM (the :290 literals — the
    // ZapBarStatePayload carrier B302; the disable-side false leg is
    // the differential — probe Z8 pin).
    let legs = new_legs();
    start_zapping_overlay(
        "none",
        Some("zap"),
        |t, p| {
            push(&legs.zapbar, &format!("zapbar:{}:{}", t, p.visible));
            assert_eq!(p, ZapBarStatePayload { visible: true });
        },
        |m| push(&legs.overlay, &mode_tag(m)),
        || push(&legs.listeners, "listeners"),
        |t| push(&legs.notify, &format!("notify:{}", t)),
    );
    assert_eq!(
        entries_with(&legs.log, "zapbar:"),
        vec!["zapbar:ZenBoost:ZapBarState:true"]
    );
}

#[test]
fn unit_notify_and_listeners_exact_once() {
    // Quantity pin: the listeners dispatch (:295 — the Q0664 DONE
    // sibling) + the notify (:296 «zap-state-update» — the Q0690
    // DONE sibling) fire EXACTLY ONCE per full path (probe Z9/Z10).
    let legs = new_legs();
    start_zapping_overlay(
        "none",
        Some("zap"),
        |t, p| push(&legs.zapbar, &format!("zapbar:{}:{}", t, p.visible)),
        |m| push(&legs.overlay, &mode_tag(m)),
        || push(&legs.listeners, "listeners"),
        |t| push(&legs.notify, &format!("notify:{}", t)),
    );
    assert_eq!(entries_with(&legs.log, "listeners"), vec!["listeners"]);
    assert_eq!(
        entries_with(&legs.log, "notify:"),
        vec!["notify:zap-state-update"]
    );
}

#[test]
fn unit_robustness_arbitrary_states_modes_no_panic() {
    // Security/robustness pin: the state + the mode are UNTRUSTED
    // (host-extracted facts — arbitrary values) — ONLY the strict
    // «zap» state guards; the modes ride verbatim; nothing panics
    // (the Z3/Z6/Z7 family generalized).
    for state in ["zap", "none", "picker", "ZAP", "", "picker2"] {
        let legs = new_legs();
        let r = start_zapping_overlay(
            state,
            Some("focus"),
            |t, p| push(&legs.zapbar, &format!("zapbar:{}:{}", t, p.visible)),
            |m| push(&legs.overlay, &mode_tag(m)),
            || push(&legs.listeners, "listeners"),
            |t| push(&legs.notify, &format!("notify:{}", t)),
        );
        if state == "zap" {
            assert_eq!(r, None);
            assert!(legs.log.borrow().is_empty());
        } else {
            assert_eq!(r, Some("zap"));
        }
    }
}

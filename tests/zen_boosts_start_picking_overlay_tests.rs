// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::start_picking_overlay;

// The observed log: every seam effect rides as a tagged string, in
// call order (the order-witness carrier — the family convention).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn push(log: &Log, entry: &str) {
    log.borrow_mut().push(entry.to_string());
}

// The full-leg recorder set: (picker, listeners, notify).
struct Legs {
    log: Log,
    picker: Log,
    listeners: Log,
    notify: Log,
}

fn new_legs() -> Legs {
    let log = new_log();
    Legs {
        picker: Rc::clone(&log),
        listeners: Rc::clone(&log),
        notify: Rc::clone(&log),
        log,
    }
}

#[test]
fn unit_picker_guard_zero_legs() {
    // Observed contract (:300-302): the `=== STATES.PICKER` guard —
    // ZERO legs, NO writes, the None return signals the guard pass
    // (QUIRK 1/2 — probe P1/P8 pins).
    let legs = new_legs();
    let r = start_picking_overlay(
        "picker",
        || push(&legs.picker, "picker"),
        || push(&legs.listeners, "listeners"),
        |t, m| push(&legs.notify, &format!("notify:{}:{}", t, m.is_some())),
    );
    assert_eq!(r, None);
    assert!(legs.log.borrow().is_empty());
}

#[test]
fn unit_zap_state_full_path() {
    // Observed contract (:303-315): the «zap» state TAKES the full
    // path — the written state Some(«picker») + the fixed order:
    // construct → listeners → notify (the Q0675 twin differential —
    // NO zap-bar leg; probe P2/P7 pins).
    let legs = new_legs();
    let r = start_picking_overlay(
        "zap",
        || push(&legs.picker, "picker"),
        || push(&legs.listeners, "listeners"),
        |t, m| push(&legs.notify, &format!("notify:{}:{}", t, m.is_some())),
    );
    assert_eq!(r, Some("picker"));
    assert_eq!(
        legs.log.borrow().join("|"),
        "picker|listeners|notify:selector-picker-state-update:true"
    );
}

#[test]
fn unit_none_state_full_path() {
    // Observed contract (:300 GATE): the guard is `=== STATES.PICKER`
    // ONLY — «none» TAKES the full path (QUIRK 1 — probe P3 pin).
    let legs = new_legs();
    let r = start_picking_overlay(
        "none",
        || push(&legs.picker, "picker"),
        || push(&legs.listeners, "listeners"),
        |t, m| push(&legs.notify, &format!("notify:{}:{}", t, m.is_some())),
    );
    assert_eq!(r, Some("picker"));
    // The construct leg fired exactly once (the tagged-entry count —
    // the legs SHARE one order-witness log, the family convention).
    assert_eq!(
        legs.log
            .borrow()
            .iter()
            .filter(|e| e.as_str() == "picker")
            .count(),
        1
    );
}

#[test]
fn unit_notify_verbatim_onenable() {
    // Observed contract (:315): the notify topic «selector-picker-
    // state-update» + the EXPLICIT msg «onenable» ride VERBATIM —
    // the disable_picker «ondisable» twin pair (QUIRK 4 — probe P4
    // pin — the B302 U5f family).
    let legs = new_legs();
    start_picking_overlay(
        "none",
        || push(&legs.picker, "picker"),
        || push(&legs.listeners, "listeners"),
        |t, m| {
            push(&legs.notify, t);
            assert_eq!(m, Some("onenable"));
        },
    );
    assert_eq!(
        legs.log
            .borrow()
            .iter()
            .filter(|e| e.as_str() == "selector-picker-state-update")
            .count(),
        1
    );
}

#[test]
fn unit_dispatches_exact_once() {
    // Quantity pin: the construct dispatch (:305-312 — the
    // SelectorComponent + bind + initialize, HOST-side) + the
    // listeners (:314 — the Q0664 DONE sibling) + the notify (:315)
    // each fire EXACTLY ONCE per full path.
    let legs = new_legs();
    start_picking_overlay(
        "none",
        || push(&legs.picker, "picker"),
        || push(&legs.listeners, "listeners"),
        |t, m| push(&legs.notify, &format!("notify:{}:{}", t, m.is_some())),
    );
    // The legs SHARE one order-witness log — the tagged-entry counts.
    let log = legs.log.borrow();
    assert_eq!(log.iter().filter(|e| e.as_str() == "picker").count(), 1);
    assert_eq!(log.iter().filter(|e| e.as_str() == "listeners").count(), 1);
    assert_eq!(log.iter().filter(|e| e.starts_with("notify:")).count(), 1);
}

#[test]
fn unit_guard_leg_no_writes() {
    // Order/quantity pin: on the guard leg EVERY dispatch stays at
    // zero — the state write and all three legs are skipped (the
    // :300-302 early return — probe P8 pin).
    let legs = new_legs();
    let r = start_picking_overlay(
        "picker",
        || push(&legs.picker, "picker"),
        || push(&legs.listeners, "listeners"),
        |t, m| push(&legs.notify, &format!("notify:{}:{}", t, m.is_some())),
    );
    assert_eq!(r, None);
    assert_eq!(legs.picker.borrow().len(), 0);
    assert_eq!(legs.listeners.borrow().len(), 0);
    assert_eq!(legs.notify.borrow().len(), 0);
}

#[test]
fn unit_order_construct_listeners_notify() {
    // Order pin: the fixed leg order construct → listeners → notify
    // (:305-315 — the Q0675 twin shape minus the zap-bar leg; probe
    // P7 pin).
    let legs = new_legs();
    start_picking_overlay(
        "none",
        || push(&legs.picker, "construct"),
        || push(&legs.listeners, "listeners"),
        |t, m| push(&legs.notify, &format!("notify:{}:{}", t, m.is_some())),
    );
    assert_eq!(
        legs.log.borrow().join("|"),
        "construct|listeners|notify:selector-picker-state-update:true"
    );
}

#[test]
fn unit_robustness_arbitrary_states_no_panic() {
    // Security/robustness pin: the state is UNTRUSTED (host-
    // extracted fact) — ONLY the strict «picker» guards; «picker2»/
    // «ZAP»/«»/«PICKER» take the FULL path; nothing panics (QUIRK 1
    // generalized — the strict-compares family).
    for state in ["picker", "ZAP", "", "picker2", "PICKER", "none"] {
        let legs = new_legs();
        let r = start_picking_overlay(
            state,
            || push(&legs.picker, "picker"),
            || push(&legs.listeners, "listeners"),
            |t, m| push(&legs.notify, &format!("notify:{}:{}", t, m.is_some())),
        );
        if state == "picker" {
            assert_eq!(r, None);
        } else {
            assert_eq!(r, Some("picker"));
            assert_eq!(
                legs.log
                    .borrow()
                    .iter()
                    .filter(|e| e.as_str() == "picker")
                    .count(),
                1
            );
        }
    }
}

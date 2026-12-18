// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `#setZapBarVisible(visible)` —
// `src/zen/boosts/actors/ZenBoostsParent.sys.mjs:58` (Q0694 — size
// 22): the zap-bar show/remove state machine. The `#zapBar` field
// is HOST-SIDE state (zap_bar argument); the browsingContext chain
// is HOST-EXTRACT (browser argument — the ?. semantics). Pins from
// probe b304_probe.js U2a-U2i (18/18; Node v24 host-language
// reimplementation with deterministic mocks). The leading-`#`
// convention is DROPPED (B171).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::set_zap_bar_visible;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — every seam logs its dispatch; the create seam
/// returns the fixed bar handle 100.
fn run_mocked(
    log: &RefCell<Vec<String>>,
    visible: bool,
    zap_bar: Option<u64>,
    browser: Option<u64>,
    parent_present: bool,
    actor_handle: u64,
) {
    set_zap_bar_visible(
        visible,
        zap_bar,
        browser,
        parent_present,
        actor_handle,
        |bar| log.borrow_mut().push(format!("remove:{bar}")),
        |tag| {
            log.borrow_mut().push(format!("create:{tag}"));
            100
        },
        |bar, browser| {
            log.borrow_mut()
                .push(format!("assign-browser:{bar}:{browser}"));
        },
        |bar, actor| {
            log.borrow_mut().push(format!("assign-actor:{bar}:{actor}"));
        },
        |receiver, position, element| {
            log.borrow_mut()
                .push(format!("insert:{receiver}:{position}:{element}"));
        },
    );
}

// T1 (U2a) — !visible + бар ПРЕДСТАВЛЕН → ровно одна remove-нога.
#[test]
fn unit_hide_with_bar() {
    let log = new_leg_log();
    run_mocked(&log, false, Some(5), None, false, 1);
    assert_legs(&log, &["remove:5"]);
}

// T2 (U2b) — !visible + бара НЕТ → НОЛЬ ног (?.-semantics).
#[test]
fn behavioral_hide_without_bar() {
    let log = new_leg_log();
    run_mocked(&log, false, None, Some(9), false, 1);
    assert_legs(&log, &[]);
}

// T3 (U2c) — visible + бар ПРЕДСТАВЛЕН → НОЛЬ ног (guard 2).
#[test]
fn behavioral_show_existing_bar_noop() {
    let log = new_leg_log();
    run_mocked(&log, true, Some(5), Some(9), false, 1);
    assert_legs(&log, &[]);
}

// T4 (U2d) — visible + browser NULL → НОЛЬ ног; parent_present=TRUE
// НЕ консумируется (short-circuit !browser ПЕРВЫЙ).
#[test]
fn behavioral_short_circuit_null_browser() {
    let log = new_leg_log();
    run_mocked(&log, true, None, None, true, 1);
    assert_legs(&log, &[]);
}

// T5 (U2e) — visible + browser + parent_present → НОЛЬ ног (guard 3b).
#[test]
fn behavioral_nested_document_noop() {
    let log = new_leg_log();
    run_mocked(&log, true, None, Some(9), true, 1);
    assert_legs(&log, &[]);
}

// T6 (U2f) — полный show-путь: create + assign-browser + assign-actor
// + insert — ровно 4 ноги в порядке (:74-77).
#[test]
fn unit_full_show_path() {
    let log = new_leg_log();
    run_mocked(&log, true, None, Some(9), false, 3);
    assert_legs(
        &log,
        &[
            "create:zen-zap-bar",
            "assign-browser:100:9",
            "assign-actor:100:3",
            "insert:9:afterend:100",
        ],
    );
}

// T7 (U2g) — литералы «zen-zap-bar» (:74) и «afterend» (:77) VERBATIM
// + insert-receiver = browser (U2i — parentNode host-side).
#[test]
fn behavioral_literals_and_receiver() {
    let log = new_leg_log();
    run_mocked(&log, true, None, Some(42), false, 1);
    let legs = log.borrow();
    assert_eq!(legs[0], "create:zen-zap-bar");
    assert_eq!(legs[3], "insert:42:afterend:100");
}

// T8 (U2h) — порядок присвоений: browser (:75) ПЕРЕД actor (:76).
#[test]
fn behavioral_assignment_order() {
    let log = new_leg_log();
    run_mocked(&log, true, None, Some(9), false, 1);
    let legs = log.borrow();
    assert!(legs[1].starts_with("assign-browser"));
    assert!(legs[2].starts_with("assign-actor"));
}

// T9 — the PURITY: show-путь ×1000 — идентичные ноги.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, true, None, Some(7), false, 2);
        log.into_inner()
    });
    assert_eq!(legs.len(), 4);
    assert_eq!(legs[0], "create:zen-zap-bar");
    assert_eq!(legs[3], "insert:7:afterend:100");
}

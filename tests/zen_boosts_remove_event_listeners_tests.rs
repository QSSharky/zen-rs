// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `#removeEventListeners()` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:109` (Q0665 — size
// 12): the listener remover — the overlay loop UNCONDITIONAL +
// the preventable loop gated by the `#preventableEventsAdded`
// flag (host-side read → argument); the written-state false
// return. Pins from probe b302_probe.js U3a-U3e (27/27; Node v24
// host-language reimplementation with deterministic mocks). The
// handler identity + the document are HOST-SIDE — the seam
// carries (event, capture).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::remove_event_listeners;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронный шов — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the remove_event_listener seam logs (event,
/// capture); returns the written-state.
fn run_mocked(log: &RefCell<Vec<String>>, preventable_events_added: bool) -> bool {
    remove_event_listeners(preventable_events_added, |event, capture| {
        log.borrow_mut().push(format!("remove:{event}:{capture}"))
    })
}

// T1 (U3a) — флаг true → 28 ног, порядок overlay-блок →
// preventable-блок.
#[test]
fn unit_flag_true_full_sweep() {
    let log = new_leg_log();
    run_mocked(&log, true);
    let legs = log.borrow();
    assert_eq!(legs.len(), 28);
    assert_eq!(legs[0], "remove:click:true"); // OVERLAY[0]
    assert_eq!(legs[5], "remove:resize:true"); // OVERLAY[5]
    assert_eq!(legs[6], "remove:click:true"); // PREVENTABLE[0]
    assert_eq!(legs[27], "remove:pointerleave:true"); // PREVENTABLE[21]
}

// T2 (U3b) — флаг false → только 6 overlay-ног (guard :114).
#[test]
fn behavioral_flag_false_overlay_only() {
    let log = new_leg_log();
    run_mocked(&log, false);
    assert_legs(
        &log,
        &[
            "remove:click:true",
            "remove:pointerdown:true",
            "remove:pointermove:true",
            "remove:pointerup:true",
            "remove:scroll:true",
            "remove:resize:true",
        ],
    );
}

// T3 (U3c) — written-state возврат false НЕЗАВИСИМО от флага.
#[test]
fn unit_written_state_false() {
    let log1 = new_leg_log();
    let log2 = new_leg_log();
    let w1 = run_mocked(&log1, true);
    let w2 = run_mocked(&log2, false);
    assert!(!w1 && !w2, "the written state must be false both ways");
}

// T4 (U3d) — overlay-цикл БЕЗУСЛОВЕН (флаг gate'ит только второй).
#[test]
fn behavioral_overlay_unconditional() {
    let log = new_leg_log();
    run_mocked(&log, false);
    let legs = log.borrow();
    assert_eq!(legs.len(), 6, "the overlay floor must always run");
    assert!(legs.iter().all(|l| l.starts_with("remove:")));
}

// T5 (U3e) — capture true во всех ногах.
#[test]
fn unit_capture_always_true() {
    let log = new_leg_log();
    run_mocked(&log, true);
    assert!(log.borrow().iter().all(|l| l.ends_with(":true")));
}

// T6 — дельта ног между флагами: 28 − 6 = 22 (preventable-блок).
#[test]
fn behavioral_flag_delta_22() {
    let log_true = new_leg_log();
    let log_false = new_leg_log();
    run_mocked(&log_true, true);
    run_mocked(&log_false, false);
    assert_eq!(log_true.borrow().len() - log_false.borrow().len(), 22);
}

// T7 — the PURITY: оба флага ×1000 — идентичные ноги.
#[test]
fn purity_1000_both_flags() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, true);
        run_mocked(&log, false);
        log.into_inner()
    });
    assert_eq!(legs.len(), 34); // 28 + 6
    assert_eq!(legs[0], "remove:click:true");
    assert_eq!(legs[33], "remove:resize:true");
}

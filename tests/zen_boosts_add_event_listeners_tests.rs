// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `#addEventListeners()` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:92` (Q0664 — size
// 13): the listener installer — the TWO loops over the ported
// VERBATIM arrays (OVERLAY [6] + PREVENTABLE [22] — B300), the
// capture literal true, the written-state `#preventableEventsAdded
// = true` return. Pins from probe b302_probe.js U2a-U2e (27/27;
// Node v24 host-language reimplementation with deterministic
// mocks). The method bindings (:93-94) and the document are
// HOST-SIDE — the seam carries (event, capture).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::add_event_listeners;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронный шов — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the add_event_listener seam logs (event,
/// capture); returns the written-state.
fn run_mocked(log: &RefCell<Vec<String>>) -> bool {
    add_event_listeners(|event, capture| log.borrow_mut().push(format!("add:{event}:{capture}")))
}

// T1 (U2a) — полный свип: 28 ног (6 overlay + 22 preventable).
#[test]
fn unit_full_sweep_28_legs() {
    let log = new_leg_log();
    run_mocked(&log);
    assert_eq!(log.borrow().len(), 28);
}

// T2 (U2b) — первый блок = OVERLAY в исходном порядке.
#[test]
fn unit_overlay_block_order() {
    let log = new_leg_log();
    run_mocked(&log);
    let legs = log.borrow();
    let overlay_expected = [
        "add:click:true",
        "add:pointerdown:true",
        "add:pointermove:true",
        "add:pointerup:true",
        "add:scroll:true",
        "add:resize:true",
    ];
    for (i, expected) in overlay_expected.iter().enumerate() {
        assert_eq!(legs[i], *expected, "overlay leg {i}");
    }
}

// T3 (U2c) — второй блок = PREVENTABLE в исходном порядке
// (границы + хвост).
#[test]
fn behavioral_preventable_block() {
    let log = new_leg_log();
    run_mocked(&log);
    let legs = log.borrow();
    assert_eq!(legs[6], "add:click:true"); // PREVENTABLE[0]
    assert_eq!(legs[10], "add:mousemove:true"); // PREVENTABLE[4]
    assert_eq!(legs[27], "add:pointerleave:true"); // PREVENTABLE[21]
}

// T4 (U2d) — capture ВСЕГДА true (литерал :97/:101).
#[test]
fn unit_capture_always_true() {
    let log = new_leg_log();
    run_mocked(&log);
    assert!(log.borrow().iter().all(|l| l.ends_with(":true")));
}

// T5 (U2e) — written-state возврат true.
#[test]
fn unit_written_state_true() {
    let log = new_leg_log();
    let wrote = run_mocked(&log);
    assert!(wrote, "the written state must be true");
}

// T6 — размеры блоков: 6 + 22 (литеральный пин границ).
#[test]
fn behavioral_block_sizes() {
    let log = new_leg_log();
    run_mocked(&log);
    let legs = log.borrow();
    assert_eq!(legs.len(), 28);
    assert_eq!(legs[5], "add:resize:true"); // OVERLAY[5] — конец блока 1
    assert_eq!(legs[6], "add:click:true"); // PREVENTABLE[0] — начало блока 2
}

// T7 — the PURITY: полный свип ×1000 — идентичные 28 ног.
#[test]
fn purity_1000_full_sweep() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log);
        log.into_inner()
    });
    assert_eq!(legs.len(), 28);
    assert_eq!(legs[0], "add:click:true");
    assert_eq!(legs[27], "add:pointerleave:true");
}

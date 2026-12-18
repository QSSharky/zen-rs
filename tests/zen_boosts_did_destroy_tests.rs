// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `didDestroy()` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:72` (Q0662 — size
// 6): the actor-destruction handler — the conditional zap-mode
// disable (strict === ZAP) + the UNCONDITIONAL listener removal.
// Pins from probe b302_probe.js U1a-U1e (27/27; Node v24
// host-language reimplementation with deterministic mocks). The
// state read is HOST-SIDE — the value rides the argument; the two
// intra-class calls are bare dispatch seams (the host wires them
// to the sibling ports).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::did_destroy;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the two dispatch seams log their calls.
fn run_mocked(log: &RefCell<Vec<String>>, current_state: &str) {
    did_destroy(
        current_state,
        || log.borrow_mut().push("disable".to_string()),
        || log.borrow_mut().push("remove".to_string()),
    );
}

// T1 (U1a) — state ZAP → ОБЕ ноги, порядок disable → remove.
#[test]
fn unit_state_zap_both_legs() {
    let log = new_leg_log();
    run_mocked(&log, "zap");
    assert_legs(&log, &["disable", "remove"]);
}

// T2 (U1b) — state NONE → только remove (guard не сработал).
#[test]
fn behavioral_state_none_remove_only() {
    let log = new_leg_log();
    run_mocked(&log, "none");
    assert_legs(&log, &["remove"]);
}

// T3 (U1c) — state PICKER → только remove.
#[test]
fn behavioral_state_picker_remove_only() {
    let log = new_leg_log();
    run_mocked(&log, "picker");
    assert_legs(&log, &["remove"]);
}

// T4 (U1d) — «ZAP» (регистр) → только remove (=== case-sensitive).
#[test]
fn unit_case_sensitive() {
    let log = new_leg_log();
    run_mocked(&log, "ZAP");
    assert_legs(&log, &["remove"]);
}

// T5 (U1e) — remove БЕЗУСЛОВЕН: ровно одна нога в КАЖДОМ состоянии.
#[test]
fn behavioral_remove_unconditional() {
    for state in ["zap", "none", "picker", "x"] {
        let log = new_leg_log();
        run_mocked(&log, state);
        let removes = log
            .borrow()
            .iter()
            .filter(|l| l.as_str() == "remove")
            .count();
        assert_eq!(removes, 1, "state {state}: remove must fire exactly once");
    }
}

// T6 — порядок: disable ПЕРЕД remove (индексы ног).
#[test]
fn behavioral_order_disable_first() {
    let log = new_leg_log();
    run_mocked(&log, "zap");
    let legs = log.borrow();
    assert_eq!(legs[0], "disable");
    assert_eq!(legs[1], "remove");
}

// T7 — повторный вызов: каждая нога свой вызов (FnOnce-шевы на
// каждый вызов порта).
#[test]
fn behavioral_repeat_calls() {
    let log = new_leg_log();
    run_mocked(&log, "zap");
    run_mocked(&log, "zap");
    assert_legs(&log, &["disable", "remove", "disable", "remove"]);
}

// T8 — the PURITY: матрица состояний ×1000 — идентичные ноги.
#[test]
fn purity_1000_matrix() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        for state in ["zap", "none", "picker"] {
            run_mocked(&log, state);
        }
        log.into_inner()
    });
    // zap → 2 ноги (disable+remove); none → 1; picker → 1 — всего 4.
    assert_eq!(legs.len(), 4);
    assert_eq!(legs[0], "disable");
    assert_eq!(legs[1], "remove");
    assert_eq!(legs[3], "remove");
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `didDestroy()` —
// `src/zen/boosts/actors/ZenBoostsParent.sys.mjs:46` (Q0692 — size
// 6): the actor teardown — the OBSERVERS removal loop (the loop
// statement :47 is Q0693's row — INLINED per the Q0454/Q0660
// lambda-tail precedent) + the `#setZapBarVisible(false)` dispatch
// (the FALSE literal :50 port-owned). The bound `_observe` identity
// is HOST-SIDE (observe_handle). Pins from probe b304_probe.js
// U1a-U1e (18/18; Node v24 host-language reimplementation with
// deterministic mocks). Attribution: the canonical name did_destroy
// is NON-UNIQUE on the original side (didDestroy x2 — child +
// parent); this test carries the R4 citation edge (file:line above
// + the canonical import segment below). The flat re-export is
// SKIPPED (collision with child_ops::did_destroy — B290/B121/B172/
// B273 chain); the canonical path is imported.

use std::cell::RefCell;

use rewritten_rust::zen::boosts::parent_ops::did_destroy;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the remove seam logs (handle, topic); the
/// dispatch seam logs its boolean argument.
fn run_mocked(log: &RefCell<Vec<String>>, observe_handle: u64) {
    did_destroy(
        observe_handle,
        |h, t| log.borrow_mut().push(format!("remove:{h}:{t}")),
        |v| log.borrow_mut().push(format!("dispatch:{v}")),
    );
}

// T1 (U1a) — ровно 4 ноги: 3 remove (handle+topic) + dispatch(false).
#[test]
fn unit_full_chain() {
    let log = new_leg_log();
    run_mocked(&log, 7);
    assert_legs(
        &log,
        &[
            "remove:7:zen-boosts-update",
            "remove:7:zen-boosts-disable-zap",
            "remove:7:zen-boosts-disable-picker",
            "dispatch:false",
        ],
    );
}

// T2 (U1b) — порядок ног = порядок OBSERVERS (:14-18 вербатим).
#[test]
fn behavioral_observers_order() {
    let log = new_leg_log();
    run_mocked(&log, 1);
    let legs = log.borrow();
    assert_eq!(legs[0], "remove:1:zen-boosts-update");
    assert_eq!(legs[1], "remove:1:zen-boosts-disable-zap");
    assert_eq!(legs[2], "remove:1:zen-boosts-disable-picker");
}

// T3 (U1c) — dispatch-аргумент СТРОГО false (литерал :50).
#[test]
fn behavioral_dispatch_literal_false() {
    let log = new_leg_log();
    run_mocked(&log, 1);
    let legs = log.borrow();
    assert_eq!(legs[3], "dispatch:false");
}

// T4 (U1d) — handle едет через шов VERBATIM (большое значение).
#[test]
fn behavioral_handle_verbatim() {
    let log = new_leg_log();
    run_mocked(&log, 4294967296);
    let legs = log.borrow();
    assert_eq!(legs[0], "remove:4294967296:zen-boosts-update");
    assert_eq!(legs[2], "remove:4294967296:zen-boosts-disable-picker");
}

// T5 (U1e) — БЕЗ guard'ов: повторный вызов → ещё 4 ноги.
#[test]
fn behavioral_repeatable_no_guard() {
    let log = new_leg_log();
    run_mocked(&log, 1);
    run_mocked(&log, 1);
    assert_eq!(log.borrow().len(), 8, "the teardown must be repeatable");
}

// T6 — три remove-ноги РОВНО (по одной на каждый OBSERVERS-топик) +
//      топик-литералы VERBATIM.
#[test]
fn unit_three_remove_legs() {
    let log = new_leg_log();
    run_mocked(&log, 1);
    let legs = log.borrow();
    let removes: Vec<&String> = legs.iter().filter(|l| l.starts_with("remove:")).collect();
    assert_eq!(removes.len(), 3);
    assert!(removes[0].ends_with(":zen-boosts-update"));
    assert!(removes[1].ends_with(":zen-boosts-disable-zap"));
    assert!(removes[2].ends_with(":zen-boosts-disable-picker"));
}

// T7 — the PURITY: цепь ×1000 — идентичные ноги.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_mocked(&log, 3);
        log.into_inner()
    });
    assert_eq!(legs.len(), 4);
    assert_eq!(legs[0], "remove:3:zen-boosts-update");
    assert_eq!(legs[3], "dispatch:false");
}

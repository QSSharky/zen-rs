// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `observe(subject, topic)` —
// `src/zen/boosts/actors/ZenBoostsParent.sys.mjs:88` (Q0695 — size
// 13): the observer callback — the switch over the three OBSERVERS
// topics dispatching sendAsyncMessage. Pins from probe
// b304_probe.js U3abc/U3d/U3e/U3f (18/18; Node v24 host-language
// reimplementation with deterministic mocks). Attribution: the
// canonical name observe is NON-UNIQUE on the original side (x29
// definitions); this test carries the R4 citation edge (file:line
// above + the canonical import segment below). The flat re-export
// is SKIPPED (collision with the sibling observe ports —
// share_dialog / editor_ops); the canonical path is imported.

use std::cell::RefCell;

use rewritten_rust::zen::boosts::parent_ops::observe;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the send seam logs the message name.
fn run_mocked(log: &RefCell<Vec<String>>, topic: &str) {
    observe(0, topic, |m| log.borrow_mut().push(m.to_string()));
}

// T1 (U3a) — zen-boosts-update → ZenBoost:BoostDataUpdated.
#[test]
fn unit_update_mapping() {
    let log = new_leg_log();
    run_mocked(&log, "zen-boosts-update");
    assert_legs(&log, &["ZenBoost:BoostDataUpdated"]);
}

// T2 (U3b) — zen-boosts-disable-zap → ZenBoost:DisableZapMode.
#[test]
fn behavioral_disable_zap_mapping() {
    let log = new_leg_log();
    run_mocked(&log, "zen-boosts-disable-zap");
    assert_legs(&log, &["ZenBoost:DisableZapMode"]);
}

// T3 (U3c) — zen-boosts-disable-picker → ZenBoost:DisablePickerMode.
#[test]
fn behavioral_disable_picker_mapping() {
    let log = new_leg_log();
    run_mocked(&log, "zen-boosts-disable-picker");
    assert_legs(&log, &["ZenBoost:DisablePickerMode"]);
}

// T4 (U3d) — неизвестный topic → НОЛЬ ног (switch БЕЗ default).
#[test]
fn behavioral_unknown_topic_noop() {
    let log = new_leg_log();
    run_mocked(&log, "zen-unknown");
    assert_legs(&log, &[]);
}

// T5 (U3e) — subject МЁРТВ в JS-теле: любое значение → те же ноги
// (B226 signature-fidelity carry — _subject).
#[test]
fn behavioral_dead_subject() {
    let log = new_leg_log();
    observe(0, "zen-boosts-update", |m| {
        log.borrow_mut().push(m.to_string())
    });
    observe(999, "zen-boosts-update", |m| {
        log.borrow_mut().push(m.to_string())
    });
    assert_legs(
        &log,
        &["ZenBoost:BoostDataUpdated", "ZenBoost:BoostDataUpdated"],
    );
}

// T6 (U3f) — имена сообщений VERBATIM (:91/:94/:97) — ровно ОДНА нога
// на каждый известный топик.
#[test]
fn unit_message_literals_verbatim() {
    let log = new_leg_log();
    run_mocked(&log, "zen-boosts-update");
    run_mocked(&log, "zen-boosts-disable-zap");
    run_mocked(&log, "zen-boosts-disable-picker");
    assert_eq!(log.borrow().len(), 3, "exactly one leg per known topic");
}

// T7 — the PURITY: матрица топиков ×1000 — идентичные ноги.
#[test]
fn purity_1000_topic_matrix() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        for topic in [
            "zen-boosts-update",
            "zen-boosts-disable-zap",
            "zen-boosts-disable-picker",
            "zen-unknown",
        ] {
            run_mocked(&log, topic);
        }
        log.into_inner()
    });
    assert_eq!(legs.len(), 3, "the unknown topic adds no leg");
    assert_eq!(legs[0], "ZenBoost:BoostDataUpdated");
    assert_eq!(legs[2], "ZenBoost:DisablePickerMode");
}

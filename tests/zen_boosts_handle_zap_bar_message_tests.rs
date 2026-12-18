// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `#handleZapBarMessage(message)` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:178` (Q0667 — size
// 16): the chrome zap-bar interaction router — the DOUBLE guard
// (`!== ZAP || !overlay` → the early return) + the switch over
// the three message names (NO default arm). Pins from probe
// b303_probe.js U1a-U1h (18/18; Node v24 host-language
// reimplementation with deterministic mocks). The state + the
// overlay presence + message.name + message.data.selector are
// HOST-SIDE reads — they ride the arguments.

use std::cell::RefCell;

use rewritten_rust::zen::boosts::handle_zap_bar_message;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the three overlay seams log their dispatches.
fn run_mocked(
    log: &RefCell<Vec<String>>,
    current_state: &str,
    overlay_present: bool,
    message_name: &str,
    selector: &str,
) {
    handle_zap_bar_message(
        current_state,
        overlay_present,
        message_name,
        selector,
        |s| log.borrow_mut().push(format!("preview:{s}")),
        || log.borrow_mut().push("end".to_string()),
        |s| log.borrow_mut().push(format!("unzap:{s}")),
    );
}

// T1 (U1a) — ZAP + overlay + Hover → preview-нога с selector.
#[test]
fn unit_hover_preview() {
    let log = new_leg_log();
    run_mocked(&log, "zap", true, "ZenBoost:ZapBarHover", ".sel");
    assert_legs(&log, &["preview:.sel"]);
}

// T2 (U1b) — Unhover → end-нога БЕЗ selector.
#[test]
fn behavioral_unhover_end() {
    let log = new_leg_log();
    run_mocked(&log, "zap", true, "ZenBoost:ZapBarUnhover", ".sel");
    assert_legs(&log, &["end"]);
}

// T3 (U1c) — Unzap → unzap-нога с selector.
#[test]
fn behavioral_unzap() {
    let log = new_leg_log();
    run_mocked(&log, "zap", true, "ZenBoost:ZapBarUnzap", ".x");
    assert_legs(&log, &["unzap:.x"]);
}

// T4 (U1d) — state NONE → НОЛЬ ног (guard-дизъюнкция, первая
// конъюнкта).
#[test]
fn behavioral_guard_state_none() {
    let log = new_leg_log();
    run_mocked(&log, "none", true, "ZenBoost:ZapBarHover", ".sel");
    assert_legs(&log, &[]);
}

// T5 (U1e) — state PICKER → НОЛЬ ног (guard строгий !== ZAP).
#[test]
fn behavioral_guard_state_picker() {
    let log = new_leg_log();
    run_mocked(&log, "picker", true, "ZenBoost:ZapBarUnzap", ".x");
    assert_legs(&log, &[]);
}

// T6 (U1f) — overlay ОТСУТСТВУЕТ (state ZAP) → НОЛЬ ног (вторая
// конъюнкта).
#[test]
fn behavioral_guard_overlay_missing() {
    let log = new_leg_log();
    run_mocked(&log, "zap", false, "ZenBoost:ZapBarHover", ".sel");
    assert_legs(&log, &[]);
}

// T7 (U1g) — неизвестное имя → НОЛЬ ног (switch БЕЗ default).
#[test]
fn unit_unknown_name_noop() {
    let log = new_leg_log();
    run_mocked(&log, "zap", true, "ZenBoost:Whatever", ".sel");
    assert_legs(&log, &[]);
}

// T8 (U1h) — ровно ОДНА нога на валидный вызов + PURITY: матрица
// guard'ов ×1000 — идентичные ноги.
#[test]
fn purity_1000_guard_matrix() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        for state in ["zap", "none", "picker"] {
            for overlay in [true, false] {
                for name in [
                    "ZenBoost:ZapBarHover",
                    "ZenBoost:ZapBarUnhover",
                    "ZenBoost:Whatever",
                ] {
                    run_mocked(&log, state, overlay, name, ".s");
                }
            }
        }
        log.into_inner()
    });
    // Валидна ровно 1 связка (zap × true): Hover → preview +
    // Unhover → end = 2 ноги; Whatever — no-op; остальные guard.
    assert_eq!(legs.len(), 2);
    assert_eq!(legs[0], "preview:.s");
    assert_eq!(legs[1], "end");
}

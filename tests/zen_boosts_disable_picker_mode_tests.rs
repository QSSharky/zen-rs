// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `disablePickerMode()` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:423` (Q0689 — size
// 12): the picker-mode shutdown — the SAME NONE-guard + `?.`
// tear-down + listener-removal shape as disable_zap_mode, BUT
// WITHOUT the zap-bar leg; the notify carries «ondisable» (the
// explicit-argument differential). Pins from probe b302_probe.js
// U5a-U5f (27/27; Node v24 host-language reimplementation with
// deterministic mocks). The overlay object + its null-write are
// HOST-SIDE; the None leg skips the tear-down call.

use std::cell::RefCell;

use rewritten_rust::zen::boosts::disable_picker_mode;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the three seams log; the tear_down rides as
/// Option (the `?.` mirror — None::<fn()> at the null-overlay
/// call sites).
fn run_mocked(
    log: &RefCell<Vec<String>>,
    current_state: &str,
    tear_down: Option<impl FnOnce()>,
) -> Option<&'static str> {
    disable_picker_mode(
        current_state,
        tear_down,
        || log.borrow_mut().push("remove".to_string()),
        |topic, msg| {
            log.borrow_mut().push(format!(
                "notify:{topic}:{}",
                msg.map_or("null".to_string(), str::to_string)
            ));
        },
    )
}

/// The tear-down closure factory (the overlay-present leg) — the
/// lifetime bound keeps the captured borrow inside the return type
/// (E0700).
fn tear_down_leg<'a>(log: &'a RefCell<Vec<String>>) -> impl FnOnce() + 'a {
    move || log.borrow_mut().push("teardown".to_string())
}

// T1 (U5a) — guard NONE → возврат None, НОЛЬ ног.
#[test]
fn unit_guard_none_zero_legs() {
    let log = new_leg_log();
    let ret = run_mocked(&log, "none", Some(tear_down_leg(&log)));
    assert_eq!(ret, None);
    assert_legs(&log, &[]);
}

// T2 (U5b) — state PICKER + overlay → цепь teardown → remove →
// notify + возврат Some(«none»).
#[test]
fn unit_state_picker_full_chain() {
    let log = new_leg_log();
    let ret = run_mocked(&log, "picker", Some(tear_down_leg(&log)));
    assert_eq!(ret, Some("none"));
    assert_legs(
        &log,
        &[
            "teardown",
            "remove",
            "notify:selector-picker-state-update:ondisable",
        ],
    );
}

// T3 (U5c) — state ZAP → ПОЛНАЯ ветка (guard только NONE —
// КВИРК state-machine).
#[test]
fn behavioral_state_zap_full_path() {
    let log = new_leg_log();
    let ret = run_mocked(&log, "zap", Some(tear_down_leg(&log)));
    assert_eq!(ret, Some("none"));
    assert_eq!(log.borrow().len(), 3);
}

// T4 (U5d) — overlay NULL (None-нога) → tear_down ПРОПУЩЕН.
#[test]
fn behavioral_overlay_null_skips_teardown() {
    let log = new_leg_log();
    let ret = run_mocked(&log, "picker", None::<fn()>);
    assert_eq!(ret, Some("none"));
    assert_legs(
        &log,
        &["remove", "notify:selector-picker-state-update:ondisable"],
    );
}

// T5 (U5e/U5f) — notify args ТОЧНО: topic VERBATIM + msg
// «ondisable» (явный аргумент — не null-дефолт).
#[test]
fn unit_notify_args_pin() {
    let log = new_leg_log();
    run_mocked(&log, "picker", Some(tear_down_leg(&log)));
    let legs = log.borrow();
    assert_eq!(legs[2], "notify:selector-picker-state-update:ondisable");
}

// T6 — БЕЗ zapbar-ноги (дифференциал vs disable_zap_mode — цепь
// короче на 1 ногу).
#[test]
fn behavioral_no_zapbar_leg() {
    let log = new_leg_log();
    run_mocked(&log, "picker", Some(tear_down_leg(&log)));
    let legs = log.borrow();
    assert!(!legs.iter().any(|l| l.starts_with("zapbar:")));
    assert_eq!(legs.len(), 3);
}

// T7 — the PURITY: матрица состояний ×1000 — идентичные ноги.
#[test]
fn purity_1000_matrix() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        for state in ["none", "picker", "zap"] {
            run_mocked(&log, state, Some(tear_down_leg(&log)));
        }
        log.into_inner()
    });
    // none → 0 ног; picker → 3; zap → 3.
    assert_eq!(legs.len(), 6);
    assert_eq!(legs[0], "teardown");
    assert_eq!(legs[5], "notify:selector-picker-state-update:ondisable");
}

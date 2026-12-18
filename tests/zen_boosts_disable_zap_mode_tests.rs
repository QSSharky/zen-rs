// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `disableZapMode()` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:385` (Q0686 — size
// 13): the zap-mode shutdown — the NONE-guard (ANY other state
// takes the FULL path) + the `?.` tear-down chain + the listener
// removal + the `{ visible: false }` zap-bar message + the
// null-default notify; the written-state Some(«none») return.
// Pins from probe b302_probe.js U4a-U4f (27/27; Node v24
// host-language reimplementation with deterministic mocks). The
// overlay object + its null-write are HOST-SIDE; the None leg
// skips the tear-down call (the `?.` mirror).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::{disable_zap_mode, ZapBarStatePayload};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the four seams log; the tear_down rides as
/// Option (the `?.` mirror — None::<fn()> at the null-overlay
/// call sites).
fn run_mocked(
    log: &RefCell<Vec<String>>,
    current_state: &str,
    tear_down: Option<impl FnOnce()>,
) -> Option<&'static str> {
    disable_zap_mode(
        current_state,
        tear_down,
        || log.borrow_mut().push("remove".to_string()),
        |name, p| {
            log.borrow_mut()
                .push(format!("zapbar:{name}:{}", p.visible));
        },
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

// T1 (U4a) — guard NONE → возврат None, НОЛЬ ног.
#[test]
fn unit_guard_none_zero_legs() {
    let log = new_leg_log();
    let ret = run_mocked(&log, "none", Some(tear_down_leg(&log)));
    assert_eq!(ret, None);
    assert_legs(&log, &[]);
}

// T2 (U4b) — state ZAP + overlay → полная цепь + порядок +
// возврат Some(«none»).
#[test]
fn unit_state_zap_full_chain() {
    let log = new_leg_log();
    let ret = run_mocked(&log, "zap", Some(tear_down_leg(&log)));
    assert_eq!(ret, Some("none"));
    assert_legs(
        &log,
        &[
            "teardown",
            "remove",
            "zapbar:ZenBoost:ZapBarState:false",
            "notify:zap-state-update:null",
        ],
    );
}

// T3 (U4c) — overlay NULL (None-нога) → tear_down ПРОПУЩЕН,
// остаток цепи тот же.
#[test]
fn behavioral_overlay_null_skips_teardown() {
    let log = new_leg_log();
    let ret = run_mocked(&log, "zap", None::<fn()>);
    assert_eq!(ret, Some("none"));
    assert_legs(
        &log,
        &[
            "remove",
            "zapbar:ZenBoost:ZapBarState:false",
            "notify:zap-state-update:null",
        ],
    );
}

// T4 (U4d) — state PICKER → ПОЛНАЯ ветка (guard только NONE —
// КВИРК state-machine).
#[test]
fn behavioral_state_picker_full_path() {
    let log = new_leg_log();
    let ret = run_mocked(&log, "picker", Some(tear_down_leg(&log)));
    assert_eq!(ret, Some("none"));
    assert_eq!(log.borrow().len(), 4);
    assert_eq!(log.borrow()[0], "teardown");
}

// T5 (U4e) — «NONE» (регистр) → ПОЛНАЯ ветка (=== строго).
#[test]
fn unit_case_sensitive_guard() {
    let log = new_leg_log();
    let ret = run_mocked(&log, "NONE", Some(tear_down_leg(&log)));
    assert_eq!(ret, Some("none"));
    assert_eq!(log.borrow().len(), 4);
}

// T6 (U4f) — payload РОВНО { visible: false } (struct-pin через
// PartialEq) + name VERBATIM.
#[test]
fn unit_payload_struct_pin() {
    let log = new_leg_log();
    disable_zap_mode(
        "zap",
        None::<fn()>,
        || {},
        |name, p| {
            assert_eq!(name, "ZenBoost:ZapBarState");
            assert_eq!(p, ZapBarStatePayload { visible: false });
            log.borrow_mut().push("zapbar-ok".to_string());
        },
        |_, _| {},
    );
    assert_legs(&log, &["zapbar-ok"]);
}

// T7 — notify msg = None (null-дефолт едет явно — пин маркера).
#[test]
fn behavioral_notify_msg_null() {
    let log = new_leg_log();
    run_mocked(&log, "zap", Some(tear_down_leg(&log)));
    let legs = log.borrow();
    assert_eq!(legs[3], "notify:zap-state-update:null");
}

// T8 — the PURITY: матрица состояний ×1000 — идентичные ноги.
#[test]
fn purity_1000_matrix() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        for state in ["none", "zap", "picker"] {
            run_mocked(&log, state, Some(tear_down_leg(&log)));
        }
        log.into_inner()
    });
    // none → 0 ног; zap → 4; picker → 4.
    assert_eq!(legs.len(), 8);
    assert_eq!(legs[0], "teardown");
    assert_eq!(legs[7], "notify:zap-state-update:null");
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onToggleDisable(userAction = true)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1238` (Q0499 — size 11):
// `this.currentBoostData.enableColorBoost = !this.currentBoostData
// .enableColorBoost; if (userAction) { this.currentBoostData
// .changeWasMade = true; } this.updateButtonToggleVisuals();
// this.updateCurrentBoost();` — the NEGATION + the CONDITIONAL flag
// write port-side; the DEFAULT userAction=true. The SIBLING of
// onToggleInvert (Q0500 DONE) — same shape, the field
// enableColorBoost instead of smartInvert. Pins from probe
// b248_probe.js D1–D8 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::on_toggle_disable;
use std::cell::RefCell;

/// The IN-TEST reference — an independent negation + conditional
/// flag model (the onToggleInvert sibling shape).
fn ref_toggle(enable_color_boost: bool, change_was_made: bool, user_action: bool) -> (bool, bool) {
    // JS: enableColorBoost = !enableColorBoost; if (userAction) changeWasMade = true;
    let next_enable = !enable_color_boost;
    let next_flag = if user_action { true } else { change_was_made };
    (next_enable, next_flag)
}

#[test]
fn unit_negation_false_yields_true() {
    // D2: the false enableColorBoost negates to TRUE.
    let (enable, _) = on_toggle_disable(false, false, Some(true), || (), || ());
    assert!(enable);
}

#[test]
fn unit_negation_true_yields_false() {
    // D1: the true enableColorBoost negates to FALSE.
    let (enable, _) = on_toggle_disable(true, false, Some(true), || (), || ());
    assert!(!enable);
}

#[test]
fn unit_user_action_sets_flag() {
    // D3: a user action (true) writes changeWasMade = true.
    let (_, flag) = on_toggle_disable(true, false, Some(true), || (), || ());
    assert!(flag);
}

#[test]
fn unit_no_user_action_flag_untouched() {
    // D4: WITHOUT a user action (false) the flag is UNTOUCHED —
    // the pre-existing false stays false (no write at all).
    let (_, flag) = on_toggle_disable(true, false, Some(false), || (), || ());
    assert!(!flag);
}

#[test]
fn unit_no_user_action_true_flag_stays_true() {
    // D5 contrast: a PRE-EXISTING true flag under NO user action
    // stays true (the conditional write never fires).
    let (_, flag) = on_toggle_disable(true, true, Some(false), || (), || ());
    assert!(flag);
}

#[test]
fn unit_default_user_action_true() {
    // D6: the JS DEFAULT PARAMETER `userAction = true` — None maps
    // to the default: the flag write FIRES (true).
    let (_, flag) = on_toggle_disable(true, false, None, || (), || ());
    assert!(flag);
}

#[test]
fn unit_order_visuals_then_update() {
    // D7: the order witness — updateButtonToggleVisuals FIRST,
    // updateCurrentBoost SECOND (the JS statement sequence).
    let order = RefCell::new(Vec::new());
    on_toggle_disable(
        true,
        false,
        Some(true),
        || order.borrow_mut().push("visuals"),
        || order.borrow_mut().push("update"),
    );
    assert_eq!(*order.borrow(), vec!["visuals", "update"]);
}

#[test]
fn unit_both_legs_once_each() {
    // One call in — one visuals + one update leg (no duplication).
    let calls = std::cell::Cell::new(0);
    on_toggle_disable(
        true,
        false,
        Some(true),
        || calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn sibling_shape_matches_invert_port() {
    // Family pin: the onToggleDisable port MIRRORS the DONE
    // onToggleInvert port (Q0500) — SAME shape, different field:
    // both negate the input, both write the flag ONLY under a user
    // action, both run the two tail legs unconditionally (witness:
    // identical corner outcomes for the same inputs).
    for &(enable, flag, action) in &[
        (false, false, Some(true)),
        (true, false, Some(false)),
        (false, true, None),
        (true, true, Some(true)),
    ] {
        let (inv_i, inv_f) =
            rewritten_rust::zen::boosts::on_toggle_invert(enable, flag, action, || (), || ());
        let (dis_i, dis_f) = on_toggle_disable(enable, flag, action, || (), || ());
        assert_eq!(
            (inv_i, inv_f),
            (dis_i, dis_f),
            "sibling mismatch at {enable}/{flag}/{action:?}"
        );
    }
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input corner matches the independent
    // reference — stable answers, no drift (the i%4 spread covers
    // BOTH enable values AND both action shapes + the default).
    for i in 0..1000 {
        let enable = i % 2 == 0;
        let action = match i % 4 {
            0 => None,
            1 => Some(true),
            _ => Some(false),
        };
        let expect = ref_toggle(enable, false, action.unwrap_or(true));
        let (actual_enable, actual_flag) = on_toggle_disable(enable, false, action, || (), || ());
        assert_eq!((actual_enable, actual_flag), expect, "case {i}");
    }
}

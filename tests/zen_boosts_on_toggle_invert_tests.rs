// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onToggleInvert(userAction = true)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1256` (Q0500 — size 10):
// `this.currentBoostData.smartInvert = !this.currentBoostData
// .smartInvert; if (userAction) { this.currentBoostData.changeWasMade
// = true; } this.updateButtonToggleVisuals();
// this.updateCurrentBoost();` — the NEGATION + the CONDITIONAL flag
// write port-side; the DEFAULT userAction=true. Citation:
// ZenBoostsEditor.mjs:1256 — the queue row Q0500 (own line, exact,
// no range). Pins from probe b210_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_toggle_invert;
use std::cell::RefCell;

/// The IN-TEST reference — an independent negation + conditional
/// flag model.
fn ref_toggle(smart_invert: bool, change_was_made: bool, user_action: bool) -> (bool, bool) {
    // JS: smartInvert = !smartInvert; if (userAction) changeWasMade = true;
    let next_invert = !smart_invert;
    let next_flag = if user_action { true } else { change_was_made };
    (next_invert, next_flag)
}

#[test]
fn unit_negation_false_yields_true() {
    // P2: the false smartInvert negates to TRUE.
    let (invert, _) = on_toggle_invert(false, false, Some(true), || (), || ());
    assert!(invert);
}

#[test]
fn unit_negation_true_yields_false() {
    // P2: the true smartInvert negates to FALSE.
    let (invert, _) = on_toggle_invert(true, false, Some(true), || (), || ());
    assert!(!invert);
}

#[test]
fn unit_user_action_sets_flag() {
    // P2: a user action (true) writes changeWasMade = true.
    let (_, flag) = on_toggle_invert(false, false, Some(true), || (), || ());
    assert!(flag);
}

#[test]
fn unit_no_user_action_flag_untouched() {
    // P2: WITHOUT a user action (false) the flag is UNTOUCHED —
    // the pre-existing false stays false (no write at all).
    let (_, flag) = on_toggle_invert(false, false, Some(false), || (), || ());
    assert!(!flag);
}

#[test]
fn unit_no_user_action_true_flag_stays_true() {
    // P2 contrast: a PRE-EXISTING true flag under NO user action
    // stays true (the conditional write never fires).
    let (_, flag) = on_toggle_invert(false, true, Some(false), || (), || ());
    assert!(flag);
}

#[test]
fn unit_default_user_action_true() {
    // P2: the JS DEFAULT PARAMETER `userAction = true` — None maps
    // to the default: the flag write FIRES (true).
    let (_, flag) = on_toggle_invert(false, false, None, || (), || ());
    assert!(flag);
}

#[test]
fn unit_order_visuals_then_update() {
    // The order witness: updateButtonToggleVisuals FIRST,
    // updateCurrentBoost SECOND (the JS statement sequence).
    let order = RefCell::new(Vec::new());
    on_toggle_invert(
        false,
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
    on_toggle_invert(
        false,
        false,
        Some(true),
        || calls.set(calls.get() + 1),
        || calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 2);
}

#[test]
fn family_pair_conditional_write_unconditional_tail() {
    // Family pin: the conditional-member-write + unconditional-tail
    // shape — the B208 on_download_removed port writes the flag
    // ONLY on the empty-list condition, then runs the update leg
    // UNCONDITIONALLY; this port writes changeWasMade ONLY under a
    // user action, then runs the visuals + update legs
    // UNCONDITIONALLY (witness: both shapes branch on a condition
    // for the WRITE but never for the TAIL legs).
    let state = rewritten_rust::zen::library::DownloadRemovedState {
        downloads: vec![1, 2],
        recent_new_download: true,
    };
    let out = rewritten_rust::zen::library::on_download_removed(state, 1, &|| ());
    assert!(out.recent_new_download, "non-empty list keeps the flag");
    let (_, flag) = on_toggle_invert(false, false, Some(false), || (), || ());
    assert!(!flag, "no action keeps the flag");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input corner matches the independent
    // reference — stable answers, no drift (the i%4 spread covers
    // BOTH invert values AND both action shapes + the default).
    for i in 0..1000 {
        let invert = i % 2 == 0;
        let action = match i % 4 {
            0 => None,
            1 => Some(true),
            _ => Some(false),
        };
        let expect = ref_toggle(invert, false, action.unwrap_or(true));
        let (actual_invert, actual_flag) = on_toggle_invert(invert, false, action, || (), || ());
        assert_eq!((actual_invert, actual_flag), expect, "case {i}");
    }
}

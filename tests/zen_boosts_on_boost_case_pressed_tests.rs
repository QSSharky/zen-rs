// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onBoostCasePressed()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:802` (Q0487 — size 15, SYNC): the
// FOUR-WAY `==` cycle machine (uppercase→lowercase→capitalize→none→
// else-default uppercase) port-side; changeWasMade=true UNCONDITIONAL
// (tuple convention); the TWO trailing legs in order. Pins from probe
// b252_probe.js C1–C10 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::on_boost_case_pressed;
use std::cell::RefCell;

/// The IN-TEST reference — an independent cycle model.
fn ref_cycle(value: &str) -> &'static str {
    if value == "uppercase" {
        "lowercase"
    } else if value == "lowercase" {
        "capitalize"
    } else if value == "capitalize" {
        "none"
    } else {
        "uppercase"
    }
}

#[test]
fn unit_cycle_uppercase_to_lowercase() {
    // C1: "uppercase" → "lowercase" (the first branch).
    let (next, _) = on_boost_case_pressed("uppercase", || (), || ());
    assert_eq!(next, "lowercase");
}

#[test]
fn unit_cycle_lowercase_to_capitalize() {
    // C2: "lowercase" → "capitalize" (the second branch).
    let (next, _) = on_boost_case_pressed("lowercase", || (), || ());
    assert_eq!(next, "capitalize");
}

#[test]
fn unit_cycle_capitalize_to_none() {
    // C3: "capitalize" → "none" (the third branch).
    let (next, _) = on_boost_case_pressed("capitalize", || (), || ());
    assert_eq!(next, "none");
}

#[test]
fn unit_else_default_covers_none_and_unknown() {
    // C4/C5/C6: the ELSE branch is the DEFAULT — "none", unknown values
    // and the empty string all map to "uppercase".
    for value in ["none", "whatever", ""] {
        let (next, _) = on_boost_case_pressed(value, || (), || ());
        assert_eq!(next, "uppercase", "value {value:?}");
    }
}

#[test]
fn unit_case_sensitive_comparison() {
    // C9: the == comparison is case-SENSITIVE — "Uppercase" misses every
    // branch → the else-default "uppercase".
    let (next, _) = on_boost_case_pressed("Uppercase", || (), || ());
    assert_eq!(next, "uppercase");
}

#[test]
fn unit_leg_order_visuals_then_update() {
    // C7: updateCaseButtonVisuals FIRST, updateCurrentBoost SECOND.
    let order = RefCell::new(Vec::<&str>::new());
    on_boost_case_pressed(
        "uppercase",
        || order.borrow_mut().push("visuals"),
        || order.borrow_mut().push("update"),
    );
    assert_eq!(*order.borrow(), vec!["visuals", "update"]);
}

#[test]
fn unit_flag_true_on_every_branch() {
    // C8: changeWasMade=true is UNCONDITIONAL — every cycle branch writes it.
    for value in ["uppercase", "lowercase", "capitalize", "none", "unknown"] {
        let (_, flag) = on_boost_case_pressed(value, || (), || ());
        assert!(flag, "value {value:?}");
    }
}

#[test]
fn unit_full_cycle_rotation() {
    // The cycle ROTATES through all four states: uppercase → lowercase →
    // capitalize → none → uppercase (the four-press witness).
    let mut value = "uppercase";
    let mut seen = Vec::new();
    for _ in 0..4 {
        let (next, _) = on_boost_case_pressed(value, || (), || ());
        seen.push(next);
        value = next;
    }
    assert_eq!(seen, vec!["lowercase", "capitalize", "none", "uppercase"]);
}

#[test]
fn purity_1000_cycle_matrix() {
    // Purity x1000: the cycle outcome matches the independent reference
    // over the value spread — stable answers, no drift.
    for i in 0..1000 {
        let value = match i % 6 {
            0 => "uppercase",
            1 => "lowercase",
            2 => "capitalize",
            3 => "none",
            4 => "",
            _ => "weird",
        };
        let (next, flag) = on_boost_case_pressed(value, || (), || ());
        assert_eq!(next, ref_cycle(value), "case {i}");
        assert!(flag, "case {i}: the flag is unconditional");
    }
}

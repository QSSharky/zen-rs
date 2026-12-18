// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onUpdateZapButtonVisual()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:645` (Q0476 — size 11, ASYNC): the
// mode array order («zap» first); the awaits host-side (the legs
// synchronous: get → enabled → any → set — the on_update_picker_button_visual
// twin); the templates/topics/attribute/«true»/«false» STRINGS VERBATIM;
// the `enabled || any` truthiness port-side. Pins from probe b256_probe.js
// Z1–Z6 (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_update_zap_button_visual;
use std::cell::RefCell;

fn run(enabled_of: bool, any_of: bool, order: &RefCell<Vec<String>>) {
    on_update_zap_button_visual(
        |id| {
            order.borrow_mut().push(format!("get:{id}"));
            7
        },
        |topic, m| {
            order.borrow_mut().push(format!("query:{topic}:{m}"));
            if topic == "ZenBoost:ZapModeEnabled" {
                enabled_of
            } else {
                any_of
            }
        },
        |button, attr, value| {
            order
                .borrow_mut()
                .push(format!("set:{button}:{attr}:{value}"));
        },
    );
}

#[test]
fn unit_mode_order_zap_first() {
    // Z1: the mode array order — «zap» FIRST, «focus» SECOND.
    let order = RefCell::new(Vec::<String>::new());
    run(true, false, &order);
    let modes: Vec<String> = order
        .borrow()
        .iter()
        .filter(|l| l.starts_with("get:"))
        .map(|l| l.trim_start_matches("get:zen-boost-").to_string())
        .collect();
    assert_eq!(modes, vec!["zap".to_string(), "focus".to_string()]);
}

#[test]
fn unit_leg_order_per_mode() {
    // Z1b: the 4-leg block per mode — get → query(enabled) → query(any) → set.
    let order = RefCell::new(Vec::<String>::new());
    run(true, false, &order);
    assert_eq!(
        *order.borrow(),
        vec![
            "get:zen-boost-zap".to_string(),
            "query:ZenBoost:ZapModeEnabled:zap".to_string(),
            "query:ZenBoost:ZapModeAny:zap".to_string(),
            "set:7:enabled:true".to_string(),
            "get:zen-boost-focus".to_string(),
            "query:ZenBoost:ZapModeEnabled:focus".to_string(),
            "query:ZenBoost:ZapModeAny:focus".to_string(),
            "set:7:enabled:true".to_string(),
        ]
    );
}

#[test]
fn unit_template_verbatim() {
    // Z4: the «zen-boost-${mode}» template VERBATIM port-side.
    let order = RefCell::new(Vec::<String>::new());
    run(false, false, &order);
    assert_eq!(order.borrow()[0], "get:zen-boost-zap");
    assert_eq!(order.borrow()[4], "get:zen-boost-focus");
}

#[test]
fn unit_topics_verbatim() {
    // Z4b: the TWO query topics VERBATIM — the exact bytes.
    let order = RefCell::new(Vec::<String>::new());
    run(false, false, &order);
    assert_eq!(order.borrow()[1], "query:ZenBoost:ZapModeEnabled:zap");
    assert_eq!(order.borrow()[2], "query:ZenBoost:ZapModeAny:zap");
}

#[test]
fn unit_false_false_string() {
    // Z2: enabled||any false → the «false» STRING (not a bool).
    let order = RefCell::new(Vec::<String>::new());
    run(false, false, &order);
    assert_eq!(order.borrow()[3], "set:7:enabled:false");
}

#[test]
fn unit_any_only_true() {
    // Z3: the `||` truthiness — any-only → «true».
    let order = RefCell::new(Vec::<String>::new());
    run(false, true, &order);
    assert_eq!(order.borrow()[3], "set:7:enabled:true");
}

#[test]
fn purity_1000_truthiness_matrix() {
    // Purity x1000: the truthiness + the legs match the independent
    // reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let enabled = i % 2 == 0;
        let any = i % 3 == 0;
        let order = RefCell::new(Vec::<String>::new());
        run(enabled, any, &order);
        let value = if enabled || any { "true" } else { "false" };
        let legs = order.borrow();
        assert_eq!(legs[3], format!("set:7:enabled:{value}"), "case {i}");
        assert_eq!(legs[7], format!("set:7:enabled:{value}"), "case {i}");
        assert_eq!(legs.len(), 8, "case {i}");
    }
}

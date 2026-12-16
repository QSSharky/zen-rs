// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onZapButtonPressed()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:603` (Q0470): sends
// "ZenBoost:ToggleZapMode" with payload `{ mode: "zap" }`, THEN
// focuses the opener window (observed order; async-no-await quirk
// recorded in FINDINGS). Probe pins (/tmp/opencode/b102_probe.js
// P1/P3; Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::boosts::{
    on_focus_button_pressed, on_picker_button_pressed, on_zap_button_pressed, ZAP_MODE_TOGGLE_QUERY,
};
use std::cell::Cell;
use std::cell::RefCell;

#[test]
fn unit_query_then_focus_order() {
    // Probe P1: the query fires FIRST with the toggle message + the
    // zap-mode payload, THEN the focus (the recorded order).
    let order = RefCell::new(Vec::<String>::new());
    on_zap_button_pressed(
        |name, payload| {
            order
                .borrow_mut()
                .push(format!("query:{name}:{mode}", mode = payload.mode));
        },
        || order.borrow_mut().push("focus".to_string()),
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "query:ZenBoost:ToggleZapMode:zap".to_string(),
            "focus".to_string()
        ]
    );
}

#[test]
fn unit_payload_mode_zap_verbatim() {
    // Probe P1/P2: the payload carries the EXACT observed mode literal
    // "zap" (:604) — no transformation.
    let mode = RefCell::new(String::new());
    on_zap_button_pressed(
        |_name, payload| *mode.borrow_mut() = payload.mode.to_string(),
        || {},
    );
    assert_eq!(&*mode.borrow(), "zap");
}

#[test]
fn pin_query_constant() {
    // The observed literal "ZenBoost:ToggleZapMode" (:604, :610) —
    // pinned verbatim (22 chars; the picker sibling constant differs).
    assert_eq!(ZAP_MODE_TOGGLE_QUERY, "ZenBoost:ToggleZapMode");
    assert_eq!(ZAP_MODE_TOGGLE_QUERY.len(), 22);
}

#[test]
fn family_pin_focus_sibling() {
    // The pair sibling `onFocusButtonPressed` (Q0471) sends the SAME
    // message with mode "focus" — the two functions differ ONLY in the
    // mode literal (probe P2).
    let modes = RefCell::new(Vec::<String>::new());
    on_zap_button_pressed(|_n, p| modes.borrow_mut().push(p.mode.to_string()), || {});
    on_focus_button_pressed(|_n, p| modes.borrow_mut().push(p.mode.to_string()), || {});
    assert_eq!(
        *modes.borrow(),
        vec!["zap".to_string(), "focus".to_string()]
    );
}

#[test]
fn family_pin_picker_sibling_shape() {
    // The picker sibling (Q0469, DONE) sends NO payload (its send seam
    // is &str-only — a different message "ZenBoost:TogglePickerMode");
    // the button pair carries the `{ mode }` payload (probe P1).
    let picker_calls = Cell::new(0usize);
    on_picker_button_pressed(
        |name| {
            picker_calls.set(picker_calls.get() + 1);
            assert_eq!(name, "ZenBoost:TogglePickerMode");
        },
        || {},
    );
    assert_eq!(picker_calls.get(), 1);
}

#[test]
fn edge_seams_fire_once_per_call() {
    // Each seam fires EXACTLY once per call (no duplicates, no
    // omissions — the two-statement sequence).
    let queries = Cell::new(0usize);
    let focuses = Cell::new(0usize);
    on_zap_button_pressed(
        |_n, _p| queries.set(queries.get() + 1),
        || focuses.set(focuses.get() + 1),
    );
    assert_eq!(queries.get(), 1);
    assert_eq!(focuses.get(), 1);
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated calls are stateless: each fires the same sequence.
    for _ in 0..3 {
        let order = RefCell::new(Vec::<String>::new());
        on_zap_button_pressed(
            |name, payload| {
                order
                    .borrow_mut()
                    .push(format!("q:{name}:{mode}", mode = payload.mode));
            },
            || order.borrow_mut().push("f".to_string()),
        );
        assert_eq!(
            *order.borrow(),
            vec!["q:ZenBoost:ToggleZapMode:zap".to_string(), "f".to_string()]
        );
    }
}

#[test]
fn security_thousand_calls_total() {
    // 1000 calls — total, no crash (the counter witness).
    let calls = Cell::new(0usize);
    for _ in 0..1000 {
        on_zap_button_pressed(
            |_n, _p| calls.set(calls.get() + 1),
            || calls.set(calls.get() + 1),
        );
    }
    assert_eq!(calls.get(), 2000);
}

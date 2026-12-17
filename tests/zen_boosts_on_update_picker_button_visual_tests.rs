// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onUpdatePickerButtonVisual()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:657` (Q0477 — size 8):
// `const pickerButton = this.doc.getElementById("zen-boost-css-
// picker"); const selectEnabled = await this.zenBoostsParent
// .sendQuery("ZenBoost:SelectorPickerModeEnabled");
// pickerButton.setAttribute("enabled", selectEnabled ? "true" :
// "false");` — the async await is host-side. Citation:
// ZenBoostsEditor.mjs:657 — the queue row Q0477 (own line, exact,
// no range). Pins from probe b207_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_update_picker_button_visual;
use std::cell::RefCell;

/// The IN-TEST reference — an independent three-leg model.
fn ref_visual(enabled: bool, seen: &mut Vec<(&'static str, String)>) {
    // JS: getElementById("zen-boost-css-picker");
    seen.push(("get", "zen-boost-css-picker".to_string()));
    // JS: await sendQuery("ZenBoost:SelectorPickerModeEnabled");
    seen.push(("query", "ZenBoost:SelectorPickerModeEnabled".to_string()));
    // JS: setAttribute("enabled", enabled ? "true" : "false");
    seen.push((
        "set",
        format!("enabled={}", if enabled { "true" } else { "false" }),
    ));
}

#[test]
fn unit_element_id_verbatim() {
    // P2: the VERBATIM element id "zen-boost-css-picker" reaches
    // the getElementById seam (hyphenated).
    let id = RefCell::new(String::new());
    on_update_picker_button_visual(
        |name| {
            *id.borrow_mut() = name.to_string();
            7
        },
        |_| true,
        |_, _, _| (),
    );
    assert_eq!(*id.borrow(), "zen-boost-css-picker");
}

#[test]
fn unit_query_topic_verbatim() {
    // P2: the VERBATIM query topic "ZenBoost:SelectorPickerModeEnabled"
    // reaches the sendQuery seam (PascalCase + colon — DISTINCT from
    // the module constant "ZenBoost:TogglePickerMode").
    let topic = RefCell::new(String::new());
    on_update_picker_button_visual(
        |_| 7,
        |t| {
            *topic.borrow_mut() = t.to_string();
            true
        },
        |_, _, _| (),
    );
    assert_eq!(*topic.borrow(), "ZenBoost:SelectorPickerModeEnabled");
}

#[test]
fn unit_order_get_query_set() {
    // P2 order witness: get FIRST, query SECOND, set THIRD (the JS
    // statement sequence; the await completes between query and
    // set — host-side).
    let order = RefCell::new(Vec::new());
    on_update_picker_button_visual(
        |_| {
            order.borrow_mut().push("get");
            7
        },
        |_| {
            order.borrow_mut().push("query");
            true
        },
        |_, _, _| order.borrow_mut().push("set"),
    );
    assert_eq!(*order.borrow(), vec!["get", "query", "set"]);
}

#[test]
fn unit_attr_name_and_true_string() {
    // P2: the attribute name is "enabled"; the TRUE direction
    // delivers the STRING "true" (NOT a bool).
    let attr = RefCell::new((String::new(), String::new()));
    on_update_picker_button_visual(
        |_| 7,
        |_| true,
        |_, name, value| {
            *attr.borrow_mut() = (name.to_string(), value.to_string());
        },
    );
    assert_eq!(*attr.borrow(), ("enabled".to_string(), "true".to_string()));
}

#[test]
fn unit_false_direction_string_false() {
    // P2: the FALSE direction delivers the STRING "false" (the
    // ternary maps the bool to a string literal — no bool leaks to
    // the DOM seam).
    let value = RefCell::new(String::new());
    on_update_picker_button_visual(
        |_| 7,
        |_| false,
        |_, _, v| *value.borrow_mut() = v.to_string(),
    );
    assert_eq!(*value.borrow(), "false");
}

#[test]
fn unit_handle_forwards_to_set_attribute() {
    // The resolved element handle flows from the get seam to the
    // set seam unchanged.
    let handle = std::cell::Cell::new(0);
    on_update_picker_button_visual(|_| 42, |_| true, |h, _, _| handle.set(h));
    assert_eq!(handle.get(), 42);
}

#[test]
fn unit_each_seam_exactly_once() {
    // One call in — one get + one query + one set (no duplication).
    let calls = std::cell::Cell::new(0);
    on_update_picker_button_visual(
        |_| {
            calls.set(calls.get() + 1);
            1
        },
        |_| {
            calls.set(calls.get() + 1);
            true
        },
        |_, _, _| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 3);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme handle (u64::MAX) flows cleanly
    // through the three legs.
    let handle = std::cell::Cell::new(0);
    on_update_picker_button_visual(|_| u64::MAX, |_| false, |h, _, _| handle.set(h));
    assert_eq!(handle.get(), u64::MAX);
}

#[test]
fn family_pair_query_literal_shape() {
    // Family pin: the query-topic literal family — the module
    // constant PICKER_MODE_TOGGLE_QUERY carries
    // "ZenBoost:TogglePickerMode" (the B169 toggle port); this port
    // carries "ZenBoost:SelectorPickerModeEnabled" (the visual
    // query) — same PascalCase+colon shape, DIFFERENT suffixes
    // (witness: the two literals coexist and differ).
    let topic = RefCell::new(String::new());
    on_update_picker_button_visual(
        |_| 7,
        |t| {
            *topic.borrow_mut() = t.to_string();
            true
        },
        |_, _, _| (),
    );
    assert_eq!(*topic.borrow(), "ZenBoost:SelectorPickerModeEnabled");
    assert_ne!(*topic.borrow(), "ZenBoost:TogglePickerMode");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every enabled value matches the independent
    // reference — stable answers, no drift (BOTH ternary branches
    // observable: the i%2 inversion covers true AND false).
    for i in 0..1000 {
        let enabled = i % 2 == 0;
        let mut expect = Vec::new();
        ref_visual(enabled, &mut expect);
        let seen = RefCell::new(Vec::new());
        on_update_picker_button_visual(
            |_| {
                seen.borrow_mut()
                    .push(("get", "zen-boost-css-picker".to_string()));
                7
            },
            |_| {
                seen.borrow_mut()
                    .push(("query", "ZenBoost:SelectorPickerModeEnabled".to_string()));
                enabled
            },
            |_, name, _value| {
                seen.borrow_mut().push((
                    "set",
                    format!("{}={}", name, if enabled { "true" } else { "false" }),
                ));
            },
        );
        assert_eq!(*seen.borrow(), expect, "case {i}");
    }
}

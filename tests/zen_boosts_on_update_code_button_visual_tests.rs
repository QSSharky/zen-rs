// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onUpdateCodeButtonVisual()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:344` (Q0462 — size 5):
// `const button = this.doc.getElementById("zen-boost-code"); const
// hasCode = Boolean(this.currentBoostData?.customCSS?.trim());
// button.setAttribute("enabled", hasCode ? "true" : "false");` —
// SYNC + the TRIM logic. Citation: ZenBoostsEditor.mjs:344 — the
// queue row Q0462 (own line, exact, no range). Pins from probe
// b209_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::on_update_code_button_visual;
use std::cell::RefCell;

/// The IN-TEST reference — an independent Boolean-trim model.
fn ref_has_code(css: Option<&str>) -> bool {
    // JS: Boolean(customCSS?.trim()) — the trimmed emptiness test.
    match css {
        Some(text) => !text.trim().is_empty(),
        None => false,
    }
}

#[test]
fn unit_element_id_verbatim() {
    // P2: the VERBATIM element id "zen-boost-code" reaches the
    // getElementById seam (hyphenated — DISTINCT from the picker id
    // "zen-boost-css-picker").
    let id = RefCell::new(String::new());
    on_update_code_button_visual(
        |name| {
            *id.borrow_mut() = name.to_string();
            7
        },
        Some("x"),
        |_, _, _| (),
    );
    assert_eq!(*id.borrow(), "zen-boost-code");
}

#[test]
fn unit_order_get_set_no_query_leg() {
    // P2 order witness: get FIRST, set SECOND — the SYNC form has
    // NO query leg (DISTINCT from the B207 picker async form whose
    // middle leg was sendQuery).
    let order = RefCell::new(Vec::new());
    on_update_code_button_visual(
        |_| {
            order.borrow_mut().push("get");
            7
        },
        Some("x"),
        |_, _, _| order.borrow_mut().push("set"),
    );
    assert_eq!(*order.borrow(), vec!["get", "set"]);
}

#[test]
fn unit_text_yields_true_string() {
    // P2: non-empty customCSS — the STRING "true" (NOT a bool).
    let value = RefCell::new(String::new());
    on_update_code_button_visual(
        |_| 7,
        Some("code-text"),
        |_, _, v| *value.borrow_mut() = v.to_string(),
    );
    assert_eq!(*value.borrow(), "true");
}

#[test]
fn unit_null_yields_false_string() {
    // P2: the null chain break (currentBoostData OR customCSS null)
    // — Boolean(undefined) false — the STRING "false".
    let value = RefCell::new(String::new());
    on_update_code_button_visual(|_| 7, None, |_, _, v| *value.borrow_mut() = v.to_string());
    assert_eq!(*value.borrow(), "false");
}

#[test]
fn unit_empty_yields_false_string() {
    // P2: the EMPTY customCSS — Boolean("") false — "false".
    let value = RefCell::new(String::new());
    on_update_code_button_visual(
        |_| 7,
        Some(""),
        |_, _, v| *value.borrow_mut() = v.to_string(),
    );
    assert_eq!(*value.borrow(), "false");
}

#[test]
fn unit_whitespace_yields_false_string() {
    // P2 TRIM witness: the WHITESPACE-ONLY customCSS — trim()
    // yields "" — Boolean("") false — "false" (the trim IS logic).
    let value = RefCell::new(String::new());
    on_update_code_button_visual(
        |_| 7,
        Some("   \t "),
        |_, _, v| *value.borrow_mut() = v.to_string(),
    );
    assert_eq!(*value.borrow(), "false");
}

#[test]
fn unit_padded_text_yields_true_string() {
    // P2 TRIM witness: the PADDED text — trim() leaves non-empty —
    // Boolean non-empty TRUE — "true".
    let value = RefCell::new(String::new());
    on_update_code_button_visual(
        |_| 7,
        Some("  x  "),
        |_, _, v| *value.borrow_mut() = v.to_string(),
    );
    assert_eq!(*value.borrow(), "true");
}

#[test]
fn unit_attr_name_and_handle_forwarding() {
    // The attribute name "enabled" + the resolved button handle
    // reach the setAttribute seam.
    let pair = RefCell::new((String::new(), 0u64));
    on_update_code_button_visual(
        |_| 42,
        Some("x"),
        |h, name, _| {
            *pair.borrow_mut() = (name.to_string(), h);
        },
    );
    assert_eq!(*pair.borrow(), ("enabled".to_string(), 42));
}

#[test]
fn family_pair_sibling_visual_updater() {
    // Family pin: the sibling visual updaters — the B207
    // onUpdatePickerButtonVisual port carries the SAME "enabled"/
    // "true"/"false" literals (the query-topic leg DIFFERS: the
    // picker queries "ZenBoost:SelectorPickerModeEnabled" async,
    // this port has NO query leg — SYNC; witness: both deliver the
    // same string triple, the legs differ).
    let picker_value = RefCell::new(String::new());
    rewritten_rust::zen::boosts::on_update_picker_button_visual(
        |_| 1,
        |_| true,
        |_, _, v| *picker_value.borrow_mut() = v.to_string(),
    );
    let code_value = RefCell::new(String::new());
    on_update_code_button_visual(
        |_| 1,
        Some("x"),
        |_, _, v| *code_value.borrow_mut() = v.to_string(),
    );
    assert_eq!(*picker_value.borrow(), "true");
    assert_eq!(*code_value.borrow(), "true");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every css shape matches the independent
    // reference — stable answers, no drift (the i%4 spread covers
    // null/empty/whitespace/text — ALL FOUR Boolean corners).
    for i in 0..1000 {
        let css = match i % 4 {
            0 => None,
            1 => Some(""),
            2 => Some("  "),
            _ => Some("ok"),
        };
        let expect = ref_has_code(css);
        let value = RefCell::new(String::new());
        on_update_code_button_visual(|_| 1, css, |_, _, v| *value.borrow_mut() = v.to_string());
        assert_eq!(
            *value.borrow(),
            if expect { "true" } else { "false" },
            "case {i}"
        );
    }
}

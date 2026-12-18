// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onFontChange(font)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1424` (Q0507 — size 11):
// `if (this.currentBoostData.fontFamily == font) { this
// .currentBoostData.fontFamily = ""; } else { this.currentBoostData
// .fontFamily = font; } this.updateFontButtonVisuals();
// this.currentBoostData.changeWasMade = true; this.updateCurrentBoost();` —
// the SAME-FONT-CLEAR branch port-side; changeWasMade=true UNCONDITIONAL
// (contrast onToggleInvert's conditional flag). Pins from probe
// b250_probe.js F1–F7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::{
    on_font_button_click, on_font_change, on_font_dropdown_select, FontClickEvent,
};
use std::cell::RefCell;

/// The IN-TEST reference — an independent same-font-clear model (the output
/// borrows from the `font` parameter — the same E0106 disambiguation as the
/// port).
fn ref_font<'a>(family: &str, font: &'a str) -> (&'a str, bool) {
    // JS: fontFamily == font → "" (clear); else → font (set); flag always true.
    if family == font {
        ("", true)
    } else {
        (font, true)
    }
}

#[test]
fn unit_same_font_clears_to_empty() {
    // F1: selecting the SAME font clears the override to the VERBATIM "".
    let (family, _) = on_font_change("Arial", "Arial", || (), || ());
    assert_eq!(family, "");
}

#[test]
fn unit_different_font_sets() {
    // F2: a DIFFERENT font sets the family verbatim.
    let (family, _) = on_font_change("Arial", "Times", || (), || ());
    assert_eq!(family, "Times");
}

#[test]
fn unit_case_sensitive_comparison() {
    // F3: the == comparison is case-SENSITIVE — "arial" ≠ "Arial" → SET.
    let (family, _) = on_font_change("Arial", "arial", || (), || ());
    assert_eq!(family, "arial");
}

#[test]
fn unit_empty_equals_empty_clears_noop() {
    // F7: "" == "" → the clear branch (a no-op write of "").
    let (family, flag) = on_font_change("", "", || (), || ());
    assert_eq!(family, "");
    assert!(flag);
}

#[test]
fn unit_leg_order_visuals_then_update() {
    // F4: updateFontButtonVisuals FIRST, updateCurrentBoost SECOND.
    let order = RefCell::new(Vec::new());
    on_font_change(
        "Arial",
        "Times",
        || order.borrow_mut().push("visuals"),
        || order.borrow_mut().push("update"),
    );
    assert_eq!(*order.borrow(), vec!["visuals", "update"]);
}

#[test]
fn unit_flag_true_on_both_branches() {
    // F5/F5b: changeWasMade=true is UNCONDITIONAL — both branches write it.
    let (_, clear_flag) = on_font_change("Arial", "Arial", || (), || ());
    let (_, set_flag) = on_font_change("Arial", "Times", || (), || ());
    assert!(clear_flag, "clear branch writes the flag");
    assert!(set_flag, "set branch writes the flag");
}

#[test]
fn unit_b079_seam_compatibility() {
    // SEAM-WAITING BONUS: the B079 DONE ports take `on_font_change:
    // impl FnOnce(&str)` — the host wires THIS port into those seams; the
    // shapes compose (the closure captures the carrier state + the tail seams).
    // The recorder carries OWNED strings — the closure-parameter borrow must
    // not escape the RefCell (invariance — the B247/B248 E0521 lesson).
    let order = RefCell::new(Vec::<String>::new());
    on_font_dropdown_select("Arial", |font| {
        let (family, _) = on_font_change("Arial", font, || (), || ());
        order.borrow_mut().push(family.to_string());
    });
    assert_eq!(order.borrow().len(), 1);
    assert_eq!(order.borrow()[0], String::new());
    on_font_button_click(
        &FontClickEvent,
        |_| Some("Times".to_string()),
        |font| {
            let (family, _) = on_font_change("Arial", font, || (), || ());
            order.borrow_mut().push(family.to_string());
        },
    );
    assert_eq!(order.borrow().len(), 2);
    assert_eq!(order.borrow()[0], String::new());
    assert_eq!(order.borrow()[1], "Times");
}

#[test]
fn purity_1000_matrix_against_reference() {
    // Purity x1000: the written pair matches the independent reference over
    // the family/font spread (equal, different, case-differing, empty) —
    // stable answers, no drift.
    for i in 0..1000 {
        let family = match i % 4 {
            0 => "Arial",
            1 => "",
            2 => "arial",
            _ => "Times",
        };
        let font = match i % 5 {
            0 => "Arial",
            1 => "Times",
            2 => "",
            3 => "ARIAL",
            _ => "arial",
        };
        let expect = ref_font(family, font);
        let (actual_family, actual_flag) = on_font_change(family, font, || (), || ());
        assert_eq!((actual_family, actual_flag), expect, "case {i}");
    }
}

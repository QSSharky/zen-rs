// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onFontDropdownSelect(event)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1413-1416` (Q0506); the JSDoc
// block `ZenBoostsEditor.mjs:1409-1412` ("Handles font dropdown
// selection changes to change the selected font family") documents the
// contract.
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{on_font_button_click, on_font_dropdown_select, FontClickEvent};

/// Run the unit once per value with a recording font-change seam;
/// returns the values received (in order) and the total dispatch count.
fn run(values: &[&str]) -> (Vec<String>, u64) {
    let seen: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let fired: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    for &v in values {
        let recorder = Rc::clone(&seen);
        let counter = Rc::clone(&fired);
        on_font_dropdown_select(v, move |s| {
            recorder.borrow_mut().push(s.to_string());
            counter.set(counter.get() + 1);
        });
    }
    let values = seen.borrow().clone();
    (values, fired.get())
}

#[test]
fn unit_forwards_select_value_unchanged() {
    // Observed contract (`ZenBoostsEditor.mjs:1413-1416`): the handler
    // reads the dropdown's `event.target` value (the select extraction
    // is a caller seam) and delegates it verbatim to the font-change
    // handler — one value in, the same value out.
    let (values, fired) = run(&["Inter"]);
    assert_eq!(values, vec!["Inter".to_string()]);
    assert_eq!(fired, 1);
}

#[test]
fn unit_no_dedup_no_loop_at_this_level() {
    // The JS handler has no iteration and no deduplication — repeated
    // identical values each dispatch (any collapsing would belong to
    // the NOT_STARTED font-change seam, recorded, not fabricated).
    let (values, fired) = run(&["a", "a", "a"]);
    assert_eq!(values, vec!["a".to_string(); 3]);
    assert_eq!(fired, 3);
}

#[test]
fn edge_empty_value_passes_through() {
    // A dropdown with nothing selected reports an empty value; the
    // handler performs no filtering — the empty string is forwarded.
    let (values, fired) = run(&[""]);
    assert_eq!(values, vec![String::new()]);
    assert_eq!(fired, 1);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (distinct code path): the model of the
    // handler is a sequence recorder — each call appends its value.
    // A font-family domain runs through both; the sequences match.
    let domain: [&str; 6] = ["Inter", "Noto Sans", "", "Шрифт", "a\tb", "mono; drop"];
    let mut reference: Vec<String> = Vec::new();
    for v in domain {
        reference.push(v.to_string());
    }
    let (ported, fired) = run(&domain);
    assert_eq!(ported, reference);
    assert_eq!(fired, 6);
}

#[test]
fn edge_values_pass_through_byte_for_byte() {
    // The select value is opaque to this handler: metacharacters,
    // unicode, control characters, NUL and a very long value arrive
    // unchanged — no normalization, no trimming, no escaping.
    let long = "x".repeat(10_000);
    let domain: [&str; 6] = [
        "a*b?.",
        "Модуль",
        "ctrl\x01char",
        "a\0b",
        "line\r\n",
        long.as_str(),
    ];
    let (values, fired) = run(&domain);
    assert_eq!(
        values,
        domain
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<String>>()
    );
    assert_eq!(fired, 6);
}

#[test]
fn family_pin_button_handler_extraction_distinct() {
    // Family pin: the sibling font-BUTTON handler (Q0505) extracts the
    // font through a data seam with an empty-string fallback, while
    // THIS dropdown handler forwards the raw select value directly —
    // two delegation paths into the same downstream font-change
    // concern. The witness: with a missing font-data seam the button
    // path yields the empty fallback, the dropdown path is untouched
    // by extraction semantics.
    let mut button_seen = String::new();
    on_font_button_click(&FontClickEvent, |_| None, |s| button_seen = s.to_string());
    assert_eq!(button_seen, "");
    let (values, fired) = run(&["Inter"]);
    assert_eq!(values, vec!["Inter".to_string()]);
    assert_eq!(fired, 1);
}

#[test]
fn security_no_dom_no_ffm_surface() {
    // Security: the unit's surface is exactly (&str, FnOnce(&str)) —
    // no DOM event type, no window, no FFM surface. Adversarial values
    // (NUL, traversal, control characters, 10k length) pass through
    // unchanged with exactly one dispatch per call — no interpretation,
    // no state touched beyond the seam.
    let long = "x".repeat(10_000);
    let cases: [&str; 6] = ["a\0b", "../etc", "\n", "\r", "профиль\0", long.as_str()];
    for case in cases {
        let (values, fired) = run(&[case]);
        assert_eq!(values, vec![case.to_string()]);
        assert_eq!(fired, 1);
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onCodeEditorChange()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:334` (Q0461): reads the editor
// text, writes it to currentBoostData.customCSS, sets
// changeWasMade=true, then onUpdateCodeButtonVisual() +
// updateCurrentBoost() (observed order; both dependents NOT_STARTED —
// seams). Probe pins (/tmp/opencode/b102_probe.js P6/P7; Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{on_code_editor_change, BoostDataWrite};
use std::cell::Cell;
use std::cell::RefCell;

/// The recording harness: the call order plus the captured write.
#[derive(Default)]
struct Recorder {
    order: RefCell<Vec<String>>,
    write: RefCell<Option<BoostDataWrite>>,
}

#[test]
fn unit_sequence_order() {
    // Probe P6: the order get_text → write → visual → update (the
    // recorded sequence; a swapped order fails the compare).
    let rec = Recorder::default();
    on_code_editor_change(
        || {
            rec.order.borrow_mut().push("getText".to_string());
            "body { color: red; }".to_string()
        },
        |write| {
            rec.order.borrow_mut().push("write".to_string());
            *rec.write.borrow_mut() = Some(write);
        },
        || rec.order.borrow_mut().push("visual".to_string()),
        || rec.order.borrow_mut().push("update".to_string()),
    );
    assert_eq!(
        *rec.order.borrow(),
        vec![
            "getText".to_string(),
            "write".to_string(),
            "visual".to_string(),
            "update".to_string()
        ]
    );
}

#[test]
fn unit_write_carries_text_and_true() {
    // Probe P6: the write carries the EXACT editor text and the
    // changeWasMade literal true (:335-336).
    let rec = Recorder::default();
    on_code_editor_change(
        || "css-text".to_string(),
        |write| *rec.write.borrow_mut() = Some(write),
        || {},
        || {},
    );
    let write = rec.write.borrow().clone().expect("write fired");
    assert_eq!(write.custom_css, "css-text");
    assert!(write.change_was_made);
}

#[test]
fn edge_empty_text_flows_empty() {
    // Probe P7: the empty editor text flows as the empty string (no
    // substitution, no skip).
    let rec = Recorder::default();
    on_code_editor_change(
        String::new,
        |write| *rec.write.borrow_mut() = Some(write),
        || {},
        || {},
    );
    let write = rec.write.borrow().clone().expect("write fired");
    assert!(write.custom_css.is_empty());
    assert!(write.change_was_made);
}

#[test]
fn pin_change_was_made_always_true() {
    // Probe P7: changeWasMade is the `true` literal at this position
    // (:336) — independent of the text content.
    for text in ["", "a", "long\nmultiline\ncss", "домен.рф"] {
        let rec = Recorder::default();
        on_code_editor_change(
            move || text.to_string(),
            |write| *rec.write.borrow_mut() = Some(write),
            || {},
            || {},
        );
        assert!(rec.write.borrow().clone().expect("write").change_was_made);
    }
}

#[test]
fn family_pin_carrier_shape() {
    // The carrier holds EXACTLY the two written members (customCSS,
    // changeWasMade) — a manually constructed carrier compares equal
    // to the unit's write (no fabricated members).
    let rec = Recorder::default();
    on_code_editor_change(
        || "t".to_string(),
        |write| *rec.write.borrow_mut() = Some(write),
        || {},
        || {},
    );
    assert_eq!(
        *rec.write.borrow(),
        Some(BoostDataWrite {
            custom_css: "t".to_string(),
            change_was_made: true,
        })
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated calls are stateless: identical sequences each time.
    for _ in 0..3 {
        let rec = Recorder::default();
        on_code_editor_change(
            || "x".to_string(),
            |write| *rec.write.borrow_mut() = Some(write),
            || rec.order.borrow_mut().push("v".to_string()),
            || rec.order.borrow_mut().push("u".to_string()),
        );
        assert_eq!(*rec.order.borrow(), vec!["v".to_string(), "u".to_string()]);
    }
}

#[test]
fn security_thousand_calls_total() {
    // 1000 calls — total, no crash, every call completes the sequence
    // (the counter witness: 4 seams per call).
    let calls = Cell::new(0usize);
    for _ in 0..1000 {
        on_code_editor_change(
            || "t".to_string(),
            |_w| calls.set(calls.get() + 1),
            || calls.set(calls.get() + 1),
            || calls.set(calls.get() + 1),
        );
    }
    assert_eq!(calls.get(), 3000);
}

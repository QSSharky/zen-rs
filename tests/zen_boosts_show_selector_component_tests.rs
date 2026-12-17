// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `showSelectorComponent()` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:379` (Q0592): the
// selector-component SHOW (TWO effects in the FIXED order —
// visibility "visible" FIRST, then the Q0593 position seam).
// Family-pair import (the B128 scheme): hide_selector_component
// (Q0591) pins the pair. Pins from probe b135_probe.js P5/P6/P7/P8
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenSelectorComponent.sys.mjs:379 — the queue
// row Q0592 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{hide_selector_component, show_selector_component};

/// Run the port; the record lands in `log`.
fn run(selector_component: u64, log: &Rc<RefCell<Vec<String>>>) {
    let log_v = Rc::clone(log);
    let log_p = Rc::clone(log);
    show_selector_component(
        selector_component,
        move |el, value| {
            log_v.borrow_mut().push(format!("visibility:{el}:{value}"));
        },
        move || log_p.borrow_mut().push("position".to_string()),
    );
}

/// Independent reference (ZenSelectorComponent.sys.mjs:380-381):
/// the fixed order.
fn reference(selector_component: u64) -> Vec<String> {
    vec![
        format!("visibility:{selector_component}:visible"),
        "position".to_string(),
    ]
}

#[test]
fn unit_sequence_order() {
    // P5a/P5c: visibility FIRST, then the position call.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, &log);
    assert_eq!(log.borrow().clone(), reference(5));
}

#[test]
fn unit_literal_verbatim_visible() {
    // P5b: the VERBATIM "visible" visibility value.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, &log);
    assert_eq!(log.borrow()[0], "visibility:5:visible");
}

#[test]
fn unit_position_called_exactly_once() {
    // P5c: the position seam (the Q0593 host wiring) fires
    // EXACTLY once, AFTER the visibility write.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec.iter().filter(|e| *e == "position").count(), 1);
    let vis_pos = rec
        .iter()
        .position(|e| e.starts_with("visibility"))
        .expect("vis");
    let pos_pos = rec.iter().position(|e| *e == "position").expect("pos");
    assert!(vis_pos < pos_pos);
}

#[test]
fn unit_target_is_selector_component() {
    // The write targets the selector_component handle (identity
    // pass-through).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(99, &log);
    assert!(log.borrow()[0].starts_with("visibility:99:"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The handle matrix against the independent reference.
    for selector_component in [1_u64, 5, 99, u64::MAX] {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(selector_component, &log);
        assert_eq!(
            log.borrow().clone(),
            reference(selector_component),
            "el={selector_component}"
        );
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P6: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(5, &log);
        assert_eq!(log.borrow().clone(), reference(5), "i={i}");
    }
}

#[test]
fn security_handles_travel_as_data() {
    // P7a: the handle is OPAQUE DATA (u64) — travels verbatim.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, &log);
    assert_eq!(log.borrow()[0], format!("visibility:{}:visible", u64::MAX));
}

#[test]
fn family_link_hide_pair_q0593() {
    // P5d/P8a/P8c: the hide/show pair (the B128 scheme) + the
    // Q0593 setSelectorComponentPosition seam (queued, size 45 —
    // the B100 precedent: queued methods are seams).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_h = Rc::clone(&log);
    hide_selector_component(5, move |el, value| {
        log_h.borrow_mut().push(format!("visibility:{el}:{value}"));
    });
    run(5, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "visibility:5:hidden");
    assert_eq!(rec[1], "visibility:5:visible");
    assert_eq!(rec[2], "position");
}

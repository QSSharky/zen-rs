// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `hideSelectorComponent()` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:372` (Q0591): the
// selector-component HIDE (ONE effect — visibility "hidden").
// Family-pair import (the B128 scheme): show_selector_component
// (Q0592) pins the pair. Pins from probe b135_probe.js P4/P6/P7/P8
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenSelectorComponent.sys.mjs:372 — the queue
// row Q0591 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{hide_selector_component, show_selector_component};

/// Run the port; the record lands in `log`.
fn run(selector_component: u64, log: &Rc<RefCell<Vec<String>>>) {
    let log_set = Rc::clone(log);
    hide_selector_component(selector_component, move |el, value| {
        log_set
            .borrow_mut()
            .push(format!("visibility:{el}:{value}"));
    });
}

/// Independent reference (ZenSelectorComponent.sys.mjs:373).
fn reference(selector_component: u64) -> Vec<String> {
    vec![format!("visibility:{selector_component}:hidden")]
}

#[test]
fn unit_literal_verbatim() {
    // P4b: the VERBATIM "hidden" visibility value.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, &log);
    assert_eq!(log.borrow().clone(), vec!["visibility:5:hidden"]);
}

#[test]
fn unit_target_is_selector_component() {
    // The write targets the selector_component handle (the
    // this.selectorComponent field — identity pass-through).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(99, &log);
    assert!(log.borrow()[0].starts_with("visibility:99:"));
}

#[test]
fn unit_single_effect() {
    // P4a: ONE effect per call.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, &log);
    assert_eq!(log.borrow().len(), 1);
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
    assert_eq!(
        log.borrow().clone(),
        vec![format!("visibility:{}:hidden", u64::MAX)]
    );
}

#[test]
fn family_link_show_pair() {
    // P5d/P8a: the hide/show pair — SAME target, DIFFERENT
    // literal (the B128 family-pair scheme): hide "hidden" vs
    // show "visible" + the Q0593 position seam.
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_v = Rc::clone(&log);
    let log_p = Rc::clone(&log);
    run(5, &log);
    show_selector_component(
        5,
        move |el, value| {
            log_v.borrow_mut().push(format!("visibility:{el}:{value}"));
        },
        move || log_p.borrow_mut().push("position".to_string()),
    );
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "visibility:5:hidden");
    assert_eq!(rec[1], "visibility:5:visible");
    assert_eq!(rec[2], "position");
}

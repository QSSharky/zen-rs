// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `hideHoverDiv()` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:346` (Q0588): the
// hover-div HIDE (ONE effect — display "none"). Family-pair import
// (the B128 scheme): show_hover_div (Q0589) pins the pair. Pins
// from probe b135_probe.js P1/P2/P6/P7/P8 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenSelectorComponent.sys.mjs:346 — the queue row
// Q0588 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{hide_hover_div, show_hover_div};

/// Run the port; the record lands in `log`.
fn run(hover_div: u64, log: &Rc<RefCell<Vec<String>>>) {
    let log_set = Rc::clone(log);
    hide_hover_div(hover_div, move |el, value| {
        log_set.borrow_mut().push(format!("display:{el}:{value}"));
    });
}

/// Independent reference (ZenSelectorComponent.sys.mjs:347).
fn reference(hover_div: u64) -> Vec<String> {
    vec![format!("display:{hover_div}:none")]
}

#[test]
fn unit_literal_verbatim() {
    // P1b: the VERBATIM "none" display value.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, &log);
    assert_eq!(log.borrow().clone(), vec!["display:5:none"]);
}

#[test]
fn unit_target_is_hover_div() {
    // The write targets the hover_div handle (the this.hoverDiv
    // field — host-passed param, identity pass-through).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(99, &log);
    assert!(log.borrow()[0].starts_with("display:99:"));
}

#[test]
fn unit_single_effect() {
    // P1a: ONE effect per call.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, &log);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The handle matrix against the independent reference.
    for hover_div in [1_u64, 5, 99, u64::MAX] {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(hover_div, &log);
        assert_eq!(log.borrow().clone(), reference(hover_div), "el={hover_div}");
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
    // P7a: the handle is OPAQUE DATA (u64) — the hostile value
    // travels verbatim into the seam.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![format!("display:{}:none", u64::MAX)]
    );
}

#[test]
fn family_link_show_pair() {
    // P2c/P8a: the hide/show pair — SAME target, DIFFERENT
    // literal (the B128 family-pair scheme): hide "none" vs show
    // "initial". Both ports coexist in the import.
    let log_hide = Rc::new(RefCell::new(Vec::new()));
    let log_show = Rc::clone(&log_hide);
    run(5, &log_hide);
    show_hover_div(5, move |el, value| {
        log_show.borrow_mut().push(format!("display:{el}:{value}"));
    });
    let rec = log_hide.borrow().clone();
    assert_eq!(rec[0], "display:5:none");
    assert_eq!(rec[1], "display:5:initial");
}

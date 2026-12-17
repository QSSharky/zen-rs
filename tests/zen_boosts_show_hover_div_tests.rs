// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `showHoverDiv()` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:353` (Q0589): the
// hover-div SHOW (ONE effect — display "initial" QUIRK: NOT
// "block"/"flex"). Family-pair import (the B128 scheme):
// hide_hover_div (Q0588) pins the pair. Pins from probe
// b135_probe.js P2/P6/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs).
// Citation: ZenSelectorComponent.sys.mjs:353 — the queue row
// Q0589 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::{hide_hover_div, show_hover_div};

/// Run the port; the record lands in `log`.
fn run(hover_div: u64, log: &Rc<RefCell<Vec<String>>>) {
    let log_set = Rc::clone(log);
    show_hover_div(hover_div, move |el, value| {
        log_set.borrow_mut().push(format!("display:{el}:{value}"));
    });
}

/// Independent reference (ZenSelectorComponent.sys.mjs:354).
fn reference(hover_div: u64) -> Vec<String> {
    vec![format!("display:{hover_div}:initial")]
}

#[test]
fn unit_literal_verbatim_initial() {
    // P2b QUIRK: the VERBATIM "initial" — NOT "block"/"flex".
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, &log);
    assert_eq!(log.borrow().clone(), vec!["display:5:initial"]);
}

#[test]
fn unit_literal_not_block_nor_flex() {
    // The QUIRK pin: "initial" appears; the common alternatives
    // do NOT.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, &log);
    let rec = log.borrow().clone();
    assert!(rec[0].contains("initial"));
    assert!(!rec[0].contains("block"));
    assert!(!rec[0].contains("flex"));
}

#[test]
fn unit_target_is_hover_div() {
    // The write targets the hover_div handle (identity
    // pass-through).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(99, &log);
    assert!(log.borrow()[0].starts_with("display:99:"));
}

#[test]
fn unit_single_effect() {
    // P2a: ONE effect per call.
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
    // P7a: the handle is OPAQUE DATA (u64) — travels verbatim.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![format!("display:{}:initial", u64::MAX)]
    );
}

#[test]
fn family_link_hide_pair() {
    // P2c/P8a: the hide/show pair — SAME target, DIFFERENT
    // literal (the B128 family-pair scheme).
    let log = Rc::new(RefCell::new(Vec::new()));
    let log_hide = Rc::clone(&log);
    hide_hover_div(5, move |el, value| {
        log_hide.borrow_mut().push(format!("display:{el}:{value}"));
    });
    run(5, &log);
    let rec = log.borrow().clone();
    assert_eq!(rec[0], "display:5:none");
    assert_eq!(rec[1], "display:5:initial");
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `resetSignature()` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:436` (Q0439 — size 20, SYNC):
// the isRemovingSignature guard (silent); the sync legs (length → TWO CSS
// property writes → classAdd → removing flag → setTimeout 1000); the
// SEVEN deferred legs in source order. Pins from probe b259_probe.js
// R1–R7 (Node v24 host-language reimplementation; NOT original-code runs).
// The setTimeout seam rides the CallbackSlot Rc pattern (the
// zen_about_copy_build_info_tests precedent).
use rewritten_rust::zen::boosts::reset_signature;
use std::cell::RefCell;
use std::rc::Rc;

type CallbackSlot = Rc<RefCell<Option<Box<dyn FnOnce()>>>>;

fn witness() -> (Rc<RefCell<Vec<String>>>, CallbackSlot) {
    (
        Rc::new(RefCell::new(Vec::<String>::new())),
        Rc::new(RefCell::new(None)),
    )
}

fn run(removing: bool, stroke_length: f64, log: &Rc<RefCell<Vec<String>>>, slot: &CallbackSlot) {
    // Witness seams: every leg logs VERBATIM payload; the setTimeout seam
    // logs the delay and parks the deferred callback for later firing.
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    let l3 = Rc::clone(log);
    let l4 = Rc::clone(log);
    let l5 = Rc::clone(log);
    let l6 = Rc::clone(log);
    let l7 = Rc::clone(log);
    let l8 = Rc::clone(log);
    let l9 = Rc::clone(log);
    let l10 = Rc::clone(log);
    let l11 = Rc::clone(log);
    let l12 = Rc::clone(log);
    let parked = Rc::clone(slot);
    reset_signature(
        removing,
        3,
        move || {
            l1.borrow_mut().push(format!("len:{stroke_length}"));
            stroke_length
        },
        move |_handle: u64, prop: &str, value: String| {
            // The probe notation: «prop» + the VERBATIM literal (the
            // literal itself starts with the «--» dashes — no separator
            // colon; probe R3).
            l2.borrow_mut().push(format!("prop{prop}:{value}"))
        },
        move |_svg: u64, cls: &str| l3.borrow_mut().push(format!("classAdd:{cls}")),
        move |flag: bool| l4.borrow_mut().push(format!("removing:{flag}")),
        move |callback: Box<dyn FnOnce() + 'static>, delay: f64| {
            l5.borrow_mut().push(format!("setTimeout:{delay}"));
            *parked.borrow_mut() = Some(callback);
        },
        move |_svg: u64| l6.borrow_mut().push("replaceChildren".to_string()),
        move || l7.borrow_mut().push("points:[]".to_string()),
        move || l8.borrow_mut().push("path:null".to_string()),
        move || l9.borrow_mut().push("has:false".to_string()),
        move || l10.borrow_mut().push("removing:false".to_string()),
        move |_svg: u64, cls: &str| l11.borrow_mut().push(format!("classRemove:{cls}")),
        move || l12.borrow_mut().push("updateStyle".to_string()),
    );
}

fn fire(slot: &CallbackSlot) {
    if let Some(callback) = slot.borrow_mut().take() {
        callback();
    }
}

fn sync_reference(stroke_length: f64) -> Vec<String> {
    // Independent reference (probe R2/R5b): the SIX sync legs.
    vec![
        format!("len:{stroke_length}"),
        format!("prop--stroke-length:{stroke_length}"),
        format!("prop--stroke-offset:{}", -stroke_length),
        "classAdd:zbs-stroke-out".to_string(),
        "removing:true".to_string(),
        "setTimeout:1000".to_string(),
    ]
}

fn deferred_reference() -> Vec<String> {
    // Independent reference (probe R5): the SEVEN deferred legs.
    vec![
        "replaceChildren".to_string(),
        "points:[]".to_string(),
        "path:null".to_string(),
        "has:false".to_string(),
        "removing:false".to_string(),
        "classRemove:zbs-stroke-out".to_string(),
        "updateStyle".to_string(),
    ]
}

#[test]
fn unit_guard_silent_no_timeout() {
    // R1: the isRemovingSignature guard — SILENT, no sync legs, NOTHING
    // parked (the timeout arm never fires).
    let (log, slot) = witness();
    run(true, 5.0, &log, &slot);
    assert!(log.borrow().is_empty());
    assert!(slot.borrow().is_none());
}

#[test]
fn unit_sync_order_six_legs() {
    // R2: the SIX sync legs in source order: len → prop ×2 → classAdd →
    // removing → setTimeout(1000).
    let (log, slot) = witness();
    run(false, 120.0, &log, &slot);
    assert_eq!(*log.borrow(), sync_reference(120.0));
    assert!(slot.borrow().is_some());
}

#[test]
fn unit_css_property_literals_verbatim() {
    // R3: the TWO CSS property literals VERBATIM («--stroke-length» /
    // «--stroke-offset»).
    let (log, slot) = witness();
    run(false, 120.0, &log, &slot);
    let legs = log.borrow();
    assert_eq!(legs[1], "prop--stroke-length:120");
    assert_eq!(legs[2], "prop--stroke-offset:-120");
}

#[test]
fn unit_offset_negation() {
    // R4: the offset value = the NEGATION of the length (port-side).
    let (log, slot) = witness();
    run(false, 7.0, &log, &slot);
    assert_eq!(log.borrow()[2], "prop--stroke-offset:-7");
}

#[test]
fn unit_deferred_order_seven_legs() {
    // R5/R5b: the deferred callback — SEVEN legs in source order; the
    // delay literal 1000; after firing the slot is drained.
    let (log, slot) = witness();
    run(false, 9.0, &log, &slot);
    assert_eq!(log.borrow()[5], "setTimeout:1000");
    fire(&slot);
    let legs = log.borrow();
    assert_eq!(legs.len(), 13);
    assert_eq!(legs[6..], *deferred_reference());
    assert!(slot.borrow().is_none());
}

#[test]
fn unit_removing_flag_before_timeout() {
    // R6: the removing-flag write happens BEFORE the setTimeout arm.
    let (log, slot) = witness();
    run(false, 3.0, &log, &slot);
    let legs = log.borrow();
    assert_eq!(legs[4], "removing:true");
    assert_eq!(legs[5], "setTimeout:1000");
}

#[test]
fn purity_1000_guard_matrix() {
    // R7 / purity x1000: the guard matrix + the leg sequences match the
    // independent references over the spread — stable answers, no drift.
    for i in 0..1000 {
        let removing = i % 2 == 0;
        let stroke_length = (i % 17) as f64;
        let (log, slot) = witness();
        run(removing, stroke_length, &log, &slot);
        let legs = log.borrow();
        if removing {
            assert!(legs.is_empty(), "case {i}");
            assert!(slot.borrow().is_none(), "case {i}");
        } else {
            assert_eq!(*legs, sync_reference(stroke_length), "case {i}");
            assert!(slot.borrow().is_some(), "case {i}");
        }
        drop(legs);
        fire(&slot);
        let legs = log.borrow();
        if !removing {
            assert_eq!(legs.len(), 13, "case {i}");
            assert_eq!(legs[6..], *deferred_reference(), "case {i}");
        }
    }
}

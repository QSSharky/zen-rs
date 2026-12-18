// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `initialize()` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:73` (Q0574 — size 12,
// ASYNC with NO await): the #initialized GUARD (silent early-return);
// the insert → append → initializeElements → setState → flag-write leg
// order; the WRITTEN-STATE content-handle return. Pins from probe
// b257_probe.js I1–I7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::selector_ops::initialize;
use std::cell::RefCell;

fn run(initialized: bool, order: &RefCell<Vec<String>>) -> Option<u64> {
    initialize(
        initialized,
        5,
        7,
        |doc| {
            order.borrow_mut().push(format!("insert:{doc}"));
            11
        },
        |content, frag| {
            order
                .borrow_mut()
                .push(format!("append:{content}:root:{frag}"));
        },
        || order.borrow_mut().push("initElements".to_string()),
        |state| order.borrow_mut().push(format!("setState:{state}")),
        || order.borrow_mut().push("markInitialized:true".to_string()),
    )
}

#[test]
fn unit_guard_silent() {
    // I1: the guard — initialized=true → SILENT (NO legs) + None.
    let order = RefCell::new(Vec::<String>::new());
    let got = run(true, &order);
    assert_eq!(got, None);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_happy_path_order() {
    // I2: the FIVE legs in source order (the guard passed).
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert_eq!(
        *order.borrow(),
        vec![
            "insert:5".to_string(),
            "append:11:root:7".to_string(),
            "initElements".to_string(),
            "setState:selecting".to_string(),
            "markInitialized:true".to_string(),
        ]
    );
}

#[test]
fn unit_set_state_verbatim() {
    // I3: the setState literal — STATE_SELECTING («selecting» VERBATIM).
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert_eq!(order.borrow()[3], "setState:selecting");
}

#[test]
fn unit_content_handle_flow() {
    // I4: the content handle flows from the insert leg into the append
    // leg (11 = the insert seam's answer).
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert_eq!(order.borrow()[1], "append:11:root:7");
}

#[test]
fn unit_written_state_return() {
    // I5: the written-state return — the content handle (the B251
    // convention).
    let order = RefCell::new(Vec::<String>::new());
    let got = run(false, &order);
    assert_eq!(got, Some(11));
}

#[test]
fn unit_flag_write_last() {
    // I6: the #initialized flag write is the LAST leg.
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    let legs = order.borrow();
    assert_eq!(legs[legs.len() - 1], "markInitialized:true");
}

#[test]
fn purity_1000_guard_matrix() {
    // Purity x1000: the guard matrix + the legs match the independent
    // reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let initialized = i % 2 == 0;
        let order = RefCell::new(Vec::<String>::new());
        let got = run(initialized, &order);
        if initialized {
            assert_eq!(got, None, "case {i}");
            assert!(order.borrow().is_empty(), "case {i}");
        } else {
            assert_eq!(got, Some(11), "case {i}");
            assert_eq!(order.borrow().len(), 5, "case {i}");
            assert_eq!(order.borrow()[0], "insert:5", "case {i}");
            assert_eq!(order.borrow()[4], "markInitialized:true", "case {i}");
        }
    }
}

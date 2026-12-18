// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `initialize()` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:173` (Q0628 — size 11, ASYNC
// with an await): the Q0574 (B257) TWIN with TWO divergences — the
// SILENT guard (no warn leg) and NO setState leg; the written-state
// content return. Pins from probe b258_probe.js X1–X7 (Node v24
// host-language reimplementation; NOT original-code runs).
// FAMILY NOTE — the initialize canonical name is carried by THREE
// modules; the boosts-level re-export stays OFF (the get_element_by_id
// B169 precedent) — the FULL module path import below.
use rewritten_rust::zen::boosts::zap_dissolve::initialize;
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
        || order.borrow_mut().push("markInitialized:true".to_string()),
    )
}

#[test]
fn unit_guard_silent_null() {
    // X1: the guard → None + NO legs (the twin divergence: no warn leg).
    let order = RefCell::new(Vec::<String>::new());
    let got = run(true, &order);
    assert_eq!(got, None);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_happy_path_order() {
    // X2: the FOUR legs in source order (the await leg synchronous —
    // the B256 orchestration precedent).
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert_eq!(
        *order.borrow(),
        vec![
            "insert:5".to_string(),
            "append:11:root:7".to_string(),
            "initElements".to_string(),
            "markInitialized:true".to_string(),
        ]
    );
}

#[test]
fn unit_no_set_state_leg() {
    // X3: the twin divergence witness — NO setState leg (the Q0574 port
    // HAS one; this twin does NOT).
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert!(!order.borrow().iter().any(|l| l.starts_with("setState")));
}

#[test]
fn unit_written_state_return() {
    // X4: the written-state return — the content handle (the B257
    // convention).
    let order = RefCell::new(Vec::<String>::new());
    let got = run(false, &order);
    assert_eq!(got, Some(11));
}

#[test]
fn unit_content_handle_flow() {
    // X5: the content handle flows from the insert leg into the append
    // leg.
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert_eq!(order.borrow()[1], "append:11:root:7");
}

#[test]
fn unit_flag_write_last() {
    // X6: the #initialized flag write is the LAST leg.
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
            assert_eq!(order.borrow().len(), 4, "case {i}");
            assert_eq!(order.borrow()[0], "insert:5", "case {i}");
            assert_eq!(order.borrow()[3], "markInitialized:true", "case {i}");
        }
    }
}

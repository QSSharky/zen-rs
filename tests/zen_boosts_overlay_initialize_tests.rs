// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `initialize()` —
// `src/zen/boosts/ZenZapOverlayChild.sys.mjs:58` (Q0647 — size 13,
// ASYNC with NO await): the GUARD with the VERBATIM console.warn
// literal + silent rest; the delegate → flag → updateZapList leg order.
// Pins from probe b258_probe.js W1–W6 (Node v24 host-language
// reimplementation; NOT original-code runs).
// FAMILY NOTE — the initialize canonical name is carried by THREE
// modules; the boosts-level re-export stays OFF (the get_element_by_id
// B169 precedent) — the FULL module path import below.
use rewritten_rust::zen::boosts::zap_overlay_ops::initialize;
use std::cell::RefCell;

const WARN_LITERAL: &str = "[ZenZapOverlayChild]: Skipping initialize because initialized.";

fn run(initialized: bool, order: &RefCell<Vec<String>>) {
    initialize(
        initialized,
        |msg| order.borrow_mut().push(format!("warn:{msg}")),
        || order.borrow_mut().push("selectorInit".to_string()),
        || order.borrow_mut().push("markInitialized".to_string()),
        || order.borrow_mut().push("updateZapList".to_string()),
    );
}

#[test]
fn unit_guard_warn_only() {
    // W1/W5: the guard — the warn leg is the ONLY leg (the rest silent).
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    assert_eq!(order.borrow().len(), 1);
    assert!(order.borrow()[0].starts_with("warn:"));
}

#[test]
fn unit_warn_literal_verbatim() {
    // W2: the warning literal VERBATIM port-side — the exact bytes.
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    assert_eq!(order.borrow()[0], format!("warn:{WARN_LITERAL}"));
}

#[test]
fn unit_happy_path_order() {
    // W3: the THREE legs in source order (the guard passed).
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert_eq!(
        *order.borrow(),
        vec![
            "selectorInit".to_string(),
            "markInitialized".to_string(),
            "updateZapList".to_string(),
        ]
    );
}

#[test]
fn unit_flag_write_before_update() {
    // W4: the flag write precedes updateZapList.
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    let legs = order.borrow();
    assert_eq!(legs[1], "markInitialized");
    assert_eq!(legs[2], "updateZapList");
}

#[test]
fn unit_no_extra_legs() {
    // W3b: exactly THREE legs on the happy path (no fabricated legs).
    let order = RefCell::new(Vec::<String>::new());
    run(false, &order);
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn unit_guard_silent_about_delegate() {
    // W1b: the guard path NEVER runs the delegate or the update leg.
    let order = RefCell::new(Vec::<String>::new());
    run(true, &order);
    let legs = order.borrow();
    assert!(!legs.iter().any(|l| l == "selectorInit"));
    assert!(!legs.iter().any(|l| l == "updateZapList"));
}

#[test]
fn purity_1000_guard_matrix() {
    // Purity x1000: the guard matrix + the legs match the independent
    // reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let initialized = i % 2 == 0;
        let order = RefCell::new(Vec::<String>::new());
        run(initialized, &order);
        if initialized {
            assert_eq!(
                *order.borrow(),
                vec![format!("warn:{WARN_LITERAL}")],
                "case {i}"
            );
        } else {
            assert_eq!(
                *order.borrow(),
                vec![
                    "selectorInit".to_string(),
                    "markInitialized".to_string(),
                    "updateZapList".to_string(),
                ],
                "case {i}"
            );
        }
    }
}

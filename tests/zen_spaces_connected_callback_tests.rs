// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: nsZenCollapsiblePins
// `connectedCallback()` — `src/zen/spaces/ZenSpace.mjs:15`
// (Q2516): the FIXED 3-effect sequence (setAttribute "hidden"/
// "true" STRING; the spaceElement field write; the super call).
// Pins from probe b133_probe.js P1/P4/P5/P6 (Node v24
// host-language reimplementation; NOT original-code runs).
// Citation: ZenSpace.mjs:15 — the queue row Q2516 (exact line,
// no ranges; the stub METHOD in collapsible_pins.rs is NOT the
// port — the B128 default, QUESTIONS open question 27).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::spaces::connected_callback;

/// Run the port; the record lands in `log`.
fn run(element: u64, parent_element: u64, log: &Rc<RefCell<Vec<String>>>) {
    let log_attr = Rc::clone(log);
    let log_field = Rc::clone(log);
    let log_super = Rc::clone(log);
    connected_callback(
        element,
        parent_element,
        move |el, name, value| {
            log_attr
                .borrow_mut()
                .push(format!("setAttribute:{el}:{name}:{value}"));
        },
        move |parent| {
            log_field
                .borrow_mut()
                .push(format!("spaceElement={parent}"));
        },
        move || log_super.borrow_mut().push("superConnected".to_string()),
    );
}

fn log_of(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    log.borrow().clone()
}

/// Independent reference (ZenSpace.mjs:16-18): the fixed order.
fn reference(element: u64, parent: u64) -> Vec<String> {
    vec![
        format!("setAttribute:{element}:hidden:true"),
        format!("spaceElement={parent}"),
        "superConnected".to_string(),
    ]
}

#[test]
fn unit_sequence_fixed_order() {
    // P1a: setAttribute → field write → super — NO guard, NO
    // branches (P1c: 3 effects).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, 7, &log);
    assert_eq!(
        log_of(&log),
        vec![
            "setAttribute:5:hidden:true",
            "spaceElement=7",
            "superConnected"
        ]
    );
}

#[test]
fn unit_literals_verbatim() {
    // P1b: the VERBATIM attribute name "hidden" and the STRING
    // "true" (NOT a bool — the record carries the string form).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(1, 2, &log);
    let rec = log_of(&log);
    assert!(rec[0].contains(":hidden:"));
    assert!(rec[0].ends_with(":true"));
}

#[test]
fn unit_field_write_receives_parent() {
    // The spaceElement field write receives the PARENT handle
    // (this.parentElement — not this, not a fixed value).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, 99, &log);
    assert_eq!(log_of(&log)[1], "spaceElement=99");
}

#[test]
fn unit_super_fires_exactly_once() {
    // The super.connectedCallback seam fires EXACTLY once (the
    // nsZenFolder base — host-chained).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, 7, &log);
    let rec = log_of(&log);
    assert_eq!(rec.iter().filter(|e| *e == "superConnected").count(), 1);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The sequence is input-independent (fixed 3) — the matrix
    // over handle values pins the pass-through identity.
    for element in [1_u64, 5, u64::MAX] {
        for parent in [2_u64, 7, u64::MAX - 1] {
            let log = Rc::new(RefCell::new(Vec::new()));
            run(element, parent, &log);
            assert_eq!(
                log_of(&log),
                reference(element, parent),
                "el={element} parent={parent}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(5, 7, &log);
        assert_eq!(log_of(&log), reference(5, 7), "i={i}");
    }
}

#[test]
fn security_handles_travel_as_data() {
    // P6: the element/parent handles are OPAQUE DATA (u64) — no
    // interpretation in-port; the hostile values travel verbatim.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(u64::MAX, u64::MAX - 1, &log);
    let rec = log_of(&log);
    assert_eq!(rec[0], format!("setAttribute:{}:hidden:true", u64::MAX));
    assert_eq!(rec[1], format!("spaceElement={}", u64::MAX - 1));
}

#[test]
fn family_link_stub_and_pair() {
    // P6d: the stub METHOD (collapsible_pins.rs:17 — the initial
    // import, body-sim 0.50) is NOT touched (the B128 default:
    // stubs untouched; this port is a free fn — the test-citation
    // R4 path, QUESTIONS open question 27). P6a: the super call —
    // the nsZenFolder BASE (external). P6e: the nsZenWorkspace
    // connectedCallback (:144, Q2525, size 191) shares the
    // canonical name — a separate future complex attempt (the
    // pair problem mirrors open question 25).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(5, 7, &log);
    let rec = log_of(&log);
    // the field write targets the JS-private spaceElement field —
    // the stub struct's state analogue.
    assert_eq!(rec[1], "spaceElement=7");
    // the super call is the LAST effect (the base runs after the
    // local wiring — the fixed order).
    assert_eq!(rec[2], "superConnected");
}

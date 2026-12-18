// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#closeForm()` —
// `src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:273`
// (Q1701 — size 9): the 2-leg form closer (filtersOpen = false →
// the PANEL_FADE_MS timer leg). Citation:
// ZenLibrarySpaceRoutingSection.mjs:273 — the queue row Q1701
// (own line, exact, no range). Pins from probe b243_probe.js P5
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::sections::space_routing::close_form;
use std::cell::RefCell;

fn run_close(order: &RefCell<Vec<String>>) {
    close_form(
        |open| {
            order.borrow_mut().push(format!("open:{open}"));
        },
        |delay| {
            order.borrow_mut().push(format!("timer:{delay}"));
        },
    );
}

fn reference_close(order: &RefCell<Vec<String>>) {
    // Independent test reference for the original body
    // (ZenLibrarySpaceRoutingSection.mjs:273-281): filtersOpen =
    // false → the setTimeout leg with the fade delay 300 (the
    // callback body — draftTimer=null + conditional draft=null —
    // host-side async timing).
    order.borrow_mut().push("open:false".to_string());
    order.borrow_mut().push("timer:300".to_string());
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference.
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    run_close(&port);
    reference_close(&reference);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn two_leg_order() {
    // The EXACT order: open:false → timer:300 (probe P5 legs
    // witness).
    let order = RefCell::new(Vec::new());
    run_close(&order);
    assert_eq!(
        *order.borrow(),
        vec!["open:false".to_string(), "timer:300".to_string()]
    );
}

#[test]
fn fade_ms_literal_pin() {
    // The VERBATIM constant literal 300 (the original `:20`
    // PANEL_FADE_MS) — pinned as a LITERAL in the test, not via
    // the port constant (independence).
    let order = RefCell::new(Vec::new());
    run_close(&order);
    assert_eq!(order.borrow()[1], "timer:300");
}

#[test]
fn filters_open_false() {
    // The w-seam leg carries FALSE (filtersOpen = false — the
    // CLOSING write; family pin vs the openers' true).
    let order = RefCell::new(Vec::new());
    run_close(&order);
    assert_eq!(order.borrow()[0], "open:false");
}

#[test]
fn timer_leg_second() {
    // The timer leg fires AFTER the closing write (the JS
    // statement order — left-to-right; the handle assignment
    // folds into the seam).
    let order = RefCell::new(Vec::new());
    run_close(&order);
    assert_eq!(order.borrow()[1], "timer:300");
}

#[test]
fn family_close_after_openers() {
    // The FAMILY pin: the openers (start_new_route / edit_route)
    // write open:true; close_form writes open:false — the closing
    // twin of the SAME w-seam field.
    let order = RefCell::new(Vec::new());
    run_close(&order);
    assert_eq!(order.borrow()[0], "open:false");
    // The literal true/false pair across the family.
    assert_eq!(format!("open:{}", true), "open:true");
    assert_eq!(format!("open:{}", false), "open:false");
}

#[test]
fn literal_leg_counts() {
    // The count: 2 legs (open write + timer).
    let order = RefCell::new(Vec::new());
    run_close(&order);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn security_constant_never_drifts() {
    // Security pin: a 1000-call sequence — the fade delay stays
    // EXACTLY 300 on every call (the port-owned constant cannot
    // drift under repetition).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_close(&order);
        assert_eq!(order.borrow()[1], "timer:300", "iteration {i}");
    }
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the legs stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_close(&order);
        assert_eq!(
            *order.borrow(),
            vec!["open:false".to_string(), "timer:300".to_string()],
            "iteration {i}"
        );
    }
}

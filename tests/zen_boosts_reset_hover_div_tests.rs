// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `resetHoverDiv()` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:360` (Q0590): the
// bounds RESET — getElementById("hover-div") → .style →
// Object.assign {top/left/width/height: "0px"}. Pins from probe
// b135_probe.js P3/P6/P7/P8 (Node v24 host-language
// reimplementation; NOT original-code runs).
// Citation: ZenSelectorComponent.sys.mjs:360 — the queue row
// Q0590 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::boosts::reset_hover_div;

/// Run the port; the record lands in `log`.
fn run(log: &Rc<RefCell<Vec<String>>>) {
    let log_get = Rc::clone(log);
    let log_style = Rc::clone(log);
    let log_assign = Rc::clone(log);
    reset_hover_div(
        move |id| {
            log_get.borrow_mut().push(format!("getElementById:{id}"));
            9 // element handle (host-resolved)
        },
        move |el| {
            log_style.borrow_mut().push(format!("getStyle:{el}"));
            77 // style handle (host-resolved)
        },
        move |style, pairs| {
            let rendered: Vec<String> = pairs.iter().map(|(k, v)| format!("{k}={v}")).collect();
            log_assign
                .borrow_mut()
                .push(format!("assign:{style}:{}", rendered.join(",")));
        },
    );
}

/// Independent reference (ZenSelectorComponent.sys.mjs:361-367):
/// the chain + the ordered pairs.
fn reference() -> Vec<String> {
    vec![
        "getElementById:hover-div".to_string(),
        "getStyle:9".to_string(),
        "assign:77:top=0px,left=0px,width=0px,height=0px".to_string(),
    ]
}

#[test]
fn unit_sequence_chain() {
    // P3a: getElementById → getStyle → assign (the chain order).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&log);
    assert_eq!(log.borrow().clone(), reference());
}

#[test]
fn unit_selector_verbatim() {
    // P3b: the VERBATIM "hover-div" selector (the Q0578
    // getElementById method call — the seam receives it).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&log);
    assert_eq!(log.borrow()[0], "getElementById:hover-div");
}

#[test]
fn unit_pairs_order_verbatim() {
    // P3c: the FOUR pairs in the VERBATIM order
    // top/left/width/height (the JS object literal order).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&log);
    assert_eq!(
        log.borrow()[2],
        "assign:77:top=0px,left=0px,width=0px,height=0px"
    );
}

#[test]
fn unit_literals_0px() {
    // P3d: all four values the VERBATIM "0px" (the backtick
    // template literals — plain strings).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&log);
    let assign = log.borrow()[2].clone();
    assert_eq!(assign.matches("0px").count(), 4);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The reference equality over repeated runs (the port is
    // input-free — the chain is fixed).
    for i in 0..8 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&log);
        assert_eq!(log.borrow().clone(), reference(), "i={i}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P6: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(&log);
        assert_eq!(log.borrow().clone(), reference(), "i={i}");
    }
}

#[test]
fn security_handles_travel_as_data() {
    // P7: the element/style handles are host-resolved (9/77) —
    // the port never fabricates them; the selector is a FIXED
    // literal (P7b — never user data).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&log);
    let rec = log.borrow().clone();
    assert!(rec[1].starts_with("getStyle:9")); // the lookup result flows
    assert!(rec[2].starts_with("assign:77:")); // the style handle flows
}

#[test]
fn family_link_q0578_seam() {
    // P8b: this.getElementById("hover-div") — the Q0578
    // getElementById method (queued) = SEAM (the B100
    // update_highlight precedent: queued methods are seams). The
    // seam fires EXACTLY once with the verbatim selector.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&log);
    let rec = log.borrow().clone();
    assert_eq!(
        rec.iter()
            .filter(|e| e.starts_with("getElementById"))
            .count(),
        1
    );
}

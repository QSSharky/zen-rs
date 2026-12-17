// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `const done = () => {...}` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:313`
// (Q1729 — size 5 — the INNER closure of #markResizing): the
// timer clear + the «sizing» attr removal + the «transitionend»
// listener removal (the onEnd handle is host-side) — 3 legs.
// Citation: ZenLibrarySpacesSection.mjs:313 — the queue row
// Q1729 (own line, exact, no range). Pins from probe
// b217_probe.js P3 (Node v24 host-language reimplementation;
// NOT original-code runs). The GENERIC canon name (camel-split
// single word — collision-free at B217 time).
use rewritten_rust::zen::library::done;
use std::cell::RefCell;

/// The IN-TEST reference — the 3-leg sequence.
fn ref_done(library: u64) -> Vec<String> {
    vec![
        "clearTimer".to_string(),
        format!("removeAttr:{library}:sizing"),
        format!("removeListener:{library}:transitionend"),
    ]
}

fn run_done(order: &RefCell<Vec<String>>, library: u64) {
    done(
        library,
        || order.borrow_mut().push("clearTimer".to_string()),
        |lib, name| order.borrow_mut().push(format!("removeAttr:{lib}:{name}")),
        |lib, name| {
            order
                .borrow_mut()
                .push(format!("removeListener:{lib}:{name}"))
        },
    );
}

#[test]
fn unit_reference_three_legs() {
    // P3: the reference 3-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_done(&order, 44);
    assert_eq!(*order.borrow(), ref_done(44));
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn order_exact_sequence() {
    // P3: the EXACT order — clearTimer BEFORE removeAttr BEFORE
    // removeListener.
    let order = RefCell::new(Vec::new());
    run_done(&order, 44);
    let legs = order.borrow();
    assert_eq!(legs[0], "clearTimer");
    assert_eq!(legs[1], "removeAttr:44:sizing");
    assert_eq!(legs[2], "removeListener:44:transitionend");
}

#[test]
fn verbatim_literals() {
    // P3: «sizing» + «transitionend» are VERBATIM.
    let order = RefCell::new(Vec::new());
    run_done(&order, 7);
    let legs = order.borrow();
    assert!(legs.contains(&"removeAttr:7:sizing".to_string()));
    assert!(legs.contains(&"removeListener:7:transitionend".to_string()));
    assert!(!legs.iter().any(|l| l.contains("true")));
}

#[test]
fn no_branches_always_three_legs() {
    // The body has NO branches — ALWAYS exactly 3 legs for ANY
    // library handle (the witness of the flat shape).
    for library in [0u64, 44, u64::MAX] {
        let order = RefCell::new(Vec::new());
        run_done(&order, library);
        assert_eq!(order.borrow().len(), 3, "library {library}");
    }
}

#[test]
fn family_mirror_mark_resizing() {
    // The family pin: done MIRRORS markResizing — the timer
    // clear (both clear #sizingTimer) + the «sizing» attr
    // (set → remove) + the «transitionend» listener (add →
    // remove); the B215 connected/disconnected mirror precedent.
    let mark_order = RefCell::new(Vec::new());
    rewritten_rust::zen::library::mark_resizing(
        44,
        |lib, name, value| {
            mark_order
                .borrow_mut()
                .push(format!("setAttr:{lib}:{name}:{value}"))
        },
        || mark_order.borrow_mut().push("clearTimer".to_string()),
        |lib, name| {
            mark_order
                .borrow_mut()
                .push(format!("addListener:{lib}:{name}"))
        },
        |ms| mark_order.borrow_mut().push(format!("scheduleTimer:{ms}")),
    );
    let done_order = RefCell::new(Vec::new());
    run_done(&done_order, 44);
    let mark_legs = mark_order.borrow();
    let done_legs = done_order.borrow();
    assert_eq!(mark_legs[0], "setAttr:44:sizing:true");
    assert_eq!(done_legs[1], "removeAttr:44:sizing");
    assert_eq!(mark_legs[2], "addListener:44:transitionend");
    assert_eq!(done_legs[2], "removeListener:44:transitionend");
}

#[test]
fn family_disconnected_clear_mirror() {
    // The cross-batch mirror: the B215 disconnected_callback
    // cleanup clears the sizing timer (the clear_sizing_timer
    // leg) — done's FIRST leg is the SAME timer clear (the
    // #sizingTimer owner is shared).
    let done_order = RefCell::new(Vec::new());
    run_done(&done_order, 1);
    assert_eq!(done_order.borrow()[0], "clearTimer");
    // The B215 port's leg shape (the witness of the mirror): the
    // clear precedes the attr/property removals there; here the
    // clear precedes the attr removal.
    assert_eq!(done_order.borrow()[1], "removeAttr:1:sizing");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 3 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_done(&order, i);
        let legs = order.borrow();
        assert_eq!(legs.len(), 3, "iteration {i}");
        assert_eq!(legs[1], format!("removeAttr:{i}:sizing"), "iteration {i}");
        assert_eq!(
            legs[2],
            format!("removeListener:{i}:transitionend"),
            "iteration {i}"
        );
    }
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY one removeAttr + one removeListener +
    // one clearTimer leg per call (no duplicated removals).
    let order = RefCell::new(Vec::new());
    run_done(&order, 5);
    let legs = order.borrow();
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("removeAttr")).count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("removeListener"))
            .count(),
        1
    );
    assert_eq!(legs.iter().filter(|l| *l == "clearTimer").count(), 1);
}

#[test]
fn security_extremes() {
    // u64::MAX + zero handles — the legs carry them verbatim
    // (no guards in the body).
    let order = RefCell::new(Vec::new());
    run_done(&order, u64::MAX);
    assert_eq!(order.borrow()[1], format!("removeAttr:{}:sizing", u64::MAX));
    let zero = RefCell::new(Vec::new());
    run_done(&zero, 0);
    assert_eq!(zero.borrow()[1], "removeAttr:0:sizing");
    assert_eq!(zero.borrow().len(), 3);
}

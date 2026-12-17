// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#markResizing()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:309`
// (Q1728 — size 17): the library handle (host-injected — NO
// optional chain), the «sizing»/«true» attr, the timer clear,
// the «transitionend» listener and the SIZING_FALLBACK_MS 600
// timer schedule — 4 legs (the closure DEFINITIONS :313/:318
// are host wiring — the done/on_end ports receive the handles).
// Citation: ZenLibrarySpacesSection.mjs:309 — the queue row
// Q1728 (own line, exact, no range). Pins from probe
// b217_probe.js P2 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::library::mark_resizing;
use std::cell::RefCell;

/// The IN-TEST reference — the 4-leg sequence.
fn ref_mark(library: u64) -> Vec<String> {
    vec![
        format!("setAttr:{library}:sizing:true"),
        "clearTimer".to_string(),
        format!("addListener:{library}:transitionend"),
        "scheduleTimer:600".to_string(),
    ]
}

fn run_mark(order: &RefCell<Vec<String>>, library: u64) {
    mark_resizing(
        library,
        |lib, name, value| {
            order
                .borrow_mut()
                .push(format!("setAttr:{lib}:{name}:{value}"));
        },
        || order.borrow_mut().push("clearTimer".to_string()),
        |lib, name| {
            order.borrow_mut().push(format!("addListener:{lib}:{name}"));
        },
        |ms| order.borrow_mut().push(format!("scheduleTimer:{ms}")),
    );
}

#[test]
fn unit_reference_four_legs() {
    // P2: the reference 4-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_mark(&order, 44);
    assert_eq!(*order.borrow(), ref_mark(44));
    assert_eq!(order.borrow().len(), 4);
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT order — setAttr BEFORE clearTimer BEFORE
    // addListener BEFORE scheduleTimer.
    let order = RefCell::new(Vec::new());
    run_mark(&order, 44);
    let legs = order.borrow();
    assert_eq!(legs[0], "setAttr:44:sizing:true");
    assert_eq!(legs[1], "clearTimer");
    assert_eq!(legs[2], "addListener:44:transitionend");
    assert_eq!(legs[3], "scheduleTimer:600");
}

#[test]
fn verbatim_literals() {
    // P2: «sizing» + «true» + «transitionend» are VERBATIM.
    let order = RefCell::new(Vec::new());
    run_mark(&order, 7);
    let legs = order.borrow();
    assert!(legs.contains(&"setAttr:7:sizing:true".to_string()));
    assert!(legs.contains(&"addListener:7:transitionend".to_string()));
    assert!(!legs.iter().any(|l| l.contains("no-transition")));
}

#[test]
fn sizing_fallback_constant_600() {
    // P2: the SIZING_FALLBACK_MS constant (:21) — the leg carries
    // VERBATIM 600 (the timer-delay pin).
    let order = RefCell::new(Vec::new());
    run_mark(&order, 1);
    assert_eq!(order.borrow()[3], "scheduleTimer:600");
    // The constant is NOT a seam parameter — the port owns it
    // (the leg value never varies).
    for library in [0u64, 1, u64::MAX] {
        let order = RefCell::new(Vec::new());
        run_mark(&order, library);
        assert_eq!(order.borrow()[3], "scheduleTimer:600");
    }
}

#[test]
fn library_handle_flow() {
    // P2: the library handle flows into setAttr + addListener
    // (the clear/schedule legs are handle-less — window +
    // callback legs).
    let order = RefCell::new(Vec::new());
    run_mark(&order, 999);
    let legs = order.borrow();
    assert!(legs[0].starts_with("setAttr:999:"));
    assert!(legs[2].starts_with("addListener:999:"));
    assert_eq!(legs[1], "clearTimer");
    assert_eq!(legs[3], "scheduleTimer:600");
}

#[test]
fn family_transitionend_cycle() {
    // The family pin: markResizing REGISTERS «transitionend»
    // (the on_end handle); the done port REMOVES the SAME
    // literal — the mirror cycle (the B215 connected/
    // disconnected mirror precedent).
    let add_order = RefCell::new(Vec::new());
    run_mark(&add_order, 44);
    let done_order = RefCell::new(Vec::new());
    rewritten_rust::zen::library::done(
        44,
        || done_order.borrow_mut().push("clearTimer".to_string()),
        |lib, name| {
            done_order
                .borrow_mut()
                .push(format!("removeAttr:{lib}:{name}"))
        },
        |lib, name| {
            done_order
                .borrow_mut()
                .push(format!("removeListener:{lib}:{name}"))
        },
    );
    let add_legs = add_order.borrow();
    let done_legs = done_order.borrow();
    // The registered listener literal === the removed one.
    assert_eq!(add_legs[2], "addListener:44:transitionend");
    assert_eq!(done_legs[2], "removeListener:44:transitionend");
    // The timer: mark CLEARS before scheduling; done CLEARS too.
    assert_eq!(add_legs[1], "clearTimer");
    assert_eq!(done_legs[0], "clearTimer");
}

#[test]
fn closure_definitions_not_legs() {
    // The witness: the TWO closure DEFINITIONS (:313/:318)
    // produce NO legs — the body is EXACTLY 4 legs for ANY
    // library handle.
    for library in [0u64, 44, u64::MAX] {
        let order = RefCell::new(Vec::new());
        run_mark(&order, library);
        assert_eq!(order.borrow().len(), 4, "library {library}");
    }
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 4 legs; the tail ALWAYS 600.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_mark(&order, i);
        let legs = order.borrow();
        assert_eq!(legs.len(), 4, "iteration {i}");
        assert_eq!(legs[3], "scheduleTimer:600", "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX library handle — the legs carry it verbatim.
    let order = RefCell::new(Vec::new());
    run_mark(&order, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("setAttr:{}:sizing:true", u64::MAX));
    assert_eq!(legs[2], format!("addListener:{}:transitionend", u64::MAX));
    // Zero handle — also fine (no guards in the body).
    let zero = RefCell::new(Vec::new());
    run_mark(&zero, 0);
    assert_eq!(zero.borrow().len(), 4);
}

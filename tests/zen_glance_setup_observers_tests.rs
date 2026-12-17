// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setupObservers()` —
// `src/zen/glance/ZenGlanceManager.mjs:217` (Q1211 — size 4):
// the «quit-application-requested» app-observer + the «unload»
// window listener with the VERBATIM {once: true} option — 2
// legs. Citation: ZenGlanceManager.mjs:217 — the queue row
// Q1211 (own line, exact, no range). Pins from probe
// b220_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::glance::setup_observers;
use std::cell::RefCell;

/// The IN-TEST reference — the 2-leg sequence.
fn ref_so() -> Vec<String> {
    vec![
        "addObserver:quit-application-requested".to_string(),
        "addEventListener:unload:once=true".to_string(),
    ]
}

fn run_so(order: &RefCell<Vec<String>>) {
    setup_observers(
        |topic| order.borrow_mut().push(format!("addObserver:{topic}")),
        |event, once| {
            order
                .borrow_mut()
                .push(format!("addEventListener:{event}:once={once}"));
        },
    );
}

#[test]
fn unit_reference_two_legs() {
    // P1: the reference 2-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_so(&order);
    assert_eq!(*order.borrow(), ref_so());
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT order — addObserver BEFORE addEventListener.
    let order = RefCell::new(Vec::new());
    run_so(&order);
    assert_eq!(
        *order.borrow(),
        vec![
            "addObserver:quit-application-requested",
            "addEventListener:unload:once=true",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P1: «quit-application-requested» + «unload» are VERBATIM;
    // the once option is VERBATIM true.
    let order = RefCell::new(Vec::new());
    run_so(&order);
    let legs = order.borrow();
    assert!(legs.contains(&"addObserver:quit-application-requested".to_string()));
    assert!(legs.contains(&"addEventListener:unload:once=true".to_string()));
    assert!(!legs.iter().any(|l| l.contains("once=false")));
}

#[test]
fn no_branches_always_two_legs() {
    // The body has NO branches — ALWAYS exactly 2 legs (the
    // witness of the flat shape; the port has no parameters to
    // vary — the repetition-witness via the call count).
    for _ in 0..3 {
        let order = RefCell::new(Vec::new());
        run_so(&order);
        assert_eq!(order.borrow().len(), 2);
    }
}

#[test]
fn observer_before_listener() {
    // P1: the Services.obs leg precedes the window leg (the JS
    // source order — the observable witness).
    let order = RefCell::new(Vec::new());
    run_so(&order);
    let legs = order.borrow();
    assert!(legs[0].starts_with("addObserver:"));
    assert!(legs[1].starts_with("addEventListener:"));
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY one addObserver + one addEventListener
    // leg per call (no duplicated registrations).
    let order = RefCell::new(Vec::new());
    run_so(&order);
    let legs = order.borrow();
    assert_eq!(
        legs.iter().filter(|l| l.starts_with("addObserver")).count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("addEventListener"))
            .count(),
        1
    );
}

#[test]
fn family_b219_lifecycle_pair() {
    // The family pin: setupObservers is the B219 lifecycle family
    // sibling (the observer setup runs at connect-time; the B219
    // ports run at state-change time — the connect/state pair).
    let so_order = RefCell::new(Vec::new());
    run_so(&so_order);
    // The B219 set_glance_states leg shape (the witness of the
    // family: the same manager, the same leg-log style).
    let sgs_order = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::set_glance_states(
        1,
        2,
        |o, n, v| sgs_order.borrow_mut().push(format!("setFlag:{o}:{n}:{v}")),
        |o, n, v| sgs_order.borrow_mut().push(format!("setFlag:{o}:{n}:{v}")),
        |o, n, v| {
            sgs_order
                .borrow_mut()
                .push(format!("setAttribute:{o}:{n}:{v}"))
        },
        |o| sgs_order.borrow_mut().push(format!("fillOverlay:{o}")),
        |o, v| {
            sgs_order
                .borrow_mut()
                .push(format!("setVisuallySelected:{o}:{v}"))
        },
    );
    assert_eq!(so_order.borrow().len(), 2);
    assert_eq!(sgs_order.borrow().len(), 7);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 2 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_so(&order);
        let legs = order.borrow();
        assert_eq!(legs.len(), 2, "iteration {i}");
        assert_eq!(*legs, ref_so(), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // The port has NO numeric handles (the literals are the
    // payload) — the extremes witness: the call is stable under
    // repetition (no hidden state).
    let order = RefCell::new(Vec::new());
    run_so(&order);
    run_so(&order);
    assert_eq!(order.borrow().len(), 4);
    // The doubled sequence — the two calls are IDENTICAL pairs.
    let legs = order.borrow();
    assert_eq!(legs[0], legs[2]);
    assert_eq!(legs[1], legs[3]);
}

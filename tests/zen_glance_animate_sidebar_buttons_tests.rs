// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#animateSidebarButtons
// (sidebarButtons)` — `src/zen/glance/ZenGlanceManager.mjs:1222`
// (Q1259 — size 14): the TRUTHINESS guard (None → ZERO legs) + the
// pointerEvents «none» + the animateSpring VERBATIM literals
// ({opacity: [1, 0]} + {duration: 120, bounce: 0.25, fill:
// «forwards»}) + the .then registration — 0/3 legs. Citation:
// ZenGlanceManager.mjs:1222 — the queue row Q1259 (own line,
// exact, no range). Pins from probe b225_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::animate_sidebar_buttons;
use std::cell::RefCell;

fn run_asb(order: &RefCell<Vec<String>>, buttons: Option<u64>, promise_result: u64) {
    animate_sidebar_buttons(
        buttons,
        |owner, value| {
            order
                .borrow_mut()
                .push(format!("setPointerEvents:{owner}:{value}"))
        },
        |owner, from, to, duration, bounce, fill| {
            order.borrow_mut().push(format!(
                "animateSpring:{owner}:{from}:{to}:{duration}:{bounce}:{fill}"
            ));
            promise_result
        },
        |promise| order.borrow_mut().push(format!("then:{promise}")),
    );
}

#[test]
fn unit_reference_pass_path() {
    // P3: the reference pass-path sequence matches (3 legs).
    let order = RefCell::new(Vec::new());
    run_asb(&order, Some(222), 333);
    assert_eq!(
        *order.borrow(),
        vec![
            "setPointerEvents:222:none",
            "animateSpring:222:1:0:120:0.25:forwards",
            "then:333",
        ]
    );
    assert_eq!(order.borrow().len(), 3);
}

#[test]
fn order_exact_sequence() {
    // P3: the EXACT order — pointerEvents → animateSpring → then
    // (the JS source order).
    let order = RefCell::new(Vec::new());
    run_asb(&order, Some(222), 333);
    let legs = order.borrow();
    assert!(legs[0].starts_with("setPointerEvents:"));
    assert!(legs[1].starts_with("animateSpring:"));
    assert!(legs[2].starts_with("then:"));
}

#[test]
fn guard_null_zero_legs() {
    // P3: the NULL guard corner — ZERO legs (the truthiness guard;
    // the seams NEVER called — the B218 lesson).
    let order = RefCell::new(Vec::new());
    run_asb(&order, None, 333);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn verbatim_spring_literals() {
    // P3: the VERBATIM literals — «none» + the keyframe pair 1/0 +
    // the options triple 120/0.25/«forwards» (the port owns them).
    let order = RefCell::new(Vec::new());
    run_asb(&order, Some(1), 2);
    let legs = order.borrow();
    assert!(legs.contains(&"setPointerEvents:1:none".to_string()));
    assert!(legs.contains(&"animateSpring:1:1:0:120:0.25:forwards".to_string()));
}

#[test]
fn promise_flows_into_then() {
    // P3: the animateSpring promise result flows into the then leg
    // (the .then receiver — the remove() body is host-wired async).
    let order = RefCell::new(Vec::new());
    run_asb(&order, Some(222), 999);
    assert!(order.borrow().contains(&"then:999".to_string()));
}

#[test]
fn pointer_events_before_spring() {
    // P3: the pointerEvents write PRECEDES the animateSpring call
    // (the JS source order — the buttons go non-interactive FIRST).
    let order = RefCell::new(Vec::new());
    run_asb(&order, Some(222), 333);
    let legs = order.borrow();
    assert_eq!(legs[0], "setPointerEvents:222:none");
}

#[test]
fn literal_leg_counts() {
    // The counts: the pass path EXACTLY 1 per seam = 3 legs; the
    // guard corner 0.
    let full = RefCell::new(Vec::new());
    run_asb(&full, Some(1), 2);
    assert_eq!(full.borrow().len(), 3);
    let guard = RefCell::new(Vec::new());
    run_asb(&guard, None, 2);
    assert_eq!(guard.borrow().len(), 0);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the pass path ALWAYS 3 legs; the guard
    // corner ALWAYS 0 (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_asb(&order, Some(i), i + 1);
        assert_eq!(order.borrow().len(), 3, "iteration {i}");
        let guard = RefCell::new(Vec::new());
        run_asb(&guard, None, i + 1);
        assert_eq!(guard.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle — the legs carry it verbatim.
    let order = RefCell::new(Vec::new());
    run_asb(&order, Some(u64::MAX), u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("setPointerEvents:{}:none", u64::MAX));
    assert_eq!(legs[2], format!("then:{}", u64::MAX));
    // Zero handle — Some(0) means the handle EXISTS (the JS guard
    // checks element presence: null → skip; 0 is just a handle
    // value — the guard passes).
    let zero = RefCell::new(Vec::new());
    run_asb(&zero, Some(0), 0);
    assert_eq!(zero.borrow().len(), 3);
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `quickOpenGlance()` —
// `src/zen/glance/ZenGlanceManager.mjs:1464` (Q1269 — size 13 —
// PUBLIC method): the `!currentBrowser || duringOpening` GUARD
// (0 legs) + the duringOpening flag pair (true → setGlanceStates
// → configureGlanceElements → false — the IMPORTANT order quirk)
// — 4 legs on the pass path. Citation: ZenGlanceManager.mjs:1464
// — the queue row Q1269 (own line, exact, no range). Pins from
// probe b224_probe.js P3 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::quick_open_glance;
use std::cell::RefCell;

fn run_qo(order: &RefCell<Vec<String>>, current_browser: Option<u64>, during_opening: bool) {
    quick_open_glance(
        current_browser,
        during_opening,
        |value| order.borrow_mut().push(format!("setDuringOpening:{value}")),
        || order.borrow_mut().push("setGlanceStates".to_string()),
        || {
            order
                .borrow_mut()
                .push("configureGlanceElements".to_string())
        },
    );
}

#[test]
fn unit_reference_pass_path() {
    // P3: the reference pass-path sequence matches.
    let order = RefCell::new(Vec::new());
    run_qo(&order, Some(5), false);
    assert_eq!(
        *order.borrow(),
        vec![
            "setDuringOpening:true",
            "setGlanceStates",
            "configureGlanceElements",
            "setDuringOpening:false",
        ]
    );
    assert_eq!(order.borrow().len(), 4);
}

#[test]
fn order_exact_sequence() {
    // P3: the EXACT order — flag true → states → configure →
    // flag false (the JS source order).
    let order = RefCell::new(Vec::new());
    run_qo(&order, Some(5), false);
    let legs = order.borrow();
    assert_eq!(legs[0], "setDuringOpening:true");
    assert_eq!(legs[1], "setGlanceStates");
    assert_eq!(legs[2], "configureGlanceElements");
    assert_eq!(legs[3], "setDuringOpening:false");
}

#[test]
fn order_quirk_states_before_configure() {
    // P3: the IMPORTANT order quirk — setGlanceStates PRECEDES
    // configureGlanceElements (the comment documents the
    // dependency — the leg-order pin).
    let order = RefCell::new(Vec::new());
    run_qo(&order, Some(5), false);
    let legs = order.borrow();
    assert!(legs[1].starts_with("setGlanceStates"));
    assert!(legs[2].starts_with("configureGlanceElements"));
}

#[test]
fn guard_null_browser_zero_legs() {
    // P3: the None-browser guard corner — ZERO legs (the seam
    // NEVER called — the probe P3 null witness).
    let order = RefCell::new(Vec::new());
    run_qo(&order, None, false);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn guard_during_opening_zero_legs() {
    // P3: the during-opening guard corner — ZERO legs (the
    // re-entrance skip; the probe P3 during witness).
    let order = RefCell::new(Vec::new());
    run_qo(&order, Some(5), true);
    assert_eq!(order.borrow().len(), 0);
}

#[test]
fn flag_pair_verbatim() {
    // P3: the flag pair — the VERBATIM true FIRST + the VERBATIM
    // false LAST (the bracket shape).
    let order = RefCell::new(Vec::new());
    run_qo(&order, Some(5), false);
    let legs = order.borrow();
    assert!(legs[0].ends_with(":true"));
    assert!(legs[3].ends_with(":false"));
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setDuringOpening"))
            .count(),
        2
    );
}

#[test]
fn family_b219_b221_delegation_pin() {
    // P3: the family pin — the quick-open delegation seams
    // (setGlanceStates = B219 port shape; configureGlanceElements
    // = B221 port shape — the same manager family).
    let order = RefCell::new(Vec::new());
    run_qo(&order, Some(1), false);
    let legs = order.borrow();
    assert!(legs.iter().any(|l| l == "setGlanceStates"));
    assert!(legs.iter().any(|l| l == "configureGlanceElements"));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the pass path ALWAYS 4 legs; the guard
    // corners ALWAYS 0 (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_qo(&order, Some(i), false);
        assert_eq!(order.borrow().len(), 4, "iteration {i}");
        let guard = RefCell::new(Vec::new());
        run_qo(&guard, None, false);
        assert_eq!(guard.borrow().len(), 0, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX browser handle — the pass path (the handle flows
    // only through the guard).
    let order = RefCell::new(Vec::new());
    run_qo(&order, Some(u64::MAX), false);
    assert_eq!(order.borrow().len(), 4);
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_qo(&zero, Some(0), false);
    assert_eq!(zero.borrow().len(), 4);
}

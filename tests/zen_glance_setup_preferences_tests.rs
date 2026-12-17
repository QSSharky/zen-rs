// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setupPreferences()` —
// `src/zen/glance/ZenGlanceManager.mjs:208` (Q1210 — size 8): the
// XPCOMUtils.defineLazyPreferenceGetter with the THREE VERBATIM
// literals (the JS constant name + the pref path + the false
// default) — 1 leg. Citation: ZenGlanceManager.mjs:208 — the
// queue row Q1210 (own line, exact, no range). Pins from probe
// b221_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::glance::setup_preferences;
use std::cell::RefCell;

/// The IN-TEST reference — the 1-leg sequence.
fn ref_sp(lazy_pref: u64) -> Vec<String> {
    vec![format!(
        "defineLazyPreferenceGetter:{lazy_pref}:SHOULD_OPEN_EXTERNAL_TABS_IN_GLANCE:zen.glance.open-essential-external-links:false"
    )]
}

fn run_sp(order: &RefCell<Vec<String>>, lazy_pref: u64) {
    setup_preferences(lazy_pref, |owner, name, pref, default| {
        order.borrow_mut().push(format!(
            "defineLazyPreferenceGetter:{owner}:{name}:{pref}:{default}"
        ));
    });
}

#[test]
fn unit_reference_one_leg() {
    // P1: the reference 1-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_sp(&order, 11);
    assert_eq!(*order.borrow(), ref_sp(11));
    assert_eq!(order.borrow().len(), 1);
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT leg — the single defineLazyPreferenceGetter.
    let order = RefCell::new(Vec::new());
    run_sp(&order, 11);
    assert_eq!(
        *order.borrow(),
        vec![
            "defineLazyPreferenceGetter:11:SHOULD_OPEN_EXTERNAL_TABS_IN_GLANCE:zen.glance.open-essential-external-links:false",
        ]
    );
}

#[test]
fn verbatim_literals() {
    // P1: ALL THREE literals VERBATIM — the JS constant name, the
    // pref path, the false default.
    let order = RefCell::new(Vec::new());
    run_sp(&order, 1);
    let legs = order.borrow();
    assert!(legs[0].contains("SHOULD_OPEN_EXTERNAL_TABS_IN_GLANCE"));
    assert!(legs[0].contains("zen.glance.open-essential-external-links"));
    assert!(legs[0].ends_with(":false"));
}

#[test]
fn false_default_verbatim() {
    // P1: the 4th argument is the VERBATIM false (the lazy-pref
    // default — the leg carries it as the tail).
    let order = RefCell::new(Vec::new());
    run_sp(&order, 2);
    assert!(order.borrow()[0].ends_with(":false"));
    assert!(!order.borrow()[0].ends_with(":true"));
}

#[test]
fn lazy_pref_owner_flow() {
    // P1: the lazy_pref handle flows into the FIRST seam argument
    // (the owner — this._lazyPref host-side).
    let order = RefCell::new(Vec::new());
    run_sp(&order, 999);
    assert!(order.borrow()[0].starts_with("defineLazyPreferenceGetter:999:"));
}

#[test]
fn family_b220_connect_pair() {
    // The family pin: setupPreferences is the B220 connect-time
    // sibling (setup_observers :217 — the observer wiring pair;
    // the B221 port runs right after the constructor connect).
    let sp_order = RefCell::new(Vec::new());
    run_sp(&sp_order, 1);
    let so_order = RefCell::new(Vec::new());
    rewritten_rust::zen::glance::setup_observers(
        |topic| so_order.borrow_mut().push(format!("addObserver:{topic}")),
        |event, once| {
            so_order
                .borrow_mut()
                .push(format!("addEventListener:{event}:once={once}"));
        },
    );
    assert_eq!(sp_order.borrow().len(), 1);
    assert_eq!(so_order.borrow().len(), 2);
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY one defineLazyPreferenceGetter leg per
    // call (no duplicated registrations).
    let order = RefCell::new(Vec::new());
    run_sp(&order, 5);
    let legs = order.borrow();
    assert_eq!(legs.len(), 1);
    assert!(legs[0].starts_with("defineLazyPreferenceGetter:"));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 1 leg; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_sp(&order, i);
        let legs = order.borrow();
        assert_eq!(legs.len(), 1, "iteration {i}");
        assert_eq!(*legs, ref_sp(i), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX lazy-pref owner + zero handles — the literals are
    // the payload; the owner flows verbatim.
    let order = RefCell::new(Vec::new());
    run_sp(&order, u64::MAX);
    assert!(order.borrow()[0].starts_with(&format!("defineLazyPreferenceGetter:{}:", u64::MAX)));
    let zero = RefCell::new(Vec::new());
    run_sp(&zero, 0);
    assert!(zero.borrow()[0].starts_with("defineLazyPreferenceGetter:0:"));
}

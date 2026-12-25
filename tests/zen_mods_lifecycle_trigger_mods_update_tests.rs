// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `triggerModsUpdate()` —
// `src/zen/mods/ZenMods.mjs:629` (Q2036 — size 6): the ONE toggle
// hop (getBoolPref BEFORE setBoolPref — the JS argument
// evaluation) with the updatePref key riding as the PLAIN
// argument. Citation: ZenMods.mjs:629 — the queue row Q2036 (own
// line, exact, no range). Pins from probe b202_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::mods::trigger_mods_update;
use std::cell::RefCell;

fn run_trigger(order: &RefCell<Vec<String>>, pref_key: &str, current: bool) {
    trigger_mods_update(
        pref_key,
        |key, value| {
            order.borrow_mut().push(format!("set:{key}:{value}"));
        },
        |key| {
            order.borrow_mut().push(format!("get:{key}"));
            current
        },
    );
}

fn reference_trigger(order: &RefCell<Vec<String>>, pref_key: &str, current: bool) {
    // Independent test reference for the original body
    // (ZenMods.mjs:629-634): the second argument
    // `!getBoolPref(key)` evaluates FIRST, then setBoolPref(key,
    // toggled).
    order.borrow_mut().push(format!("get:{pref_key}"));
    order
        .borrow_mut()
        .push(format!("set:{pref_key}:{}", !current));
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (key/current
    // matrix).
    let cases = [
        ("zen.mods.updated-value-observer", false),
        ("zen.mods.updated-value-observer", true),
        ("k", false),
        ("k", true),
    ];
    for (pref_key, current) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_trigger(&port, pref_key, current);
        reference_trigger(&reference, pref_key, current);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn order_get_before_set() {
    // The order pin: get BEFORE set (the JS argument evaluation —
    // probe P3 witness).
    let order = RefCell::new(Vec::new());
    run_trigger(&order, "zen.mods.updated-value-observer", false);
    assert_eq!(
        *order.borrow(),
        vec![
            "get:zen.mods.updated-value-observer".to_string(),
            "set:zen.mods.updated-value-observer:true".to_string(),
        ]
    );
}

#[test]
fn toggle_witness_false() {
    // current=false -> the set leg carries TRUE (probe P3
    // p3(false) witness).
    let order = RefCell::new(Vec::new());
    run_trigger(&order, "k", false);
    assert_eq!(order.borrow()[1], "set:k:true");
}

#[test]
fn toggle_witness_true() {
    // current=true -> the set leg carries FALSE (probe P3
    // p3(true) witness).
    let order = RefCell::new(Vec::new());
    run_trigger(&order, "k", true);
    assert_eq!(order.borrow()[1], "set:k:false");
}

#[test]
fn key_rides_verbatim() {
    // The pref key rides BOTH legs verbatim (the member read —
    // the host supplies update_pref()).
    let order = RefCell::new(Vec::new());
    run_trigger(&order, "zen.mods.updated-value-observer", true);
    let legs = order.borrow();
    assert_eq!(legs[0], "get:zen.mods.updated-value-observer");
    assert_eq!(legs[1], "set:zen.mods.updated-value-observer:false");
}

#[test]
fn literal_leg_counts() {
    // The count: exactly 2 legs (get + set) — probe P3 witness.
    let order = RefCell::new(Vec::new());
    run_trigger(&order, "k", false);
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the leg count + the toggle stable.
    for i in 0..1000u64 {
        let current = i % 2 == 0;
        let order = RefCell::new(Vec::new());
        run_trigger(&order, "k", current);
        let legs = order.borrow();
        assert_eq!(legs.len(), 2, "iteration {i}");
        assert_eq!(legs[1], format!("set:k:{}", !current));
    }
}

#[test]
fn security_extremes() {
    // A 4096-char key — the extremes flow verbatim on both legs.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_trigger(&order, &long, false);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("get:{long}"));
    assert_eq!(legs[1], format!("set:{long}:true"));
}

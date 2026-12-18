// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateMods(mods = undefined)` —
// `src/zen/mods/ZenMods.mjs:620` (Q2035 — size 8): the
// falsy-parameter guard + write + checkForModChanges (Q2038
// seam). Citation: ZenMods.mjs:620 — the queue row Q2035 (own
// line, exact, no range). Pins from probe b242_probe.js P3
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::mods::update_mods;
use std::cell::RefCell;

fn run_update(order: &RefCell<Vec<String>>, mods: Option<u64>, file: &str, fallback: u64) {
    update_mods(
        mods,
        file,
        || {
            order.borrow_mut().push("get_mods".to_string());
            fallback
        },
        |f, h| {
            order.borrow_mut().push(format!("write:{f}:{h}"));
        },
        || {
            order.borrow_mut().push("check".to_string());
        },
    );
}

fn reference_update(order: &RefCell<Vec<String>>, mods: Option<u64>, file: &str, fallback: u64) {
    // Independent test reference for the original body
    // (ZenMods.mjs:620-627): the falsy guard (!mods — None
    // mirrors undefined/null; ANY provided map — INCLUDING an
    // empty one — skips) → writeJSON → checkForModChanges.
    let handle = match mods {
        Some(h) => h,
        None => {
            order.borrow_mut().push("get_mods".to_string());
            fallback
        }
    };
    order.borrow_mut().push(format!("write:{file}:{handle}"));
    order.borrow_mut().push("check".to_string());
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (falsy/
    // truthy/handle matrix).
    let cases = [
        (None, "zen-themes.json", 7u64),
        (Some(3), "f.json", 7),
        (Some(0), "d", 9),
        (Some(u64::MAX), "big", 1),
    ];
    for (mods, file, fallback) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_update(&port, mods, file, fallback);
        reference_update(&reference, mods, file, fallback);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn falsy_arm_three_legs() {
    // The falsy arm (None — the JS undefined default parameter):
    // get_mods → write → check — 3 legs (probe P3 falsy witness).
    let order = RefCell::new(Vec::new());
    run_update(&order, None, "zen-themes.json", 7);
    assert_eq!(
        *order.borrow(),
        vec![
            "get_mods".to_string(),
            "write:zen-themes.json:7".to_string(),
            "check".to_string(),
        ]
    );
}

#[test]
fn truthy_arm_two_legs() {
    // The truthy arm (Some — ANY provided map, INCLUDING the
    // zero handle — JS objects are truthy): write → check, NO
    // get_mods (probe P3 truthy witness).
    let order = RefCell::new(Vec::new());
    run_update(&order, Some(3), "f", 7);
    assert_eq!(
        *order.borrow(),
        vec!["write:f:3".to_string(), "check".to_string()]
    );
}

#[test]
fn zero_handle_truthy() {
    // Some(0) — a PRESENT handle is TRUTHY (the provided-map arm;
    // the falsy mirror is None only).
    let order = RefCell::new(Vec::new());
    run_update(&order, Some(0), "f", 7);
    assert_eq!(order.borrow().len(), 2);
    assert_eq!(order.borrow()[0], "write:f:0");
}

#[test]
fn fallback_value_flows() {
    // The falsy fallback: the getMods handle rides VERBATIM into
    // the write leg.
    let order = RefCell::new(Vec::new());
    run_update(&order, None, "d", 42);
    assert_eq!(order.borrow()[1], "write:d:42");
}

#[test]
fn check_is_last_leg() {
    // checkForModChanges (the Q2038 seam) is the FINAL leg —
    // after the write (probe P3 order witness).
    let falsy = RefCell::new(Vec::new());
    run_update(&falsy, None, "f", 1);
    assert_eq!(falsy.borrow()[2], "check");
    let truthy = RefCell::new(Vec::new());
    run_update(&truthy, Some(1), "f", 1);
    assert_eq!(truthy.borrow()[1], "check");
}

#[test]
fn literal_leg_counts() {
    // The counts: falsy 3; truthy 2.
    let falsy = RefCell::new(Vec::new());
    run_update(&falsy, None, "f", 1);
    assert_eq!(falsy.borrow().len(), 3);
    let truthy = RefCell::new(Vec::new());
    run_update(&truthy, Some(1), "f", 1);
    assert_eq!(truthy.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let mods = if i % 3 == 0 { None } else { Some(i + 1) };
        let order = RefCell::new(Vec::new());
        run_update(&order, mods, "f", 7);
        let expected = if i % 3 == 0 { 3 } else { 2 };
        assert_eq!(order.borrow().len(), expected, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX fallback + Some(u64::MAX) truthy arm + a
    // 4096-char data file — the extremes flow verbatim.
    let long = "z".repeat(4096);
    let falsy = RefCell::new(Vec::new());
    run_update(&falsy, None, &long, u64::MAX);
    assert_eq!(falsy.borrow()[1], format!("write:{long}:{}", u64::MAX));
    let truthy = RefCell::new(Vec::new());
    run_update(&truthy, Some(u64::MAX), &long, 1);
    assert_eq!(truthy.borrow()[0], format!("write:{long}:{}", u64::MAX));
}

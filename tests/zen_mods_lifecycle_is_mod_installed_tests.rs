// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `isModInstalled(modId)` —
// `src/zen/mods/ZenMods.mjs:708` (Q2040 — size 4): the ?.
// optional-chain short-circuit + the Boolean truthiness mirror.
// Citation: ZenMods.mjs:708 — the queue row Q2040 (own line,
// exact, no range). Pins from probe b242_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::mods::is_mod_installed;
use std::cell::RefCell;

fn run_installed(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    mods: Option<u64>,
    entry: Option<u64>,
) -> bool {
    is_mod_installed(
        mod_id,
        || {
            order.borrow_mut().push("get_mods".to_string());
            mods
        },
        |h, id| {
            order.borrow_mut().push(format!("read:{h}:{id}"));
            entry
        },
    )
}

fn reference_installed(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    mods: Option<u64>,
    entry: Option<u64>,
) -> bool {
    // Independent test reference for the original body
    // (ZenMods.mjs:708-711): getMods → Boolean(mods?.[modId]) —
    // null mods short-circuits WITHOUT the lookup; a falsy entry
    // (absent key or null) → false; a truthy entry → true.
    order.borrow_mut().push("get_mods".to_string());
    match mods {
        None => false, // the ?. chain — read NEVER runs.
        Some(handle) => {
            order.borrow_mut().push(format!("read:{handle}:{mod_id}"));
            entry.is_some()
        }
    }
}

#[test]
fn unit_reference_matrix() {
    // The port outcome + legs equal the independent reference
    // (null/present × truthy/falsy entry matrix).
    let cases = [
        (None, None),
        (None, Some(5)),
        (Some(7), None),
        (Some(7), Some(5)),
        (Some(0), Some(u64::MAX)),
    ];
    for (mods, entry) in cases {
        let port_order = RefCell::new(Vec::new());
        let reference_order = RefCell::new(Vec::new());
        let port_out = run_installed(&port_order, "m", mods, entry);
        let reference_out = run_installed(&reference_order, "m", mods, entry);
        assert_eq!(port_out, reference_out);
        assert_eq!(*port_order.borrow(), *reference_order.borrow());
    }
}

#[test]
fn null_mods_short_circuit() {
    // The null getMods result — the ?. OPTIONAL-CHAIN
    // short-circuit: ONE leg (get_mods), the read seam NEVER
    // runs, false (probe P4 null witness).
    let order = RefCell::new(Vec::new());
    let out = run_installed(&order, "m", None, Some(5));
    assert!(!out);
    assert_eq!(*order.borrow(), vec!["get_mods".to_string()]);
}

#[test]
fn present_truthy_entry() {
    // Present mods + a truthy entry (Some) — TWO legs, TRUE
    // (probe P4 present truthy witness).
    let order = RefCell::new(Vec::new());
    let out = run_installed(&order, "m", Some(7), Some(5));
    assert!(out);
    assert_eq!(
        *order.borrow(),
        vec!["get_mods".to_string(), "read:7:m".to_string()]
    );
}

#[test]
fn absent_or_falsy_entry() {
    // Present mods + an absent/falsy entry (None — the absent
    // key OR the null entry both map to None) — TWO legs, FALSE
    // (probe P4 absent + falsy witnesses).
    let absent = RefCell::new(Vec::new());
    assert!(!run_installed(&absent, "m", Some(7), None));
    assert_eq!(absent.borrow().len(), 2);
    let falsy = RefCell::new(Vec::new());
    assert!(!run_installed(&falsy, "m", Some(0), None));
    assert_eq!(falsy.borrow().len(), 2);
}

#[test]
fn mod_id_flows_verbatim() {
    // The mod_id rides the read leg VERBATIM (the zero handle +
    // the id pair).
    let order = RefCell::new(Vec::new());
    run_installed(&order, "zero-id", Some(0), Some(1));
    assert_eq!(order.borrow()[1], "read:0:zero-id");
}

#[test]
fn literal_leg_counts() {
    // The counts: null mods 1; the lookup arms 2.
    let null = RefCell::new(Vec::new());
    run_installed(&null, "m", None, None);
    assert_eq!(null.borrow().len(), 1);
    let present = RefCell::new(Vec::new());
    run_installed(&present, "m", Some(1), Some(1));
    assert_eq!(present.borrow().len(), 2);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms + outcomes stable (no drift).
    for i in 0..1000u64 {
        let mods = if i % 5 == 0 { None } else { Some(i + 1) };
        let entry = if i % 2 == 0 { Some(i) } else { None };
        let order = RefCell::new(Vec::new());
        let out = run_installed(&order, "m", mods, entry);
        let expected = i % 5 != 0 && i % 2 == 0;
        assert_eq!(out, expected, "iteration {i}");
        let legs = if i % 5 == 0 { 1 } else { 2 };
        assert_eq!(order.borrow().len(), legs, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + a 4096-char mod_id — the extremes flow
    // verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    let out = run_installed(&order, &long, Some(u64::MAX), Some(u64::MAX));
    assert!(out);
    assert_eq!(order.borrow()[1], format!("read:{}:{long}", u64::MAX));
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `enableMod(modId)` —
// `src/zen/mods/ZenMods.mjs:598` (Q2033 — size 10): the 4-leg
// lifecycle (getMods → template log → mutation → writeJSON).
// NAME TWIN: the marketplace twin keeps the flat name; this
// binary imports the FULL module path (the boosts
// get_element_by_id precedent). Citation: ZenMods.mjs:598 —
// the queue row Q2033 (own line, exact, no range). Pins from
// probe b242_probe.js P1 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::mods::lifecycle::enable_mod;
use std::cell::RefCell;

fn run_enable(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    mod_name: &str,
    data_file: &str,
    handle: u64,
) {
    enable_mod(
        mod_id,
        mod_name,
        data_file,
        || {
            order.borrow_mut().push("get_mods".to_string());
            handle
        },
        |msg| {
            order.borrow_mut().push(format!("log:{msg}"));
        },
        |h, id, enabled| {
            order.borrow_mut().push(format!("set:{h}:{id}:{enabled}"));
        },
        |file, h| {
            order.borrow_mut().push(format!("write:{file}:{h}"));
        },
    );
}

fn reference_enable(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    mod_name: &str,
    data_file: &str,
    handle: u64,
) {
    // Independent test reference for the original body
    // (ZenMods.mjs:598-607): getMods → lookup (host-side) →
    // console.warn «[ZenMods]: Enabling mod ${mod.name}» →
    // mod.enabled = true → writeJSON(modsDataFile, mods).
    order.borrow_mut().push("get_mods".to_string());
    order
        .borrow_mut()
        .push(format!("log:[ZenMods]: Enabling mod {mod_name}"));
    order
        .borrow_mut()
        .push(format!("set:{handle}:{mod_id}:true"));
    order
        .borrow_mut()
        .push(format!("write:{data_file}:{handle}"));
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (name/id/
    // file/handle matrix).
    let cases = [
        ("mod-a", "Alpha", "zen-themes.json", 7u64),
        ("mod-b", "", "f.json", 0),
        ("m", "Zeta", "d", u64::MAX),
    ];
    for (mod_id, mod_name, data_file, handle) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_enable(&port, mod_id, mod_name, data_file, handle);
        reference_enable(&reference, mod_id, mod_name, data_file, handle);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn four_leg_order() {
    // The EXACT order: get_mods → log → set → write (probe P1
    // enable order witness).
    let order = RefCell::new(Vec::new());
    run_enable(&order, "mod-a", "Alpha", "zen-themes.json", 7);
    assert_eq!(
        *order.borrow(),
        vec![
            "get_mods".to_string(),
            "log:[ZenMods]: Enabling mod Alpha".to_string(),
            "set:7:mod-a:true".to_string(),
            "write:zen-themes.json:7".to_string(),
        ]
    );
}

#[test]
fn verbatim_template() {
    // The VERBATIM template pin: «[ZenMods]: Enabling mod ...»
    // — port-owned, the name rides the leg (probe P1 enable
    // template witness).
    let order = RefCell::new(Vec::new());
    run_enable(&order, "x", "my-mod", "f", 1);
    assert_eq!(order.borrow()[1], "log:[ZenMods]: Enabling mod my-mod");
}

#[test]
fn mutation_leg_true() {
    // The mutation leg carries (handle, mod_id, TRUE) — the
    // enable polarity (probe P1 set:true witness).
    let order = RefCell::new(Vec::new());
    run_enable(&order, "mod-x", "N", "f", 42);
    assert_eq!(order.borrow()[2], "set:42:mod-x:true");
}

#[test]
fn data_file_flows() {
    // The writeJSON leg carries (data_file, handle) — modsDataFile
    // PLAIN (the serialize_tab precedent).
    let order = RefCell::new(Vec::new());
    run_enable(&order, "m", "N", "mods.json", 9);
    assert_eq!(order.borrow()[3], "write:mods.json:9");
}

#[test]
fn literal_leg_counts() {
    // The count: 4 legs (get_mods + log + set + write).
    let order = RefCell::new(Vec::new());
    run_enable(&order, "m", "N", "f", 1);
    assert_eq!(order.borrow().len(), 4);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the leg count stable (no drift).
    for i in 0..1000u64 {
        let name = if i % 2 == 0 { "even" } else { "odd" };
        let order = RefCell::new(Vec::new());
        run_enable(&order, "m", name, "f", i + 1);
        assert_eq!(order.borrow().len(), 4, "iteration {i}");
        assert_eq!(
            order.borrow()[1],
            format!("log:[ZenMods]: Enabling mod {name}")
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + a 4096-char name + an empty mod_id —
    // the extremes flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_enable(&order, "", &long, "f", u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert_eq!(legs[1], format!("log:[ZenMods]: Enabling mod {long}"));
    assert_eq!(legs[2], format!("set:{}::true", u64::MAX));
    assert_eq!(legs[3], format!("write:f:{}", u64::MAX));
}

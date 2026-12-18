// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `disableMod(modId)` —
// `src/zen/mods/ZenMods.mjs:609` (Q2034 — size 10): the EXACT
// MIRROR of enable_mod — «Disabling» template + FALSE mutation.
// NAME TWIN: the marketplace twin keeps the flat name; this
// binary imports the FULL module path (the boosts
// get_element_by_id precedent). Citation: ZenMods.mjs:609 —
// the queue row Q2034 (own line, exact, no range). Pins from
// probe b242_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::mods::lifecycle::disable_mod;
use std::cell::RefCell;

fn run_disable(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    mod_name: &str,
    data_file: &str,
    handle: u64,
) {
    disable_mod(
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

fn reference_disable(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    mod_name: &str,
    data_file: &str,
    handle: u64,
) {
    // Independent test reference for the original body
    // (ZenMods.mjs:609-618): getMods → lookup (host-side) →
    // console.warn «[ZenMods]: Disabling mod ${mod.name}» →
    // mod.enabled = false → writeJSON(modsDataFile, mods).
    order.borrow_mut().push("get_mods".to_string());
    order
        .borrow_mut()
        .push(format!("log:[ZenMods]: Disabling mod {mod_name}"));
    order
        .borrow_mut()
        .push(format!("set:{handle}:{mod_id}:false"));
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
        ("m", "Omega", "d", u64::MAX),
    ];
    for (mod_id, mod_name, data_file, handle) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_disable(&port, mod_id, mod_name, data_file, handle);
        reference_disable(&reference, mod_id, mod_name, data_file, handle);
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn four_leg_order_mirror() {
    // The EXACT mirror order: get_mods → log → set(false) →
    // write (probe P2 disable legs witness).
    let order = RefCell::new(Vec::new());
    run_disable(&order, "mod-a", "Alpha", "zen-themes.json", 7);
    assert_eq!(
        *order.borrow(),
        vec![
            "get_mods".to_string(),
            "log:[ZenMods]: Disabling mod Alpha".to_string(),
            "set:7:mod-a:false".to_string(),
            "write:zen-themes.json:7".to_string(),
        ]
    );
}

#[test]
fn verbatim_template_disabling() {
    // The VERBATIM template pin: «[ZenMods]: Disabling mod ...»
    // — the mirror flips the verb (probe P2 disable template
    // witness).
    let order = RefCell::new(Vec::new());
    run_disable(&order, "x", "my-mod", "f", 1);
    assert_eq!(order.borrow()[1], "log:[ZenMods]: Disabling mod my-mod");
}

#[test]
fn mutation_leg_false() {
    // The mutation leg carries (handle, mod_id, FALSE) — the
    // disable polarity (probe P2 set:false witness).
    let order = RefCell::new(Vec::new());
    run_disable(&order, "mod-x", "N", "f", 42);
    assert_eq!(order.borrow()[2], "set:42:mod-x:false");
}

#[test]
fn enable_disable_polarity_pair() {
    // The polarity pair: the SAME shape, opposite booleans —
    // the twin functions differ ONLY in the template verb + the
    // mutation value (the mirror-pair pin).
    let en = RefCell::new(Vec::new());
    let dis = RefCell::new(Vec::new());
    enable_pair_probe(&en);
    enable_pair_probe2(&dis);
    assert_eq!(en.borrow()[1], "log:[ZenMods]: Enabling mod P");
    assert_eq!(dis.borrow()[1], "log:[ZenMods]: Disabling mod P");
    assert_eq!(en.borrow()[2], "set:7:p:true");
    assert_eq!(dis.borrow()[2], "set:7:p:false");
}

fn enable_pair_probe(order: &RefCell<Vec<String>>) {
    rewritten_rust::zen::mods::lifecycle::enable_mod(
        "p",
        "P",
        "f",
        || {
            order.borrow_mut().push("get_mods".to_string());
            7
        },
        |msg| order.borrow_mut().push(format!("log:{msg}")),
        |h, id, enabled| order.borrow_mut().push(format!("set:{h}:{id}:{enabled}")),
        |_file, _h| {},
    );
}

fn enable_pair_probe2(order: &RefCell<Vec<String>>) {
    run_disable(order, "p", "P", "f", 7);
}

#[test]
fn data_file_flows() {
    // The writeJSON leg carries (data_file, handle) — modsDataFile
    // PLAIN (the serialize_tab precedent).
    let order = RefCell::new(Vec::new());
    run_disable(&order, "m", "N", "mods.json", 9);
    assert_eq!(order.borrow()[3], "write:mods.json:9");
}

#[test]
fn literal_leg_counts() {
    // The count: 4 legs (get_mods + log + set + write).
    let order = RefCell::new(Vec::new());
    run_disable(&order, "m", "N", "f", 1);
    assert_eq!(order.borrow().len(), 4);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the leg count stable (no drift).
    for i in 0..1000u64 {
        let name = if i % 2 == 0 { "even" } else { "odd" };
        let order = RefCell::new(Vec::new());
        run_disable(&order, "m", name, "f", i + 1);
        assert_eq!(order.borrow().len(), 4, "iteration {i}");
        assert_eq!(
            order.borrow()[1],
            format!("log:[ZenMods]: Disabling mod {name}")
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + a 4096-char name + an empty mod_id —
    // the extremes flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_disable(&order, "", &long, "f", u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs.len(), 4);
    assert_eq!(legs[1], format!("log:[ZenMods]: Disabling mod {long}"));
    assert_eq!(legs[2], format!("set:{}::false", u64::MAX));
    assert_eq!(legs[3], format!("write:f:{}", u64::MAX));
}

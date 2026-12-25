// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `removeMod(modId, triggerUpdate =
// true)` — `src/zen/mods/ZenMods.mjs:580` (Q2032 — size 17): the
// folder computation (host-side, PLAIN argument) + the template
// log + the remove + getMods + delete + writeJSON + the
// conditional trigger tail. NAME TWIN: the marketplace twin
// keeps the flat name (Q0009 zen-settings.js:167); this binary
// imports the FULL module path (the B242 precedent). Citation:
// ZenMods.mjs:580 — the queue row Q2032 (own line, exact, no
// range). Pins from probe b202_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::mods::lifecycle::remove_mod;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_remove(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    mod_path: &str,
    data_file: &str,
    trigger_update: Option<bool>,
    handle: u64,
) {
    remove_mod(
        mod_id,
        mod_path,
        data_file,
        trigger_update,
        |msg| {
            order.borrow_mut().push(format!("log:{msg}"));
        },
        |path| {
            order.borrow_mut().push(format!("remove:{path}"));
        },
        || {
            order.borrow_mut().push("get_mods".to_string());
            handle
        },
        |h, id| {
            order.borrow_mut().push(format!("delete:{h}:{id}"));
        },
        |file, h| {
            order.borrow_mut().push(format!("write:{file}:{h}"));
        },
        || {
            order.borrow_mut().push("trigger".to_string());
        },
    );
}

fn reference_remove(
    order: &RefCell<Vec<String>>,
    mod_id: &str,
    mod_path: &str,
    data_file: &str,
    trigger_update: Option<bool>,
    handle: u64,
) {
    // Independent test reference for the original body
    // (ZenMods.mjs:580-596): the folder is host-side; console.warn
    // «[ZenMods]: Removing mod ${modPath}» -> IOUtils.remove
    // (options host-side) -> getMods -> delete -> writeJSON ->
    // the conditional trigger (the default parameter `= true`
    // fires ONLY on undefined).
    order
        .borrow_mut()
        .push(format!("log:[ZenMods]: Removing mod {mod_path}"));
    order.borrow_mut().push(format!("remove:{mod_path}"));
    order.borrow_mut().push("get_mods".to_string());
    order.borrow_mut().push(format!("delete:{handle}:{mod_id}"));
    order
        .borrow_mut()
        .push(format!("write:{data_file}:{handle}"));
    if trigger_update.unwrap_or(true) {
        order.borrow_mut().push("trigger".to_string());
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (id/path/
    // file/handle/trigger matrix).
    let cases = [
        ("mod-a", "/p/mod-a", "zen-themes.json", None, 7u64),
        ("mod-b", "/p/b", "f.json", Some(false), 0),
        ("m", "/p/m", "d", Some(true), u64::MAX),
    ];
    for (mod_id, mod_path, data_file, trigger_update, handle) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_remove(&port, mod_id, mod_path, data_file, trigger_update, handle);
        reference_remove(
            &reference,
            mod_id,
            mod_path,
            data_file,
            trigger_update,
            handle,
        );
        assert_eq!(*port.borrow(), *reference.borrow());
    }
}

#[test]
fn leg_order_default_trigger() {
    // The EXACT order with the DEFAULT trigger (None -> true):
    // log -> remove -> get_mods -> delete -> write -> trigger
    // (probe P2 scenario f — 6 legs).
    let order = RefCell::new(Vec::new());
    run_remove(
        &order,
        "mod-a",
        "/chrome/zen-themes/mod-a",
        "zen-themes.json",
        None,
        7,
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "log:[ZenMods]: Removing mod /chrome/zen-themes/mod-a".to_string(),
            "remove:/chrome/zen-themes/mod-a".to_string(),
            "get_mods".to_string(),
            "delete:7:mod-a".to_string(),
            "write:zen-themes.json:7".to_string(),
            "trigger".to_string(),
        ]
    );
}

#[test]
fn verbatim_template() {
    // The VERBATIM template pin: «[ZenMods]: Removing mod ...»
    // — port-owned, the path rides the leg (probe P2 log
    // witness).
    let order = RefCell::new(Vec::new());
    run_remove(&order, "x", "/deep/path", "f", Some(false), 1);
    assert_eq!(order.borrow()[0], "log:[ZenMods]: Removing mod /deep/path");
}

#[test]
fn trigger_default_none() {
    // The default-parameter pin: None (undefined) -> the trigger
    // FIRES (the JS `= true` default — probe P2 f witness).
    let order = RefCell::new(Vec::new());
    run_remove(&order, "m", "/p", "f", None, 1);
    let legs = order.borrow();
    assert_eq!(legs.len(), 6);
    assert_eq!(legs[5], "trigger");
}

#[test]
fn trigger_false_skips() {
    // Some(false) -> the trigger leg SKIPPED — 5 legs (probe P2
    // scenario g witness).
    let order = RefCell::new(Vec::new());
    run_remove(&order, "m", "/p", "f", Some(false), 1);
    let legs = order.borrow();
    assert_eq!(legs.len(), 5);
    assert_eq!(legs[4], "write:f:1");
}

#[test]
fn trigger_true_fires() {
    // Some(true) -> the trigger fires — 6 legs.
    let order = RefCell::new(Vec::new());
    run_remove(&order, "m", "/p", "f", Some(true), 1);
    let legs = order.borrow();
    assert_eq!(legs.len(), 6);
    assert_eq!(legs[5], "trigger");
}

#[test]
fn delete_leg_rides() {
    // The delete leg carries (handle, mod_id) — the B240 w-seam
    // shape (probe P2 delete witness).
    let order = RefCell::new(Vec::new());
    run_remove(&order, "mod-x", "/p", "f", Some(false), 42);
    assert_eq!(order.borrow()[3], "delete:42:mod-x");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the leg count stable (trigger variants
    // alternate; no drift).
    for i in 0..1000u64 {
        let trigger_update = match i % 3 {
            0 => None,
            1 => Some(false),
            _ => Some(true),
        };
        let order = RefCell::new(Vec::new());
        run_remove(&order, "m", "/p", "f", trigger_update, i + 1);
        let expect = if trigger_update == Some(false) { 5 } else { 6 };
        assert_eq!(order.borrow().len(), expect, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + a 4096-char path + an empty mod_id — the
    // extremes flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    run_remove(&order, "", &long, "f", None, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs.len(), 6);
    assert_eq!(legs[0], format!("log:[ZenMods]: Removing mod {long}"));
    assert_eq!(legs[1], format!("remove:{long}"));
    assert_eq!(legs[3], format!("delete:{}:", u64::MAX));
    assert_eq!(legs[4], format!("write:f:{}", u64::MAX));
}

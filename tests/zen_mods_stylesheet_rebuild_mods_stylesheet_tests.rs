// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#rebuildModsStylesheet()` —
// `src/zen/mods/ZenMods.mjs:81` (Q2007 — size 22): the leg order
// (getEnabledMods → writeStylesheet → the Promise.all map →
// setDefaults → writeToDom → insertStylesheet), the empty-mods
// sequence (map_one NEVER runs), the ModPrefsEntry shape (the
// preferences handle rides OPAQUE — the B202 get_mods precedent).
// Citation: ZenMods.mjs:81 — the queue row Q2007 (own line,
// exact, no range). Pins from probe b204_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
// Complexity 22 > 20 — PER-BRANCH unit tests on every branch
// (the GOAL §3 rule).
use rewritten_rust::zen::mods::{rebuild_mods_stylesheet, ModPrefsEntry, StylesheetModInput};
use std::cell::RefCell;

/// The default mod input.
fn mod_input(id: &str, name: &str, enabled: Option<bool>) -> StylesheetModInput {
    StylesheetModInput {
        id: id.to_string(),
        name: Some(name.to_string()),
        description: None,
        author: None,
        readme: None,
        readme_url: None,
        enabled,
    }
}

/// The default map answer — the preferences handle 77.
fn entry(name: &str, enabled: Option<bool>) -> ModPrefsEntry {
    ModPrefsEntry {
        name: Some(name.to_string()),
        enabled,
        preferences: 77,
    }
}

/// The port run — the six seams log their legs.
fn run_rebuild(
    order: &RefCell<Vec<String>>,
    mods: Vec<StylesheetModInput>,
    entries: Vec<ModPrefsEntry>,
) {
    let mut entry_iter = entries.into_iter();
    rebuild_mods_stylesheet(
        || {
            order.borrow_mut().push("get_enabled_mods".to_string());
            mods
        },
        |list| {
            order.borrow_mut().push(format!(
                "write_stylesheet:[{}]",
                list.iter()
                    .map(|m| m.id.clone())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        },
        move |module| {
            order.borrow_mut().push(format!("map_one:{}", module.id));
            entry_iter.next().expect("entries match mods")
        },
        move |list| {
            order.borrow_mut().push(format!(
                "set_defaults:[{}]",
                list.iter()
                    .map(|e| e.preferences.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        },
        move |list| {
            order.borrow_mut().push(format!(
                "write_to_dom:[{}]",
                list.iter()
                    .map(|e| e.preferences.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        },
        || {
            order.borrow_mut().push("insert_stylesheet".to_string());
        },
    );
    // The entries rode out through the seams — the port returns
    // nothing; the test observes the order log.
}

/// Independent test reference for the original body
/// (ZenMods.mjs:81-102): the leg sequence — the empty-mods leg
/// still runs every seam EXCEPT map_one.
fn reference_rebuild(
    order: &RefCell<Vec<String>>,
    mods: Vec<StylesheetModInput>,
    n_entries: usize,
) {
    order.borrow_mut().push("get_enabled_mods".to_string());
    order.borrow_mut().push(format!(
        "write_stylesheet:[{}]",
        mods.iter()
            .map(|m| m.id.clone())
            .collect::<Vec<_>>()
            .join(",")
    ));
    for m in &mods {
        order.borrow_mut().push(format!("map_one:{}", m.id));
    }
    order.borrow_mut().push(format!(
        "set_defaults:[{}]",
        vec!["77"; n_entries].join(",")
    ));
    order.borrow_mut().push(format!(
        "write_to_dom:[{}]",
        vec!["77"; n_entries].join(",")
    ));
    order.borrow_mut().push("insert_stylesheet".to_string());
}

#[test]
fn unit_leg_order() {
    // The full leg sequence with two mods.
    let order = RefCell::new(Vec::new());
    run_rebuild(
        &order,
        vec![mod_input("a", "A", None), mod_input("b", "B", Some(true))],
        vec![entry("A", None), entry("B", Some(true))],
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "get_enabled_mods",
            "write_stylesheet:[a,b]",
            "map_one:a",
            "map_one:b",
            "set_defaults:[77,77]",
            "write_to_dom:[77,77]",
            "insert_stylesheet",
        ]
    );
}

#[test]
fn unit_empty_mods_sequence() {
    // The empty-mods leg — every seam still runs; map_one NEVER
    // runs (the map over an empty Vec).
    let order = RefCell::new(Vec::new());
    run_rebuild(&order, Vec::new(), Vec::new());
    assert_eq!(
        *order.borrow(),
        vec![
            "get_enabled_mods",
            "write_stylesheet:[]",
            "set_defaults:[]",
            "write_to_dom:[]",
            "insert_stylesheet",
        ]
    );
}

#[test]
fn unit_entry_shape() {
    // The ModPrefsEntry fields ride (name/enabled/preferences —
    // the { name, enabled, preferences } literal shape).
    let order = RefCell::new(Vec::new());
    let mods = vec![mod_input("a", "A", Some(false))];
    let name_rides = mods[0].name.clone();
    let enabled_rides = mods[0].enabled;
    run_rebuild(
        &order,
        mods,
        vec![ModPrefsEntry {
            name: name_rides,
            enabled: enabled_rides,
            preferences: 5,
        }],
    );
    let seen = order.borrow();
    assert_eq!(seen[2], "map_one:a");
    assert_eq!(seen[3], "set_defaults:[5]");
}

#[test]
fn unit_mods_identity() {
    // The SAME mods list feeds write_stylesheet (borrow) and the
    // map (consume) — the JS object identity mirrors.
    let order = RefCell::new(Vec::new());
    run_rebuild(
        &order,
        vec![mod_input("x", "X", None)],
        vec![entry("X", None)],
    );
    let seen = order.borrow();
    assert_eq!(seen[1], "write_stylesheet:[x]");
    assert_eq!(seen[2], "map_one:x");
}

#[test]
fn unit_reference_matrix() {
    // The port order equals the independent reference across the
    // mod-list shapes.
    let cases: Vec<Vec<StylesheetModInput>> = vec![
        Vec::new(),
        vec![mod_input("a", "A", None)],
        vec![mod_input("a", "A", None), mod_input("b", "B", Some(true))],
        vec![
            mod_input("a", "A", Some(false)),
            mod_input("b", "B", None),
            mod_input("c", "C", Some(true)),
        ],
    ];
    for mods in cases {
        let n = mods.len();
        let port_order = RefCell::new(Vec::new());
        run_rebuild(
            &port_order,
            mods.clone(),
            (0..n).map(|_| entry("E", None)).collect(),
        );
        let ref_order = RefCell::new(Vec::new());
        reference_rebuild(&ref_order, mods, n);
        assert_eq!(*port_order.borrow(), *ref_order.borrow());
    }
}

#[test]
fn unit_write_sees_slice_before_map() {
    // The write_stylesheet seam receives the FULL borrowed slice
    // BEFORE the map consumes the Vec (the leg order is not
    // re-orderable).
    let order = RefCell::new(Vec::new());
    run_rebuild(
        &order,
        vec![mod_input("a", "A", None), mod_input("b", "B", None)],
        vec![entry("A", None), entry("B", None)],
    );
    let seen = order.borrow();
    let write_pos = seen
        .iter()
        .position(|e| e.starts_with("write_stylesheet"))
        .expect("write leg");
    let map_pos = seen
        .iter()
        .position(|e| e.starts_with("map_one"))
        .expect("map leg");
    assert!(write_pos < map_pos);
}

#[test]
fn unit_preferences_handle_verbatim() {
    // The preferences handle rides VERBATIM (u64::MAX — the
    // opaque host handle; no transformation).
    let order = RefCell::new(Vec::new());
    run_rebuild(
        &order,
        vec![mod_input("a", "A", None)],
        vec![ModPrefsEntry {
            name: Some("A".to_string()),
            enabled: None,
            preferences: u64::MAX,
        }],
    );
    let seen = order.borrow();
    assert_eq!(seen[3], format!("set_defaults:[{}]", u64::MAX));
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `hideSidebar()` —
// `src/zen/compact-mode/ZenCompactMode.mjs:313` (Q0967 — size 5):
// setBoolPref(hide-tabbar, true) → setBoolPref(hide-toolbar, false) →
// _dispatchLayoutUpdate(). Citation: ZenCompactMode.mjs:313 — the
// queue row Q0967 (own line, exact, no range). Pins from probe
// b202_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::compact_mode::hide_sidebar;
use std::cell::RefCell;

/// The IN-TEST reference — an independent order model.
fn ref_hide_sidebar(seen: &mut Vec<(String, bool)>) {
    // JS: setBoolPref("zen.view.compact.hide-tabbar", true);
    seen.push(("zen.view.compact.hide-tabbar".to_string(), true));
    // JS: setBoolPref("zen.view.compact.hide-toolbar", false);
    seen.push(("zen.view.compact.hide-toolbar".to_string(), false));
}

#[test]
fn unit_pref_order_tabbar_true_then_toolbar_false() {
    // P1 order witness: hide-tabbar=true FIRST, hide-toolbar=false
    // SECOND (the JS statement sequence).
    let seen = RefCell::new(Vec::new());
    hide_sidebar(
        |name, val| seen.borrow_mut().push((name.to_string(), val)),
        || (),
    );
    assert_eq!(
        *seen.borrow(),
        vec![
            ("zen.view.compact.hide-tabbar".to_string(), true),
            ("zen.view.compact.hide-toolbar".to_string(), false),
        ]
    );
}

#[test]
fn unit_literal_tabbar_verbatim() {
    // The VERBATIM pref name "zen.view.compact.hide-tabbar" reaches
    // the seam (the first leg).
    let first = std::cell::RefCell::new(String::new());
    hide_sidebar(
        |name, _| {
            // record the FIRST leg only (the seam runs twice —
            // overwrite would capture the LAST).
            if first.borrow().is_empty() {
                *first.borrow_mut() = name.to_string();
            }
        },
        || (),
    );
    assert_eq!(*first.borrow(), "zen.view.compact.hide-tabbar");
}

#[test]
fn unit_literal_toolbar_verbatim() {
    // The VERBATIM pref name "zen.view.compact.hide-toolbar" reaches
    // the seam (the second leg).
    let names = RefCell::new(Vec::new());
    hide_sidebar(|name, _| names.borrow_mut().push(name.to_string()), || ());
    assert_eq!(
        *names.borrow(),
        vec![
            "zen.view.compact.hide-tabbar".to_string(),
            "zen.view.compact.hide-toolbar".to_string()
        ]
    );
}

#[test]
fn unit_toolbar_set_to_false() {
    // P1: the hide-toolbar leg is set to FALSE (the mirror of
    // hideToolbar — hiding the sidebar SHOWS the toolbar).
    let values = RefCell::new(Vec::new());
    hide_sidebar(|_, val| values.borrow_mut().push(val), || ());
    assert_eq!(*values.borrow(), vec![true, false]);
}

#[test]
fn unit_dispatch_after_both_prefs() {
    // P1: the dispatch runs LAST (after both pref sets — the
    // witness: the dispatch counter sees both prefs already set).
    let prefs = std::cell::Cell::new(0);
    let dispatched_at = std::cell::Cell::new(-1);
    hide_sidebar(
        |_, _| prefs.set(prefs.get() + 1),
        || dispatched_at.set(prefs.get()),
    );
    assert_eq!(dispatched_at.get(), 2); // both prefs ran before dispatch
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: the port performs pure pref writes + dispatch
    // (no arithmetic, no panic surface).
    let seen = RefCell::new(Vec::new());
    hide_sidebar(
        |name, val| seen.borrow_mut().push((name.to_string(), val)),
        || (),
    );
    assert_eq!(seen.borrow().len(), 2);
}

#[test]
fn family_pair_hide_toolbar_mirror() {
    // Family pin (Q0968 — hideToolbar): the MIRROR — hideToolbar
    // sets toolbar=true THEN tabbar=false (the order swaps); the
    // two ports share the pref-literal set + dispatch-last shape but
    // differ in the order (witnessed by the swapped sequence).
    let sidebar_order = RefCell::new(Vec::new());
    hide_sidebar(
        |name, _| sidebar_order.borrow_mut().push(name.to_string()),
        || (),
    );
    let toolbar_order = RefCell::new(Vec::new());
    rewritten_rust::zen::compact_mode::hide_toolbar(
        |name, _| toolbar_order.borrow_mut().push(name.to_string()),
        || (),
    );
    assert_eq!(sidebar_order.borrow()[0], "zen.view.compact.hide-tabbar");
    assert_eq!(toolbar_order.borrow()[0], "zen.view.compact.hide-toolbar");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_hide_sidebar(&mut expect);
        let actual = RefCell::new(Vec::new());
        hide_sidebar(
            |name, val| actual.borrow_mut().push((name.to_string(), val)),
            || (),
        );
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}

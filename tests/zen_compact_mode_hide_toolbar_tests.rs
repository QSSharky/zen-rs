// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `hideToolbar()` —
// `src/zen/compact-mode/ZenCompactMode.mjs:319` (Q0968 — size 5):
// setBoolPref(hide-toolbar, true) → setBoolPref(hide-tabbar, false) →
// _dispatchLayoutUpdate() — the MIRROR of hideSidebar. Citation:
// ZenCompactMode.mjs:319 — the queue row Q0968 (own line, exact, no
// range). Pins from probe b202_probe.js P2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::compact_mode::hide_toolbar;
use std::cell::RefCell;

/// The IN-TEST reference — an independent order model.
fn ref_hide_toolbar(seen: &mut Vec<(String, bool)>) {
    // JS: setBoolPref("zen.view.compact.hide-toolbar", true);
    seen.push(("zen.view.compact.hide-toolbar".to_string(), true));
    // JS: setBoolPref("zen.view.compact.hide-tabbar", false);
    seen.push(("zen.view.compact.hide-tabbar".to_string(), false));
}

#[test]
fn unit_pref_order_toolbar_true_then_tabbar_false() {
    // P2 order witness: hide-toolbar=true FIRST, hide-tabbar=false
    // SECOND (the MIRROR of hideSidebar).
    let seen = RefCell::new(Vec::new());
    hide_toolbar(
        |name, val| seen.borrow_mut().push((name.to_string(), val)),
        || (),
    );
    assert_eq!(
        *seen.borrow(),
        vec![
            ("zen.view.compact.hide-toolbar".to_string(), true),
            ("zen.view.compact.hide-tabbar".to_string(), false),
        ]
    );
}

#[test]
fn unit_literal_toolbar_verbatim_first() {
    // The VERBATIM pref name "zen.view.compact.hide-toolbar" is the
    // FIRST leg here (vs hideSidebar where tabbar is first).
    let first = std::cell::RefCell::new(String::new());
    hide_toolbar(
        |name, _| {
            // record the FIRST leg only (the seam runs twice —
            // overwrite would capture the LAST).
            if first.borrow().is_empty() {
                *first.borrow_mut() = name.to_string();
            }
        },
        || (),
    );
    assert_eq!(*first.borrow(), "zen.view.compact.hide-toolbar");
}

#[test]
fn unit_tabbar_set_to_false() {
    // P2: the hide-tabbar leg is set to FALSE (the mirror of
    // hideSidebar — hiding the toolbar SHOWS the sidebar).
    let values = RefCell::new(Vec::new());
    hide_toolbar(|_, val| values.borrow_mut().push(val), || ());
    assert_eq!(*values.borrow(), vec![true, false]);
}

#[test]
fn unit_dispatch_after_both_prefs() {
    // P2: the dispatch runs LAST (after both pref sets).
    let prefs = std::cell::Cell::new(0);
    let dispatched_at = std::cell::Cell::new(-1);
    hide_toolbar(
        |_, _| prefs.set(prefs.get() + 1),
        || dispatched_at.set(prefs.get()),
    );
    assert_eq!(dispatched_at.get(), 2);
}

#[test]
fn unit_mirror_differs_from_sidebar() {
    // P2 witness: the order is the EXACT MIRROR of hideSidebar
    // (toolbar-first here vs tabbar-first there — the two legs swap).
    // Each capture records the FIRST leg only (the seams run twice;
    // overwrite would capture the LAST).
    let toolbar_first = std::cell::RefCell::new(String::new());
    hide_toolbar(
        |name, _| {
            if toolbar_first.borrow().is_empty() {
                *toolbar_first.borrow_mut() = name.to_string();
            }
        },
        || (),
    );
    assert_eq!(*toolbar_first.borrow(), "zen.view.compact.hide-toolbar");
    // the sibling hide_sidebar leads with tabbar (family pin):
    let sidebar_first = std::cell::RefCell::new(String::new());
    rewritten_rust::zen::compact_mode::hide_sidebar(
        |name, _| {
            if sidebar_first.borrow().is_empty() {
                *sidebar_first.borrow_mut() = name.to_string();
            }
        },
        || (),
    );
    assert_eq!(*sidebar_first.borrow(), "zen.view.compact.hide-tabbar");
    assert_ne!(
        *toolbar_first.borrow(),
        *sidebar_first.borrow() // mirror: different first leg
    );
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: pure pref writes + dispatch (no panic surface).
    let seen = RefCell::new(Vec::new());
    hide_toolbar(
        |name, val| seen.borrow_mut().push((name.to_string(), val)),
        || (),
    );
    assert_eq!(seen.borrow().len(), 2);
}

#[test]
fn family_pair_hide_both_composition() {
    // Family pin (Q0969 — hideBoth): hideBoth sets BOTH prefs to true
    // (no false leg) — the third composition of the same pref-pair +
    // dispatch-last shape (witnessed by the three ports coexisting).
    let seen = RefCell::new(Vec::new());
    rewritten_rust::zen::compact_mode::hide_both(
        |name, val| seen.borrow_mut().push((name.to_string(), val)),
        || (),
    );
    assert_eq!(
        *seen.borrow(),
        vec![
            ("zen.view.compact.hide-tabbar".to_string(), true),
            ("zen.view.compact.hide-toolbar".to_string(), true),
        ]
    );
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_hide_toolbar(&mut expect);
        let actual = RefCell::new(Vec::new());
        hide_toolbar(
            |name, val| actual.borrow_mut().push((name.to_string(), val)),
            || (),
        );
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}

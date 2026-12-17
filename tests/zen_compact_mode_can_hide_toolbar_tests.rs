// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get canHideToolbar()` —
// `src/zen/compact-mode/ZenCompactMode.mjs:420` (Q0975 — size 6):
// `return (Services.prefs.getBoolPref("zen.view.compact.hide-toolbar")
// && !gZenVerticalTabsManager._hasSetSingleToolbar);` — the `&&` chain
// with the NEGATION of the host flag. Citation: ZenCompactMode.mjs:420
// — the queue row Q0975 (own line, exact, no range). Pins from probe
// b202_probe.js P6 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::compact_mode::can_hide_toolbar;
use std::cell::Cell;

/// The IN-TEST reference — an independent &&-chain model.
fn ref_can_hide_toolbar(pref_value: bool, has_single_toolbar: bool) -> bool {
    // JS: getBoolPref("zen.view.compact.hide-toolbar") && !_hasSetSingleToolbar
    pref_value && !has_single_toolbar
}

#[test]
fn unit_pref_true_no_toolbar_yields_true() {
    // P6: hide-toolbar pref true + flag false → TRUE (the && chain
    // passes, the negation of false is true).
    assert!(can_hide_toolbar(|_| true, false));
}

#[test]
fn unit_pref_true_with_toolbar_blocked() {
    // P6: pref true + flag true → FALSE — the NEGATION leg blocks
    // (single-toolbar mode disallows hiding the toolbar).
    assert!(!can_hide_toolbar(|_| true, true));
}

#[test]
fn unit_pref_false_yields_false() {
    // P6: pref false → FALSE regardless of the flag (the && chain's
    // first leg already fails).
    assert!(!can_hide_toolbar(|_| false, false));
    assert!(!can_hide_toolbar(|_| false, true));
}

#[test]
fn unit_pref_literal_verbatim() {
    // The VERBATIM pref name "zen.view.compact.hide-toolbar" reaches
    // the seam (the toolbar gate reads the TOOLBAR pref — distinct
    // from the sidebar gate's tabbar literal).
    let name_seen = std::cell::RefCell::new(String::new());
    can_hide_toolbar(
        |name| {
            *name_seen.borrow_mut() = name.to_string();
            true
        },
        false,
    );
    assert_eq!(*name_seen.borrow(), "zen.view.compact.hide-toolbar");
}

#[test]
fn unit_pref_seam_called_exactly_once() {
    // One call in — one pref read out (no caching, no duplication).
    let calls = Cell::new(0);
    let out = can_hide_toolbar(
        |_| {
            calls.set(calls.get() + 1);
            true
        },
        false,
    );
    assert!(out);
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_security_bool_domain_no_panic() {
    // Security pin: the bool domain — all four combinations answer
    // cleanly against the reference.
    for pref in [true, false] {
        for flag in [true, false] {
            let out = can_hide_toolbar(|_| pref, flag);
            assert_eq!(out, ref_can_hide_toolbar(pref, flag));
        }
    }
}

#[test]
fn family_pair_literals_distinct() {
    // Family pin (Q0974 — canHideSidebar): the sibling gate reads the
    // TABBAR pref with an || chain; this gate reads the TOOLBAR pref
    // with && + negation. Same shape family, distinct literals AND
    // distinct chain operators (witnessed by both ports coexisting
    // with different answers for pref-true + flag-true).
    let sidebar = rewritten_rust::zen::compact_mode::can_hide_sidebar(|_| true, true);
    let toolbar = can_hide_toolbar(|_| true, true);
    assert!(sidebar); // || chain: true
    assert!(!toolbar); // && + negation: false
    assert_ne!(sidebar, toolbar);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input combination matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let pref = i % 2 == 0;
        let flag = i % 3 == 0;
        assert_eq!(
            can_hide_toolbar(|_| pref, flag),
            ref_can_hide_toolbar(pref, flag),
            "case {i}"
        );
    }
}

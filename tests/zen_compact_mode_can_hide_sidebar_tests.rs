// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get canHideSidebar()` —
// `src/zen/compact-mode/ZenCompactMode.mjs:413` (Q0974 — size 6):
// `return (Services.prefs.getBoolPref("zen.view.compact.hide-tabbar")
// || gZenVerticalTabsManager._hasSetSingleToolbar);` — the `||` chain.
// Citation: ZenCompactMode.mjs:413 — the queue row Q0974 (own line,
// exact, no range). Pins from probe b202_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::compact_mode::can_hide_sidebar;
use std::cell::Cell;

/// The IN-TEST reference — an independent ||-chain model.
fn ref_can_hide_sidebar(pref_value: bool, has_single_toolbar: bool) -> bool {
    // JS: getBoolPref("zen.view.compact.hide-tabbar") || _hasSetSingleToolbar
    pref_value || has_single_toolbar
}

#[test]
fn unit_pref_true_wins() {
    // P5: the hide-tabbar pref true → TRUE regardless of the flag.
    assert!(can_hide_sidebar(|_| true, false));
    assert!(can_hide_sidebar(|_| true, true));
}

#[test]
fn unit_flag_fallback_when_pref_false() {
    // P5: pref false + _hasSetSingleToolbar true → TRUE (the flag is
    // the fallback leg of the || chain).
    assert!(can_hide_sidebar(|_| false, true));
}

#[test]
fn unit_both_false_yields_false() {
    // P5: pref false + flag false → FALSE (neither leg fires).
    assert!(!can_hide_sidebar(|_| false, false));
}

#[test]
fn unit_pref_literal_verbatim() {
    // The VERBATIM pref name "zen.view.compact.hide-tabbar" reaches
    // the seam (the sidebar gate reads the TABBAR pref — distinct
    // from the toolbar gate's).
    let name_seen = std::cell::RefCell::new(String::new());
    can_hide_sidebar(
        |name| {
            *name_seen.borrow_mut() = name.to_string();
            false
        },
        false,
    );
    assert_eq!(*name_seen.borrow(), "zen.view.compact.hide-tabbar");
}

#[test]
fn unit_pref_seam_called_exactly_once() {
    // || short-circuit shape: the pref seam is evaluated EXACTLY
    // once per call (no retry, no double-read).
    let calls = Cell::new(0);
    let out = can_hide_sidebar(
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
    // Security pin: the bool domain (both values of both inputs) —
    // all four combinations answer cleanly.
    for pref in [true, false] {
        for flag in [true, false] {
            let out = can_hide_sidebar(|_| pref, flag);
            assert_eq!(out, ref_can_hide_sidebar(pref, flag));
        }
    }
}

#[test]
fn family_pair_or_vs_and_chain() {
    // Family pin (Q0975 — canHideToolbar): the sibling gate uses an
    // && chain with the NEGATION of the flag (pref-true + flag-true →
    // FALSE there; here || makes it TRUE — the chain shapes differ,
    // the pref literals differ).
    assert!(can_hide_sidebar(|_| true, true)); // || chain: true
    let toolbar = rewritten_rust::zen::compact_mode::can_hide_toolbar(|_| true, true);
    assert!(!toolbar); // && + negation: false
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input combination matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let pref = i % 2 == 0;
        let flag = i % 3 == 0;
        assert_eq!(
            can_hide_sidebar(|_| pref, flag),
            ref_can_hide_sidebar(pref, flag),
            "case {i}"
        );
    }
}

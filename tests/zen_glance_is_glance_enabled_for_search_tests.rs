// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#isGlanceEnabledForSearch()` —
// `src/zen/glance/ZenGlanceManager.mjs:2152` (Q1300 — size 6): the
// Services.prefs.getBoolPref read with the VERBATIM pref name +
// default true (leading-`#` convention dropped, B171). Citation:
// ZenGlanceManager.mjs:2152 — the queue row Q1300 (own line, exact,
// no range). Pins from probe b201_probe.js P6 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::is_glance_enabled_for_search;
use std::cell::Cell;

/// The IN-TEST reference — an independent pref-read model.
fn ref_is_enabled(pref_value: bool) -> bool {
    // JS: Services.prefs.getBoolPref("zen.glance.enable-contextmenu-search", true)
    // — the host resolves the pref; the port forwards.
    pref_value
}

#[test]
fn unit_pref_name_literal_verbatim() {
    // P6: the VERBATIM pref name reaches the seam.
    let name_seen = std::cell::RefCell::new(String::new());
    is_glance_enabled_for_search(|name, _| {
        *name_seen.borrow_mut() = name.to_string();
        true
    });
    assert_eq!(*name_seen.borrow(), "zen.glance.enable-contextmenu-search");
}

#[test]
fn unit_default_true_verbatim() {
    // P6: the VERBATIM default `true` reaches the seam (the second
    // argument).
    let default_seen = Cell::new(false);
    is_glance_enabled_for_search(|_, default| {
        default_seen.set(default);
        true
    });
    assert!(default_seen.get());
}

#[test]
fn unit_true_forwards() {
    // P6: the pref yields true — the port returns true.
    assert!(is_glance_enabled_for_search(|_, _| true));
}

#[test]
fn unit_false_forwards() {
    // P6: the pref yields false — the port returns false.
    assert!(!is_glance_enabled_for_search(|_, _| false));
}

#[test]
fn unit_seam_called_exactly_once() {
    // One call in — one pref read out (no caching, no duplication).
    let calls = Cell::new(0);
    for _ in 0..3 {
        is_glance_enabled_for_search(|_, _| {
            calls.set(calls.get() + 1);
            true
        });
    }
    assert_eq!(calls.get(), 3);
}

#[test]
fn unit_security_seam_bool_domain() {
    // Security pin: the bool domain — both values forward cleanly.
    assert_eq!(is_glance_enabled_for_search(|_, _| true), true);
    assert_eq!(is_glance_enabled_for_search(|_, _| false), false);
}

#[test]
fn family_pair_pref_seam_shape() {
    // Family pin: the pref-seam family — the B197 is_compact_mode
    // port reads prefs through a getBoolPref-style seam; this port
    // shares the shape but carries a DISTINCT VERBATIM pref name
    // ("zen.glance.enable-contextmenu-search" vs the compact-mode
    // prefs) + an explicit default true.
    let name_seen = std::cell::RefCell::new(String::new());
    is_glance_enabled_for_search(|name, _| {
        *name_seen.borrow_mut() = name.to_string();
        true
    });
    assert_eq!(*name_seen.borrow(), "zen.glance.enable-contextmenu-search");
    assert_ne!(*name_seen.borrow(), "zen.view.compact.hide-tabbar");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every pref value matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let value = i % 2 == 0;
        assert_eq!(
            is_glance_enabled_for_search(|_, _| value),
            ref_is_enabled(value),
            "case {i}"
        );
    }
}

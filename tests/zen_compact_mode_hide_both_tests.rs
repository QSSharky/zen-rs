// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `hideBoth()` —
// `src/zen/compact-mode/ZenCompactMode.mjs:325` (Q0969 — size 5):
// setBoolPref(hide-tabbar, true) → setBoolPref(hide-toolbar, true) →
// _dispatchLayoutUpdate(). Citation: ZenCompactMode.mjs:325 — the
// queue row Q0969 (own line, exact, no range). Pins from probe
// b202_probe.js P3 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::compact_mode::hide_both;
use std::cell::RefCell;

/// The IN-TEST reference — an independent order model.
fn ref_hide_both(seen: &mut Vec<(String, bool)>) {
    // JS: setBoolPref("zen.view.compact.hide-tabbar", true);
    seen.push(("zen.view.compact.hide-tabbar".to_string(), true));
    // JS: setBoolPref("zen.view.compact.hide-toolbar", true);
    seen.push(("zen.view.compact.hide-toolbar".to_string(), true));
}

#[test]
fn unit_both_prefs_true() {
    // P3: BOTH legs set to TRUE (the "both hidden" composition —
    // unlike the mirror pair where the second leg is false).
    let seen = RefCell::new(Vec::new());
    hide_both(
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
fn unit_pref_order_tabbar_first() {
    // P3: the hide-tabbar leg runs FIRST (same order as hideSidebar —
    // hideBoth extends the sidebar leg, it does not mirror).
    let first = std::cell::RefCell::new(String::new());
    hide_both(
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
fn unit_literal_pair_verbatim() {
    // Both VERBATIM pref names reach the seam (exact spellings —
    // dot-separated lowercase segments, hyphenated tails).
    let names = RefCell::new(Vec::new());
    hide_both(|name, _| names.borrow_mut().push(name.to_string()), || ());
    assert_eq!(
        *names.borrow(),
        vec![
            "zen.view.compact.hide-tabbar".to_string(),
            "zen.view.compact.hide-toolbar".to_string()
        ]
    );
    // the two literals are DISTINCT (no accidental duplication):
    assert_ne!(names.borrow()[0], names.borrow()[1]);
}

#[test]
fn unit_dispatch_after_both_prefs() {
    // P3: the dispatch runs LAST (witness: at dispatch time both
    // pref sets already ran).
    let prefs = std::cell::Cell::new(0);
    let dispatched_at = std::cell::Cell::new(-1);
    hide_both(
        |_, _| prefs.set(prefs.get() + 1),
        || dispatched_at.set(prefs.get()),
    );
    assert_eq!(dispatched_at.get(), 2);
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: pure pref writes + dispatch (no arithmetic, no
    // panic surface).
    let seen = RefCell::new(Vec::new());
    hide_both(
        |name, val| seen.borrow_mut().push((name.to_string(), val)),
        || (),
    );
    assert_eq!(seen.borrow().len(), 2);
}

#[test]
fn family_pair_trio_compositions() {
    // Family pin (Q0967/Q0968/Q0969): the three hide ports share the
    // pref-pair + dispatch-last shape; hideBoth is the composition
    // where BOTH values are true (sidebar: t/f, toolbar: f/t, both:
    // t/t — witnessed by the three second-leg values).
    let s = RefCell::new(Vec::new());
    rewritten_rust::zen::compact_mode::hide_sidebar(
        |name, val| s.borrow_mut().push((name.to_string(), val)),
        || (),
    );
    let t = RefCell::new(Vec::new());
    rewritten_rust::zen::compact_mode::hide_toolbar(
        |name, val| t.borrow_mut().push((name.to_string(), val)),
        || (),
    );
    let b = RefCell::new(Vec::new());
    hide_both(
        |name, val| b.borrow_mut().push((name.to_string(), val)),
        || (),
    );
    // second-leg values: false / false / true — hideBoth is the ONLY
    // all-true composition:
    assert_eq!(s.borrow()[1].1, false);
    assert_eq!(t.borrow()[1].1, false);
    assert_eq!(b.borrow()[0].1, true);
    assert_eq!(b.borrow()[1].1, true);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let mut expect = Vec::new();
        ref_hide_both(&mut expect);
        let actual = RefCell::new(Vec::new());
        hide_both(
            |name, val| actual.borrow_mut().push((name.to_string(), val)),
            || (),
        );
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}

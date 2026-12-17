// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #isCompactMode()` —
// `src/zen/library/ZenLibrary.mjs:308` (Q1350 — size 7): the
// manager.preference && (hide-tabbar || single-toolbar) chain.
// Citation: ZenLibrary.mjs:308 — the queue row Q1350 (own line,
// exact, no range). Pins from probe b197_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::is_compact_mode;
use std::cell::Cell;

/// The IN-TEST reference — an independent &&/|| short-circuit model.
fn ref_is_compact(preference: bool, pref1: bool, pref2: bool, reads: &Cell<usize>) -> bool {
    // JS: window.gZenCompactModeManager.preference && (...)
    if !preference {
        return false;
    }
    // JS: Services.prefs.getBoolPref("zen.view.compact.hide-tabbar") || ...
    reads.set(reads.get() + 1);
    if pref1 {
        return true;
    }
    // JS: ... || Services.prefs.getBoolPref("zen.view.use-single-toolbar")
    reads.set(reads.get() + 1);
    pref2
}

/// Runs the port; returns (result, the pref names the seam saw in
/// order, the read count).
fn port_run(preference: bool, pref1: bool, pref2: bool) -> (bool, Vec<String>, usize) {
    let reads = Cell::new(0);
    let names = std::cell::RefCell::new(Vec::new());
    let out = is_compact_mode(preference, |name| {
        names.borrow_mut().push(name.to_string());
        reads.set(reads.get() + 1);
        if reads.get() == 1 {
            pref1
        } else {
            pref2
        }
    });
    let logged = names.borrow().to_vec();
    (out, logged, reads.get())
}

#[test]
fn unit_preference_false_prefs_never_read() {
    // P5 witness: the && SHORT-CIRCUITS — preference false means
    // NEITHER getBoolPref runs (counter 0); the result is false.
    let (out, names, reads) = port_run(false, true, true);
    assert!(!out);
    assert_eq!(reads, 0);
    assert!(names.is_empty());
}

#[test]
fn unit_hide_tabbar_true_single_toolbar_never_read() {
    // P5 witness: the || SHORT-CIRCUITS — hide-tabbar true means
    // the single-toolbar pref NEVER runs (exactly 1 read).
    let (out, names, reads) = port_run(true, true, false);
    assert!(out);
    assert_eq!(reads, 1);
    assert_eq!(names, vec!["zen.view.compact.hide-tabbar"]);
}

#[test]
fn unit_both_prefs_read_when_hide_tabbar_false() {
    // P5: preference true + hide-tabbar false → BOTH prefs read (2),
    // result = single-toolbar.
    let (out_true, _, reads1) = port_run(true, false, true);
    assert!(out_true);
    assert_eq!(reads1, 2);
    let (out_false, _, reads2) = port_run(true, false, false);
    assert!(!out_false);
    assert_eq!(reads2, 2);
}

#[test]
fn unit_pref_name_literals_verbatim() {
    // The VERBATIM pref-name literals in call order (the B115/B118
    // precedent — the strings live IN the port).
    let (_, names, _) = port_run(true, false, false);
    assert_eq!(
        names,
        vec![
            "zen.view.compact.hide-tabbar",
            "zen.view.use-single-toolbar"
        ]
    );
}

#[test]
fn unit_security_extreme_preference_values() {
    // Security pin: every (preference, pref1, pref2) corner — no
    // panic, deterministic result.
    for a in [false, true] {
        for b in [false, true] {
            for c in [false, true] {
                let expect = a && (b || c);
                let (out, _, _) = port_run(a, b, c);
                assert_eq!(out, expect, "corner {a}/{b}/{c}");
            }
        }
    }
}

#[test]
fn family_pair_covers_window_buttons_reads_seam() {
    // Family pin (Q1351 — coversWindowButtons): the sibling getter
    // calls THIS getter (host-wired as its is_compact_mode seam) —
    // the chain: covers → (windows branch) → compact reads. Witnessed
    // by the pair coexisting with the seam contract.
    let reads = Cell::new(0);
    let compact = is_compact_mode(true, |name| {
        reads.set(reads.get() + 1);
        name == "zen.view.compact.hide-tabbar"
    });
    assert!(compact);
    assert_eq!(reads.get(), 1); // || short-circuit held inside too
    let covers = rewritten_rust::zen::library::covers_window_buttons(true, true, || true);
    assert!(!covers); // onRight true && !compact(true) → false
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every corner matches the independent reference —
    // stable answers, no drift.
    for i in 0..1000 {
        let preference = i % 2 == 0;
        let pref1 = i % 3 == 0;
        let pref2 = i % 5 == 0;
        let reads = Cell::new(0);
        let expect = ref_is_compact(preference, pref1, pref2, &reads);
        let (out, _, actual_reads) = port_run(preference, pref1, pref2);
        assert_eq!(out, expect, "case {i}");
        assert_eq!(actual_reads, reads.get(), "case {i} reads");
    }
}

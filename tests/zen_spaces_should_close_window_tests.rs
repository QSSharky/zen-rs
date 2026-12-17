// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `shouldCloseWindow()` —
// `src/zen/spaces/ZenSpaceManager.mjs:1220` (Q2691 — size 7):
// the THREE-leg disjunction with SHORT-CIRCUIT pref read.
// Citation: ZenSpaceManager.mjs:1220 — the queue row Q2691 (own
// line, exact, no range). Consumer: :1288 (ternary — boolean
// context). Pins from probe b193_probe.js P5 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::should_close_window;
use std::cell::Cell;

/// The IN-TEST reference — an independent explicit-branch model
/// with read counting.
fn ref_close(
    toolbar_visible: bool,
    pref_reads: &Cell<usize>,
    pref: bool,
    pwd: bool,
    ipw: bool,
) -> bool {
    if !toolbar_visible {
        return true; // leg 1 — the pref is NEVER read
    }
    pref_reads.set(pref_reads.get() + 1);
    if pref {
        return true; // leg 2 — the compound leg is never built
    }
    pwd && !ipw // leg 3
}

#[test]
fn unit_toolbar_hidden_true_zero_reads() {
    // P5 leg 1: hidden toolbar → true and the pref is NEVER read
    // (the || short-circuits left-to-right).
    let reads = Cell::new(0);
    assert!(should_close_window(
        false,
        |_| {
            reads.set(reads.get() + 1);
            true
        },
        false,
        false
    ));
    assert_eq!(reads.get(), 0);
}

#[test]
fn unit_pref_true_compound_not_built() {
    // P5 leg 2: the pref true → true; the compound leg is never
    // built (pwd/ipw cannot change the answer).
    let reads = Cell::new(0);
    assert!(should_close_window(
        true,
        |_| {
            reads.set(reads.get() + 1);
            true
        },
        true,
        true
    ));
    assert!(should_close_window(
        true,
        |_| {
            reads.set(reads.get() + 1);
            true
        },
        false,
        false
    ));
    assert_eq!(reads.get(), 2);
}

#[test]
fn unit_compound_truth_table() {
    // P5 leg 3: `pwd && !ipw` — the only true-cell is (pwd=true,
    // ipw=false); the other three cells are false.
    assert!(should_close_window(true, |_| false, true, false));
    assert!(!should_close_window(true, |_| false, true, true));
    assert!(!should_close_window(true, |_| false, false, true));
    assert!(!should_close_window(true, |_| false, false, false));
}

#[test]
fn unit_literal_verbatim() {
    // The pref key is VERBATIM — the seam receives the EXACT
    // literal «browser.tabs.closeWindowWithLastTab» (B115/B118
    // literal precedent).
    let seen = std::cell::RefCell::new(Vec::<String>::new());
    let _ = should_close_window(
        true,
        |key| {
            seen.replace(vec![key.to_string()]);
            false
        },
        false,
        false,
    );
    assert_eq!(
        *seen.borrow(),
        vec!["browser.tabs.closeWindowWithLastTab".to_string()]
    );
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer + read count equal the IN-TEST reference's
    // for every combo.
    for toolbar in [true, false] {
        for pref in [true, false] {
            for pwd in [true, false] {
                for ipw in [true, false] {
                    let port_reads = Cell::new(0);
                    let port = should_close_window(
                        toolbar,
                        |_| {
                            port_reads.set(port_reads.get() + 1);
                            pref
                        },
                        pwd,
                        ipw,
                    );
                    let ref_reads = Cell::new(0);
                    let reference = ref_close(toolbar, &ref_reads, pref, pwd, ipw);
                    assert_eq!(port, reference, "{toolbar}/{pref}/{pwd}/{ipw}");
                    assert_eq!(
                        port_reads.get(),
                        ref_reads.get(),
                        "{toolbar}/{pref}/{pwd}/{ipw}"
                    );
                }
            }
        }
    }
}

#[test]
fn unit_family_q2676_q2674_composition() {
    // Family pin: the compound leg composes the Q2676
    // `private_window_or_disabled` VALUE and the Q2674
    // `is_private_window` VALUE — the witness: a normal window
    // (workspaces allowed, syncing, not private) leaves the
    // compound leg false.
    let pwd = rewritten_rust::zen::spaces::private_window_or_disabled(true, true);
    assert!(!pwd);
    let ipw = rewritten_rust::zen::spaces::is_private_window(|| false);
    assert!(!ipw);
    assert!(!should_close_window(true, |_| false, pwd, ipw));
    // A workspaces-DISABLED window flips the compound leg true
    // (when the toolbar is visible and the pref false).
    let disabled = rewritten_rust::zen::spaces::private_window_or_disabled(false, true);
    assert!(disabled);
    assert!(should_close_window(true, |_| false, disabled, ipw));
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the answer and the read count are
    // exact every round (the short-circuit leg never reads).
    let reads = Cell::new(0);
    let mut expected_reads = 0usize;
    for i in 0..1000 {
        let toolbar = i % 4 != 0;
        let pref = i % 2 == 0;
        let pwd = i % 3 == 0;
        let ipw = i % 5 == 0;
        let out = should_close_window(
            toolbar,
            |_| {
                reads.set(reads.get() + 1);
                pref
            },
            pwd,
            ipw,
        );
        let expected = ref_close(toolbar, &Cell::new(0), pref, pwd, ipw);
        assert_eq!(out, expected);
        if toolbar {
            expected_reads += 1;
        }
        assert_eq!(reads.get(), expected_reads);
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port reads ONLY the injected pref seam with
    // the VERBATIM key — no ambient Services.prefs access at this
    // position. No DOM, no panic. The leg-1 short-circuit witness:
    // the seam is NEVER invoked when the toolbar is hidden.
    let invoked = Cell::new(false);
    let out = should_close_window(
        false,
        |_| {
            invoked.set(true);
            true
        },
        false,
        false,
    );
    assert!(out);
    assert!(!invoked.get());
}

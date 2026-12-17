// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get shouldShowContainers()` —
// `src/zen/spaces/ZenSpaceManager.mjs:1549` (Q2705 — size 6):
// `this.currentWindowIsSyncing &&
// Services.prefs.getBoolPref("privacy.userContext.ui.enabled")` —
// the conjunction with SHORT-CIRCUIT pref read. Citation:
// ZenSpaceManager.mjs:1549 — the queue row Q2705 (own line,
// exact, no range). Pins from probe b192_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{current_window_is_syncing, should_show_containers};
use std::cell::Cell;

#[test]
fn unit_both_true() {
    // P4: syncing + pref true → true.
    let out = should_show_containers(true, |_| true);
    assert!(out);
}

#[test]
fn unit_pref_false() {
    // P4: syncing + pref false → false (the pref WAS read).
    let out = should_show_containers(true, |_| false);
    assert!(!out);
}

#[test]
fn unit_syncing_false_short_circuits() {
    // P4 SHORT-CIRCUIT: syncing false → false and the pref is
    // NEVER read (the && leg order is preserved).
    let reads = Cell::new(0usize);
    let out = should_show_containers(false, |_| {
        reads.set(reads.get() + 1);
        true // even a true pref cannot rescue the gate
    });
    assert!(!out);
    assert_eq!(reads.get(), 0);
}

#[test]
fn unit_literal_verbatim() {
    // The pref key is VERBATIM — the seam receives the EXACT
    // literal «privacy.userContext.ui.enabled» (B115/B118
    // literal precedent: the key lives IN the port).
    let seen = std::cell::RefCell::new(Vec::<String>::new());
    let _ = should_show_containers(true, |key| {
        seen.replace(vec![key.to_string()]);
        true
    });
    assert_eq!(
        *seen.borrow(),
        vec!["privacy.userContext.ui.enabled".to_string()]
    );
}

#[test]
fn unit_family_q2675_operand() {
    // Family pin: the first operand is the Q2675 sync-state
    // getter VALUE (its own port, bool) — the all-good witness
    // (no attribute, flag passes, not private) composes into the
    // conjunction.
    let syncing = current_window_is_syncing(|_| false, None, false);
    assert!(syncing);
    assert!(should_show_containers(syncing, |_| true));
    // A private window (Q2675 false leg) blocks the gate.
    let blocked = current_window_is_syncing(|_| false, None, true);
    assert!(!blocked);
    assert!(!should_show_containers(blocked, |_| true));
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference (explicit
    // nested branches) for every combo.
    for syncing in [true, false] {
        for pref in [true, false] {
            let reference = if !syncing { false } else { pref };
            assert_eq!(should_show_containers(syncing, |_| pref), reference);
        }
    }
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the answer and the read count are
    // exact every round (one pref read per syncing round — the
    // short-circuit leg never reads).
    let reads = Cell::new(0usize);
    let mut expected_syncing = 0usize;
    for i in 0..1000 {
        let syncing = i % 3 != 0;
        let pref = i % 2 == 0;
        let out = should_show_containers(syncing, |_| {
            reads.set(reads.get() + 1);
            pref
        });
        assert_eq!(out, syncing && pref);
        if syncing {
            expected_syncing += 1;
        }
        assert_eq!(reads.get(), expected_syncing);
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port reads ONLY the injected pref seam with
    // the VERBATIM key — no other data path exists (no ambient
    // Services.prefs access at this position). No DOM, no panic.
    let seen = std::cell::RefCell::new(String::new());
    let out = should_show_containers(true, |key| {
        seen.replace(key.to_string());
        true
    });
    assert!(out);
    assert_eq!(*seen.borrow(), "privacy.userContext.ui.enabled".to_string());
}

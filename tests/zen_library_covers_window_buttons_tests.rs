// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #coversWindowButtons()` —
// `src/zen/library/ZenLibrary.mjs:319` (Q1351 — size 6): the
// windows-branch + `onRight && !isCompactMode` leg. Citation:
// ZenLibrary.mjs:319 — the queue row Q1351 (own line, exact, no
// range). Pins from probe b197_probe.js P6 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::covers_window_buttons;
use std::cell::Cell;

/// The IN-TEST reference — an independent branch + && model.
fn ref_covers(
    is_windows: bool,
    on_right: bool,
    compact: bool,
    compact_reads: &Cell<usize>,
) -> bool {
    // JS: if (!gZenVerticalTabsManager.isWindowsStyledButtons) {
    //       return !this.#libraryOnRight;
    //     }
    if !is_windows {
        return !on_right;
    }
    // JS: return this.#libraryOnRight && !this.#isCompactMode;
    // the && short-circuits: on_right false → compact NEVER read.
    if !on_right {
        return false;
    }
    compact_reads.set(compact_reads.get() + 1);
    !compact
}

#[test]
fn unit_not_windows_branch_returns_negated_on_right() {
    // P6: the first branch — isWindowsStyledButtons false → the
    // result is !libraryOnRight; the compact seam NEVER runs.
    let reads = Cell::new(0);
    assert!(!covers_window_buttons(false, true, || {
        reads.set(reads.get() + 1);
        true
    }));
    assert!(covers_window_buttons(false, false, || {
        reads.set(reads.get() + 1);
        true
    }));
    assert_eq!(reads.get(), 0);
}

#[test]
fn unit_windows_branch_and_short_circuit() {
    // P6 witness: windows + onRight false → the && SHORT-CIRCUITS —
    // the Q1350 compact getter seam NEVER runs (counter 0).
    let reads = Cell::new(0);
    let out = covers_window_buttons(true, false, || {
        reads.set(reads.get() + 1);
        true
    });
    assert!(!out);
    assert_eq!(reads.get(), 0);
}

#[test]
fn unit_windows_on_right_reads_compact() {
    // P6: windows + onRight true → the compact seam runs exactly
    // once; the result is its negation (both corners).
    let out_true = covers_window_buttons(true, true, || false);
    assert!(out_true); // !false
    let out_false = covers_window_buttons(true, true, || true);
    assert!(!out_false); // !true
}

#[test]
fn unit_full_truth_table() {
    // The complete 2x2x2 table against the reference shape.
    for is_windows in [false, true] {
        for on_right in [false, true] {
            for compact in [false, true] {
                let reads = Cell::new(0);
                let out = covers_window_buttons(is_windows, on_right, || {
                    reads.set(reads.get() + 1);
                    compact
                });
                let expect = ref_covers(is_windows, on_right, compact, &reads);
                assert_eq!(out, expect, "{is_windows}/{on_right}/{compact}");
            }
        }
    }
}

#[test]
fn unit_security_extreme_handles() {
    // Security pin: the bool inputs have no edge values beyond
    // true/false — every corner deterministic, no panic (covered by
    // the table above; this pin adds the single-seam-call shape).
    let calls = Cell::new(0);
    covers_window_buttons(true, true, || {
        calls.set(calls.get() + 1);
        false
    });
    assert_eq!(calls.get(), 1); // exactly one compact read per call
}

#[test]
fn family_pair_is_compact_mode_seam() {
    // Family pin (Q1350 — isCompactMode): the compact seam models
    // the `this.#isCompactMode` getter CALL — host-wired to the
    // Q1350 port. Witnessed by wiring the real port as the seam.
    let out = covers_window_buttons(true, true, || {
        rewritten_rust::zen::library::is_compact_mode(true, |name| {
            name == "zen.view.compact.hide-tabbar" // hide-tabbar true → || short-circuit
        })
    });
    // Q1350(true, hide-tabbar=true) = true → covers = true && !true = false.
    assert!(!out);
    let out2 = covers_window_buttons(true, true, || {
        rewritten_rust::zen::library::is_compact_mode(true, |_| false)
    });
    // Q1350(true, both false) = false → covers = true && !false = true.
    assert!(out2);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every corner matches the independent reference —
    // stable answers, no drift.
    for i in 0..1000 {
        let is_windows = i % 3 != 0;
        let on_right = i % 2 == 0;
        let compact = i % 5 == 0;
        let reads = Cell::new(0);
        let expect = ref_covers(is_windows, on_right, compact, &reads);
        let out = covers_window_buttons(is_windows, on_right, || {
            reads.set(reads.get() + 1);
            compact
        });
        assert_eq!(out, expect, "case {i}");
    }
}

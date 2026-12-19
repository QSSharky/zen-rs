// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `greatestOverlap(p1, s1, p2, s2)` —
// `src/zen/drag-and-drop/ZenDragAndDrop.js:456-475` (Q1036 — size 20):
// the nested overlap-percentage function (the only TRUE function among
// the B324 candidates; the sibling getTabShift/getOverlappedElement
// rows are lambda assignments — SKIP §8). Citation: ZenDragAndDrop.js:456
// — the queue row Q1036 (own line, exact, no range). Pins from probe
// b324_probe.js (74/74 — Node v24 host-language reimplementation).
use rewritten_rust::zen::drag_and_drop::zen_drag_and_drop::greatest_overlap;

// The IN-TEST reference — an independent JS-semantics model.
fn ref_greatest_overlap(p1: f64, s1: f64, p2: f64, s2: f64) -> f64 {
    let overlap_size = if p1 < p2 { p1 + s1 - p2 } else { p2 + s2 - p1 };
    if overlap_size <= 0.0 {
        return 0.0;
    }
    let a = overlap_size / s1;
    let b = overlap_size / s2;
    let m = if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b {
        a
    } else {
        b
    };
    if m.is_nan() {
        f64::NAN
    } else if m > 1.0 {
        1.0
    } else {
        m
    }
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_no_overlap_zero() {
    // G1: disjoint boxes — the overlap is 0 (the literal, before division).
    assert_eq!(greatest_overlap(0.0, 10.0, 20.0, 10.0), 0.0);
}

#[test]
fn unit_containment_saturates() {
    // G2: full containment — the fraction exceeds 1 and saturates.
    assert_eq!(greatest_overlap(0.0, 30.0, 10.0, 10.0), 1.0);
}

#[test]
fn unit_partial_overlap() {
    // G3: half overlap — 5/10 = 0.5.
    assert_eq!(greatest_overlap(0.0, 10.0, 5.0, 10.0), 0.5);
}

#[test]
fn unit_equal_positions_else_arm() {
    // G4: p1 == p2 takes the ELSE arm (the < is STRICT): overlap 5 —
    // max(5/10, 5/5) = 1 — saturated.
    assert_eq!(greatest_overlap(10.0, 10.0, 10.0, 5.0), 1.0);
}

#[test]
fn unit_zero_size_infinity_saturates() {
    // G6: s2 = 0 on the overlap path — 5/0 = Infinity — max saturates,
    // min(Inf, 1) = 1.
    assert_eq!(greatest_overlap(0.0, 10.0, 5.0, 0.0), 1.0);
}

#[test]
fn unit_nan_propagates() {
    // G8: QUIRK — Math.max/min PROPAGATE NaN (the f64::max/min NaN-
    // ignoring semantics would diverge); a NaN position yields NaN.
    assert!(greatest_overlap(f64::NAN, 10.0, 20.0, 10.0).is_nan());
}

#[test]
fn unit_fractional_literal() {
    // G9: 9.5 overlap of 10 — the 0.95 literal (the G13 twin: 1/10).
    assert_eq!(greatest_overlap(9.5, 10.0, 10.0, 10.0), 0.95);
    assert_eq!(greatest_overlap(0.0, 10.0, 9.0, 10.0), 0.1);
}

#[test]
fn unit_touching_edges_zero() {
    // G10: touching boxes — the overlap is exactly 0 (<= 0 guard).
    assert_eq!(greatest_overlap(0.0, 10.0, 10.0, 10.0), 0.0);
}

#[test]
fn unit_negative_position() {
    // G12: negative p1 with a large size — the overlap 20 saturates.
    assert_eq!(greatest_overlap(-10.0, 30.0, 0.0, 10.0), 1.0);
}

#[test]
fn unit_reference_model_grid() {
    // G-chain: the port matches the independent reference on a grid.
    let positions = [-10.0, 0.0, 5.0, 9.5, 10.0, 20.0];
    let sizes = [0.0, 5.0, 10.0, 30.0];
    for &p1 in &positions {
        for &s1 in &sizes {
            for &p2 in &positions {
                for &s2 in &sizes {
                    let got = greatest_overlap(p1, s1, p2, s2);
                    let want = ref_greatest_overlap(p1, s1, p2, s2);
                    if got.is_nan() {
                        assert!(want.is_nan(), "NaN mismatch at {p1},{s1},{p2},{s2}");
                    } else {
                        assert_eq!(got, want, "mismatch at {p1},{s1},{p2},{s2}");
                    }
                }
            }
        }
    }
}

#[test]
fn unit_purity_repeat() {
    // G-chain: the port is PURE — repeated calls are stable.
    for _ in 0..1000 {
        assert_eq!(greatest_overlap(0.0, 10.0, 5.0, 10.0), 0.5);
    }
}

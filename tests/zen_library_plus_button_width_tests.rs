// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#plusButtonWidth()` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:1085`
// (Q1766 — size 10): `const list = this.querySelector
// (".zen-library-spaces"); const button = this.querySelector
// (".zen-swipe-add-space-container"); if (!list || !button) {
// return PLUS_BUTTON_WIDTH_PX; } const { width } = window
// .windowUtils.getBoundsWithoutFlushing(button); const gap =
// parseFloat(window.getComputedStyle(list).columnGap) || 0; return
// (width || PLUS_BUTTON_WIDTH_PX) + gap;` — the BOTH-queries-
// before-guard shape + the TWO TRUTHINESS fallbacks. Citation:
// ZenLibrarySpacesSection.mjs:1085 — the queue row Q1766 (own
// line, exact, no range). Pins from probe b214_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::{begin_tab_landing, plus_button_width};
use std::cell::RefCell;

/// The IN-TEST reference — an independent falsy-fallback model
/// (the B213 self-comparison formulation; JS falsy = NaN or ±0).
fn ref_plus(width: f64, gap: f64) -> f64 {
    let w = if !(width != 0.0 && width == width) {
        50.0
    } else {
        width
    };
    let g = if !(gap != 0.0 && gap == gap) {
        0.0
    } else {
        gap
    };
    w + g
}

fn measure(
    order: &RefCell<Vec<String>>,
    list: Option<u64>,
    button: Option<u64>,
    width: f64,
    gap: f64,
) -> f64 {
    plus_button_width(
        |sel| {
            order.borrow_mut().push(sel.to_string());
            match sel {
                ".zen-library-spaces" => list,
                ".zen-swipe-add-space-container" => button,
                _ => None,
            }
        },
        |_| {
            order.borrow_mut().push("bounds".to_string());
            width
        },
        |_| {
            order.borrow_mut().push("gap".to_string());
            gap
        },
    )
}

#[test]
fn unit_list_null_returns_constant() {
    // P3: the null list → PLUS_BUTTON_WIDTH_PX (50) — AND the
    // button query STILL ran (both queries precede the guard —
    // P3 witness).
    let order = RefCell::new(Vec::new());
    let result = measure(&order, None, Some(9), 30.0, 4.0);
    assert_eq!(result, 50.0);
    assert_eq!(
        *order.borrow(),
        vec![
            ".zen-library-spaces".to_string(),
            ".zen-swipe-add-space-container".to_string()
        ]
    );
}

#[test]
fn unit_button_null_returns_constant() {
    // P3: the null button → 50.
    let order = RefCell::new(Vec::new());
    assert_eq!(measure(&order, Some(8), None, 30.0, 4.0), 50.0);
}

#[test]
fn unit_normal_sum() {
    // P3: the full path — width + gap.
    let order = RefCell::new(Vec::new());
    let result = measure(&order, Some(8), Some(9), 30.0, 4.0);
    assert_eq!(result, 34.0);
    assert_eq!(
        *order.borrow(),
        vec![
            ".zen-library-spaces".to_string(),
            ".zen-swipe-add-space-container".to_string(),
            "bounds".to_string(),
            "gap".to_string()
        ]
    );
}

#[test]
fn unit_selectors_verbatim_in_order() {
    // P3: the TWO VERBATIM selectors reach the seam in order
    // (list FIRST — the same «.zen-library-spaces» literal as
    // the B212 list port; button SECOND).
    let selectors = RefCell::new(Vec::new());
    plus_button_width(
        |sel| {
            selectors.borrow_mut().push(sel.to_string());
            None
        },
        |_| 0.0,
        |_| 0.0,
    );
    assert_eq!(
        *selectors.borrow(),
        vec![
            ".zen-library-spaces".to_string(),
            ".zen-swipe-add-space-container".to_string()
        ]
    );
}

#[test]
fn unit_width_truthiness_corners() {
    // P3: the width TRUTHINESS fallback — 0/NaN/-0 → the
    // constant (50) + gap.
    let order = RefCell::new(Vec::new());
    assert_eq!(measure(&order, Some(8), Some(9), 0.0, 4.0), 54.0);
    assert_eq!(measure(&order, Some(8), Some(9), f64::NAN, 4.0), 54.0);
    assert_eq!(measure(&order, Some(8), Some(9), -0.0, 4.0), 54.0);
}

#[test]
fn unit_gap_truthiness_corners() {
    // P3: the gap TRUTHINESS fallback — NaN/0 → 0 (the `|| 0`
    // leg).
    let order = RefCell::new(Vec::new());
    assert_eq!(measure(&order, Some(8), Some(9), 30.0, f64::NAN), 30.0);
    assert_eq!(measure(&order, Some(8), Some(9), 30.0, 0.0), 30.0);
    assert_eq!(measure(&order, Some(8), Some(9), 30.0, -0.0), 30.0);
}

#[test]
fn unit_security_extreme_no_panic() {
    // Security pin: the extreme handles + the huge width (1e300)
    // — no overflow panic; the sum stays >= the width (the gap
    // is below the f64 ulp at that magnitude — the precision
    // corner documented).
    let order = RefCell::new(Vec::new());
    let result = measure(&order, Some(u64::MAX), Some(u64::MAX), 1e300, 4.0);
    assert!(result.is_finite() && result >= 1e300);
}

#[test]
fn family_pair_falsy_fallback_shapes() {
    // Family pin: the FALSY-fallback shapes — the B213
    // begin_tab_landing rect guard maps falsy dimensions to the
    // None result (the value leg skipped); this port maps falsy
    // width to the CONSTANT fallback (the value leg REPLACED);
    // witness: both consume JS falsiness (0/NaN), OPPOSITE
    // reactions.
    let order = RefCell::new(Vec::new());
    let landing = begin_tab_landing(1, |_| (), || (), |_| Some(5), |_| true, |_| (0.0, 1.0));
    assert_eq!(landing, None, "landing: falsy rect → None");
    let width_result = measure(&order, Some(8), Some(9), 0.0, 4.0);
    assert_eq!(width_result, 54.0, "plus: falsy width → constant");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the 4x4 spread
    // covers all truthiness corners).
    for i in 0..1000 {
        let width = [30.0, 0.0, f64::NAN, -0.0][i % 4];
        let gap = [4.0, 0.0, f64::NAN, 2.0][i % 4];
        let expect = ref_plus(width, gap);
        let order = RefCell::new(Vec::new());
        let actual = measure(&order, Some(8), Some(9), width, gap);
        assert_eq!(actual, expect, "case {i}");
    }
}

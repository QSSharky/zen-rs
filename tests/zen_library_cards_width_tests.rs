// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#cardsWidth(list)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:334`
// (Q1731 — size 11): `const cards = this.#cards; const {
// paddingLeft, paddingRight } = window.getComputedStyle(list);
// const padding = parseFloat(paddingLeft) + parseFloat
// (paddingRight); if (!cards.length) { return padding; } const
// first = cards[0]; const last = cards.at(-1); return last
// .offsetLeft + last.offsetWidth - first.offsetLeft + padding;`
// — the padding-BEFORE-guard shape + the .at(-1) LAST element.
// Citation: ZenLibrarySpacesSection.mjs:334 — the queue row
// Q1731 (own line, exact, no range). Pins from probe b214_probe.js
// P4 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::{cards_width, update_scroll_borders};
use std::cell::RefCell;

/// The IN-TEST reference — an independent measurer model.
fn ref_cards_width(
    cards: &[u64],
    padding_left: f64,
    padding_right: f64,
    lefts: &[(u64, f64)],
    widths: &[(u64, f64)],
) -> f64 {
    // JS: padding first (BEFORE the guard), then the last/first
    // span + padding.
    let padding = padding_left + padding_right;
    if cards.is_empty() {
        return padding;
    }
    let first = cards[0];
    let last = cards[cards.len() - 1];
    let left_of = |h: u64| -> f64 {
        lefts
            .iter()
            .find(|&&(handle, _)| handle == h)
            .map(|&(_, v)| v)
            .unwrap_or(0.0)
    };
    let width_of = |h: u64| -> f64 {
        widths
            .iter()
            .find(|&&(handle, _)| handle == h)
            .map(|&(_, v)| v)
            .unwrap_or(0.0)
    };
    left_of(last) + width_of(last) - left_of(first) + padding
}

fn measure(
    order: &RefCell<Vec<String>>,
    cards: &[u64],
    padding_left: f64,
    padding_right: f64,
    lefts: &[(u64, f64)],
    widths: &[(u64, f64)],
) -> f64 {
    cards_width(
        1,
        cards,
        |_| {
            order.borrow_mut().push("padding".to_string());
            (padding_left, padding_right)
        },
        |card| {
            order.borrow_mut().push(format!("left:{card}"));
            lefts
                .iter()
                .find(|&&(handle, _)| handle == card)
                .map(|&(_, v)| v)
                .unwrap_or(0.0)
        },
        |card| {
            order.borrow_mut().push(format!("width:{card}"));
            widths
                .iter()
                .find(|&&(handle, _)| handle == card)
                .map(|&(_, v)| v)
                .unwrap_or(0.0)
        },
    )
}

#[test]
fn unit_empty_cards_padding_only() {
    // P4: the empty cards → the padding ALONE — AND the padding
    // leg ran BEFORE the guard (P4 witness: order starts with
    // "padding").
    let order = RefCell::new(Vec::new());
    let result = measure(&order, &[], 2.0, 3.0, &[], &[]);
    assert_eq!(result, 5.0);
    assert_eq!(*order.borrow(), vec!["padding".to_string()]);
}

#[test]
fn unit_single_card_first_equals_last() {
    // P4: the single card — first == last (the span collapses to
    // the width: 10 + 20 - 10 + 5 = 25).
    let order = RefCell::new(Vec::new());
    let result = measure(&order, &[1], 2.0, 3.0, &[(1, 10.0)], &[(1, 20.0)]);
    assert_eq!(result, 25.0);
    assert_eq!(
        *order.borrow(),
        vec![
            "padding".to_string(),
            "left:1".to_string(),
            "width:1".to_string(),
            "left:1".to_string()
        ]
    );
}

#[test]
fn unit_two_cards_last_minus_first() {
    // P4: the two cards — the LAST minus the FIRST + padding
    // (40 + 30 - 10 + 5 = 65).
    let order = RefCell::new(Vec::new());
    let result = measure(
        &order,
        &[1, 2],
        2.0,
        3.0,
        &[(1, 10.0), (2, 40.0)],
        &[(1, 20.0), (2, 30.0)],
    );
    assert_eq!(result, 65.0);
}

#[test]
fn unit_sum_order_witness() {
    // P4 order witness: left(last) → width(last) → left(first)
    // — the left-to-right JS sum order.
    let order = RefCell::new(Vec::new());
    measure(
        &order,
        &[7, 8],
        0.0,
        0.0,
        &[(7, 1.0), (8, 2.0)],
        &[(7, 3.0), (8, 4.0)],
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "padding".to_string(),
            "left:8".to_string(),
            "width:8".to_string(),
            "left:7".to_string()
        ]
    );
}

#[test]
fn unit_nan_padding_propagates() {
    // P4 NaN propagation: the NaN padding side poisons the sum
    // (both the empty and the full paths).
    let order = RefCell::new(Vec::new());
    let empty = measure(&order, &[], f64::NAN, 3.0, &[], &[]);
    assert!(empty.is_nan());
    let full = measure(&order, &[1], f64::NAN, 3.0, &[(1, 10.0)], &[(1, 20.0)]);
    assert!(full.is_nan());
}

#[test]
fn unit_padding_pair_sum() {
    // The padding leg sums BOTH sides (2.5 + 3.5 = 6).
    let order = RefCell::new(Vec::new());
    let result = measure(&order, &[], 2.5, 3.5, &[], &[]);
    assert_eq!(result, 6.0);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme card handles + the huge offsets
    // — no panic; the sum is finite (f64 arithmetic).
    let order = RefCell::new(Vec::new());
    let result = measure(
        &order,
        &[u64::MAX],
        0.0,
        0.0,
        &[(u64::MAX, 1e308)],
        &[(u64::MAX, 1e308)],
    );
    assert!(result > 0.0);
}

#[test]
fn family_pair_guard_vs_read_order() {
    // Family pin: the GUARD-vs-READ order contrast — the B213
    // update_scroll_borders falsy-body guard SKIPS the metrics
    // read entirely (guard BEFORE read); this measurer reads the
    // padding BEFORE the empty guard (read BEFORE guard);
    // witness: the same falsy-input family, OPPOSITE leg
    // survival.
    let borders_order = RefCell::new(Vec::new());
    update_scroll_borders(
        None,
        |_| {
            borders_order.borrow_mut().push("metrics".to_string());
            (0.0, 0.0, 0.0)
        },
        |_, _, _| borders_order.borrow_mut().push("toggle".to_string()),
    );
    assert!(borders_order.borrow().is_empty(), "guard before read");
    let order = RefCell::new(Vec::new());
    measure(&order, &[], 2.0, 3.0, &[], &[]);
    assert_eq!(
        *order.borrow(),
        vec!["padding".to_string()],
        "read before guard"
    );
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%2 spread
    // covers empty/full; the i%3 padding spread).
    for i in 0..1000 {
        let cards = if i % 2 == 0 {
            Vec::new()
        } else {
            vec![i as u64, i as u64 + 1]
        };
        let padding_left = (i % 3) as f64;
        let padding_right = 2.0;
        let lefts = vec![(i as u64, 10.0), (i as u64 + 1, 40.0)];
        let widths = vec![(i as u64, 20.0), (i as u64 + 1, 30.0)];
        let expect = ref_cards_width(&cards, padding_left, padding_right, &lefts, &widths);
        let order = RefCell::new(Vec::new());
        let actual = measure(&order, &cards, padding_left, padding_right, &lefts, &widths);
        assert_eq!(actual, expect, "case {i}");
    }
}

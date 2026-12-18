// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getSignatureLength()` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:457` (Q0440 — size 7, SYNC):
// the fold SEED 0 (the negatives clamped by the seed); the JS NaN-POISONING
// max (the local js_max helper); the JS rounding semantics via the
// crate-wide js_round. Pins from probe b255_probe.js G1–G7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::get_signature_length;
use std::cell::RefCell;

fn run(lengths: &[f64], order: &RefCell<Vec<String>>) -> f64 {
    get_signature_length(lengths.len(), |idx| {
        order
            .borrow_mut()
            .push(format!("read:{idx}:{}", lengths[idx]));
        lengths[idx]
    })
}

/// The independent reference — the JS fold + rounding semantics.
fn ref_fold(lengths: &[f64]) -> f64 {
    let mut longest = 0.0_f64;
    for v in lengths {
        longest = if longest.is_nan() || v.is_nan() {
            f64::NAN
        } else {
            longest.max(*v)
        };
    }
    // JS Math.round: NaN → NaN; ±0 → itself; ±inf → itself; else ties
    // round toward +∞ (the color_compositing js_round mirror).
    if longest.is_nan() || longest == 0.0 || longest.is_infinite() {
        return longest;
    }
    let r = (longest + 0.5).floor();
    if r == 0.0 && longest < 0.0 {
        return -0.0;
    }
    r
}

#[test]
fn unit_fold_max_wins() {
    // G1: the fold — the longest length wins.
    let order = RefCell::new(Vec::<String>::new());
    let got = run(&[3.0, 7.2, 5.0], &order);
    assert_eq!(got, 7.0);
}

#[test]
fn unit_empty_node_list_zero() {
    // G2: the empty NodeList → round(0) = 0 (the seed survives).
    let order = RefCell::new(Vec::<String>::new());
    let got = run(&[], &order);
    assert_eq!(got, 0.0);
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_seed_clamps_negatives() {
    // G3: the seed 0 clamps the negative lengths.
    let order = RefCell::new(Vec::<String>::new());
    let got = run(&[-5.0, 2.0], &order);
    assert_eq!(got, 2.0);
}

#[test]
fn unit_all_negative_seed_survives() {
    // G3b: all-negative → the seed survives (round(0) = 0).
    let order = RefCell::new(Vec::<String>::new());
    let got = run(&[-5.0, -2.0], &order);
    assert_eq!(got, 0.0);
}

#[test]
fn unit_nan_poisons() {
    // G4: the NaN length poisons the result (the js_max semantics — the
    // Rust f64::max divergence modeled away).
    let order = RefCell::new(Vec::<String>::new());
    let got = run(&[3.0, f64::NAN, 5.0], &order);
    assert!(got.is_nan());
}

#[test]
fn unit_half_rounds_up() {
    // G5: the .5 rounds UP — the JS Math.round(2.5) = 3 semantics (the
    // Rust f64::round ties-away divergence modeled away).
    let order = RefCell::new(Vec::<String>::new());
    let got = run(&[2.5], &order);
    assert_eq!(got, 3.0);
}

#[test]
fn unit_read_order_node_list() {
    // G6: the reads run in NodeList order (the fold witness).
    let order = RefCell::new(Vec::<String>::new());
    run(&[4.0, 9.0], &order);
    assert_eq!(
        *order.borrow(),
        vec!["read:0:4".to_string(), "read:1:9".to_string()]
    );
}

#[test]
fn purity_1000_fold_matrix() {
    // Purity x1000: the fold + the rounding match the independent
    // reference over the spread — stable answers, no drift.
    for i in 0..1000 {
        let n = i % 5;
        let lengths: Vec<f64> = (0..n)
            .map(|j| match (i + j) % 7 {
                0 => f64::NAN,
                1 => -1.5,
                2 => 2.5,
                3 => 0.0,
                4 => 10.25,
                5 => 7.0,
                _ => 1.4,
            })
            .collect();
        let order = RefCell::new(Vec::<String>::new());
        let got = run(&lengths, &order);
        let want = ref_fold(&lengths);
        let same = (got.is_nan() && want.is_nan()) || got == want;
        assert!(same, "case {i}: lengths {lengths:?} got {got} want {want}");
    }
}

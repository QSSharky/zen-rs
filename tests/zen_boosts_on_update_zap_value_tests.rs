// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onUpdateZapValue()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:694` (Q0481 — size 12, SYNC): the
// counts-object insertion order («zap» first — the Object.entries witness);
// the focus optional-chain + nullish default port-side; the TWO templates
// VERBATIM; the count truthiness (0 → empty text + «false»); the
// «hideicon» literal VERBATIM. Pins from probe b256_probe.js V1–V7 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::on_update_zap_value;
use std::cell::RefCell;

fn run(zap: usize, focus: Option<usize>, order: &RefCell<Vec<String>>) {
    on_update_zap_value(
        zap,
        focus,
        |id| {
            order.borrow_mut().push(format!("get:{id}"));
            7
        },
        |box_handle, text| order.borrow_mut().push(format!("text:{box_handle}:{text}")),
        |button, attr, value| {
            order.borrow_mut().push(format!("hide:{attr}:{value}"));
        },
    );
}

#[test]
fn unit_insertion_order_zap_first() {
    // V1: the counts-object insertion order — «zap» FIRST.
    let order = RefCell::new(Vec::<String>::new());
    run(3, Some(5), &order);
    assert_eq!(order.borrow()[0], "get:zen-boost-zap");
    assert_eq!(order.borrow()[4], "get:zen-boost-focus");
}

#[test]
fn unit_focus_nullish_zero() {
    // V2: the focus optional-chain + nullish default — None → 0 (the empty
    // text + «false» legs).
    let order = RefCell::new(Vec::<String>::new());
    run(3, None, &order);
    assert_eq!(order.borrow()[6], "text:7:");
    assert_eq!(order.borrow()[7], "hide:hideicon:false");
}

#[test]
fn unit_zero_empty_text_false() {
    // V3: the count truthiness — 0 → the empty-string text + «false».
    let order = RefCell::new(Vec::<String>::new());
    run(0, Some(0), &order);
    assert_eq!(order.borrow()[2], "text:7:");
    assert_eq!(order.borrow()[3], "hide:hideicon:false");
}

#[test]
fn unit_value_template_verbatim() {
    // V4: the «zen-boost-${mode}-value» SECOND template VERBATIM.
    let order = RefCell::new(Vec::<String>::new());
    run(7, Some(2), &order);
    assert_eq!(order.borrow()[1], "get:zen-boost-zap-value");
    assert_eq!(order.borrow()[5], "get:zen-boost-focus-value");
}

#[test]
fn unit_hideicon_literal_and_coercion() {
    // V5: the «hideicon» literal VERBATIM + the number coerces via
    // textContent (7 → «7»).
    let order = RefCell::new(Vec::<String>::new());
    run(7, Some(2), &order);
    assert_eq!(order.borrow()[2], "text:7:7");
    assert_eq!(order.borrow()[3], "hide:hideicon:true");
}

#[test]
fn unit_four_leg_block_per_mode() {
    // V6: the 4-leg block per mode — 8 legs total.
    let order = RefCell::new(Vec::<String>::new());
    run(1, Some(1), &order);
    assert_eq!(order.borrow().len(), 8);
}

#[test]
fn purity_1000_counts_matrix() {
    // Purity x1000: the fold + the legs match the independent reference
    // over the spread — stable answers, no drift.
    for i in 0..1000 {
        let zap = i % 4;
        let focus = match i % 3 {
            0 => None,
            1 => Some(0),
            _ => Some(5),
        };
        let order = RefCell::new(Vec::<String>::new());
        run(zap, focus, &order);
        let fc = focus.unwrap_or(0);
        let legs = order.borrow();
        assert_eq!(legs[0], "get:zen-boost-zap", "case {i}");
        assert_eq!(
            legs[2],
            format!(
                "text:7:{}",
                if zap > 0 {
                    zap.to_string()
                } else {
                    String::new()
                }
            ),
            "case {i}"
        );
        assert_eq!(
            legs[6],
            format!(
                "text:7:{}",
                if fc > 0 {
                    fc.to_string()
                } else {
                    String::new()
                }
            ),
            "case {i}"
        );
        assert_eq!(
            legs[7],
            format!("hide:hideicon:{}", if fc > 0 { "true" } else { "false" }),
            "case {i}"
        );
    }
}

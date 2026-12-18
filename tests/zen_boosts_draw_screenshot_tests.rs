// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `drawScreenshot()` —
// `src/zen/boosts/ZenBoostShareDialog.mjs:194` (Q0427 — size 18, SYNC): the
// disjunctive presence guard (silent return); the cover-scale math with the
// JS NaN-POISONING max/min (the divergence from Rust f64::max/min modeled
// away); the view.x/view.y clamp port-side; the WRITTEN translations
// returned (written-state convention); clearRect-before-drawImage order.
// Pins from probe b253_probe.js D1–D11 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::draw_screenshot;
use std::cell::RefCell;

const CW: f64 = 200.0;
const CH: f64 = 100.0;
const SW: f64 = 100.0;
const SH: f64 = 50.0;

/// The TEST-SIDE reference — the JS max/min with NaN poisoning.
fn js_max(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}
fn js_min(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.min(b)
    }
}

fn draw(
    canvas: bool,
    snapshot: bool,
    sw: f64,
    sh: f64,
    view: (f64, f64, f64),
    order: &RefCell<Vec<String>>,
) -> Option<(f64, f64)> {
    draw_screenshot(
        canvas,
        snapshot,
        CW,
        CH,
        sw,
        sh,
        view.0,
        view.1,
        view.2,
        |a, b, c, d| {
            order
                .borrow_mut()
                .push(format!("clearRect:{a}:{b}:{c}:{d}"))
        },
        |x, y, w, h| {
            order
                .borrow_mut()
                .push(format!("drawImage:{x}:{y}:{w}:{h}"))
        },
    )
}

#[test]
fn unit_canvas_missing_silent() {
    // D1: the missing canvas → the guard → SILENT (no legs, None return).
    let order = RefCell::new(Vec::<String>::new());
    let got = draw(false, true, SW, SH, (0.0, 0.0, 1.0), &order);
    assert!(got.is_none());
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_snapshot_missing_silent() {
    // D2: the missing snapshot → the SAME guard (the disjunctive pair).
    let order = RefCell::new(Vec::<String>::new());
    let got = draw(true, false, SW, SH, (0.0, 0.0, 1.0), &order);
    assert!(got.is_none());
    assert!(order.borrow().is_empty());
}

#[test]
fn unit_cover_max_ratio_zoom_one() {
    // D3: cover = max(200/100, 100/50) = 2; at zoom 1 the snapshot covers
    // the canvas exactly (200×100) — the offset 0 stays 0.
    let order = RefCell::new(Vec::<String>::new());
    let got = draw(true, true, SW, SH, (0.0, 0.0, 1.0), &order);
    assert_eq!(got, Some((0.0, 0.0)));
    assert_eq!(
        *order.borrow(),
        vec!["clearRect:0:0:200:100", "drawImage:0:0:200:100"]
    );
}

#[test]
fn unit_zoom_two_inside_offset_kept() {
    // D4: zoom 2 → width 400/height 200; the offset -50/-25 is INSIDE the
    // edges (canvas.width - width = -200 < -50 < 0) → kept as-is.
    let order = RefCell::new(Vec::<String>::new());
    let got = draw(true, true, SW, SH, (-50.0, -25.0, 2.0), &order);
    assert_eq!(got, Some((-50.0, -25.0)));
    assert_eq!(order.borrow().last().unwrap(), "drawImage:-50:-25:400:200");
}

#[test]
fn unit_offset_past_edge_clamped_to_zero() {
    // D5: the offset +10 (past the right edge — the allowed range ends at
    // canvas.width - width = 0) → clamped to 0.
    let order = RefCell::new(Vec::<String>::new());
    let got = draw(true, true, SW, SH, (10.0, 0.0, 1.0), &order);
    assert_eq!(got, Some((0.0, 0.0)));
}

#[test]
fn unit_far_negative_offset_clamped_to_edge() {
    // D5b: the offset -300 (far past the left edge — the range starts at
    // canvas.width - width = 0) → clamped to 0.
    let order = RefCell::new(Vec::<String>::new());
    let got = draw(true, true, SW, SH, (-300.0, 0.0, 1.0), &order);
    assert_eq!(got, Some((0.0, 0.0)));
}

#[test]
fn unit_both_axes_clamp_independently() {
    // D6: the x and y clamps run independently (each axis against its own
    // canvas dimension).
    let order = RefCell::new(Vec::<String>::new());
    let got = draw(true, true, SW, SH, (-150.0, -400.0, 1.0), &order);
    assert_eq!(got, Some((0.0, 0.0)));
}

#[test]
fn unit_larger_snapshot_cover_below_one() {
    // D7: the snapshot LARGER than the canvas → cover < 1 (the drawn size
    // matches the canvas at zoom 1).
    let order = RefCell::new(Vec::<String>::new());
    let got = draw(true, true, 400.0, 200.0, (-100.0, -100.0, 1.0), &order);
    assert_eq!(got, Some((0.0, 0.0)));
    assert_eq!(order.borrow().last().unwrap(), "drawImage:0:0:200:100");
}

#[test]
fn unit_clear_rect_before_draw_image() {
    // D8: the clearRect leg runs BEFORE the drawImage leg (the order).
    let order = RefCell::new(Vec::<String>::new());
    draw(true, true, SW, SH, (0.0, 0.0, 1.0), &order);
    assert!(order.borrow()[0].starts_with("clearRect"));
    assert!(order.borrow()[1].starts_with("drawImage"));
}

#[test]
fn unit_nan_poisoning_max_min() {
    // D9: the JS Math.max/min NaN poisoning — the 0/0 → NaN chain flows
    // through the clamp (Rust f64::max would return the OTHER operand —
    // the divergence is modeled away and pinned here).
    let order = RefCell::new(Vec::<String>::new());
    // zero snapshot width with zero canvas width → 0/0 = NaN → cover NaN.
    let got = draw_screenshot(
        true,
        true,
        0.0,
        CH,
        0.0,
        SH,
        0.0,
        0.0,
        1.0,
        |_, _, _, _| order.borrow_mut().push("clear".to_string()),
        |_, _, _, _| order.borrow_mut().push("draw".to_string()),
    );
    let (x, y) = got.expect("the guard passed");
    assert!(x.is_nan(), "x is NaN (0×∞ chain)");
    assert!(y.is_nan(), "y is NaN (0×∞ chain)");
    // the legs still run (the JS does not guard the NaN).
    assert_eq!(order.borrow().len(), 2);
}

#[test]
fn unit_zero_snapshot_width_nan_chain() {
    // D10: the zero snapshot width → cover = max(∞, 2) = ∞ → width =
    // 0×∞ = NaN → the clamp yields NaN (the written pair is NaN).
    let order = RefCell::new(Vec::<String>::new());
    let got = draw(true, true, 0.0, SH, (0.0, 0.0, 1.0), &order);
    let (x, _) = got.expect("the guard passed");
    assert!(x.is_nan(), "x is NaN");
}

#[test]
fn purity_1000_clamp_matrix() {
    // Purity x1000: the clamp + the draw geometry match the independent
    // reference (the JS max/min model) over the spread — stable answers,
    // no drift.
    for i in 0..1000 {
        let zoom = [0.5, 1.0, 2.0, 4.0][i % 4];
        let vx = [-300.0, -100.0, 0.0, 10.0][i % 4];
        let order = RefCell::new(Vec::<String>::new());
        let got = draw(true, true, SW, SH, (vx, vx, zoom), &order);
        let (x, y) = got.expect("the guard passed");
        let cover = js_max(CW / SW, CH / SH);
        let w = SW * cover * zoom;
        let h = SH * cover * zoom;
        let ex = js_min(0.0, js_max(CW - w, vx));
        let ey = js_min(0.0, js_max(CH - h, vx));
        let eq = |a: f64, b: f64| (a.is_nan() && b.is_nan()) || a == b;
        assert!(eq(x, ex), "case {i}");
        assert!(eq(y, ey), "case {i}");
        assert_eq!(
            order.borrow().last().unwrap().as_str(),
            format!("drawImage:{ex}:{ey}:{w}:{h}"),
            "case {i}"
        );
    }
}

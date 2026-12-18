// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `update_all_visuals` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1759` (Q0521 — size 68, SYNC,
// dom-flag — CLOSES the §9 seam row load_boost ← updateAllVisuals:
// the DONE callers on_load_boost_click + reset_boost wait on it;
// ALL TEN visual callees DONE — Q0462/Q0476/Q0481/Q0493/Q0495/
// Q0501/Q0502/Q0503/Q0504/Q0508 — ZERO new seams). Pins from probe
// b285_probe.js H1-H13 (Node v24 host-language reimplementation;
// NOT original-code runs). The CHAIN-WITNESS test wires the REAL
// update_dot (Q0493) + update_circle_radius (Q0495, B280 DONE)
// into the CONSECUTIVE seams (the B281 D6 pattern) + the REAL
// get_empty_boost_entry (Q0536) into the defaults seam. Citation:
// ZenBoostsEditor.mjs:1759 — the queue row Q0521 (exact line, no
// ranges).
use std::cell::RefCell;

use rewritten_rust::zen::boosts::editor_ops::{
    update_all_visuals, update_circle_radius, update_dot,
};
use rewritten_rust::zen::boosts::manager_ops::get_empty_boost_entry;

/// The host-extract scalars (the ConvData mirror — the happy-path
/// defaults; the tests override via the `data` helper).
struct ConvData {
    custom_css: String,
    boost_name: String,
    size_override: f64,
    dot_x: f64,
    dot_y: f64,
    dot_sec_x: f64,
    dot_sec_y: f64,
}

fn data(over: impl FnOnce(&mut ConvData)) -> ConvData {
    let mut d = ConvData {
        custom_css: "color: red".to_string(),
        boost_name: "My Boost".to_string(),
        size_override: 1.25,
        dot_x: 0.5,
        dot_y: 0.5,
        dot_sec_x: 0.25,
        dot_sec_y: 0.75,
    };
    over(&mut d);
    d
}

/// The run — the logging harness (the handles: dot=101, dot_sec=
/// 202, gradient=303, name-el=404 — the B281 convention; the rect
/// 4-tuple (10.0, 20.0, w, h) — the NON-ZERO left/top PROVE they
/// are unused by this port — the B281 contrast).
fn run_conv(
    log: &RefCell<Vec<String>>,
    d: &ConvData,
    editor_text: &str,
    rect_wh: (f64, f64),
) -> (f64, f64, f64) {
    update_all_visuals(
        &d.custom_css,
        &d.boost_name,
        d.size_override,
        d.dot_x,
        d.dot_y,
        d.dot_sec_x,
        d.dot_sec_y,
        // The REAL Q0536 port (the defaults provider — the seam
        // CALL pinned; the value feeds the typed-no-op loops).
        || {
            log.borrow_mut().push("defaults".to_string());
            get_empty_boost_entry()
        },
        || {
            log.borrow_mut().push("editor-get".to_string());
            editor_text.to_string()
        },
        |css| log.borrow_mut().push(format!("editor-set:{css}")),
        |id| {
            log.borrow_mut().push(format!("get-el:{id}"));
            404
        },
        |_el, text| log.borrow_mut().push(format!("text-content:{text}")),
        || {
            log.borrow_mut().push("query-dot-primary".to_string());
            101
        },
        || {
            log.borrow_mut().push("query-dot-secondary".to_string());
            202
        },
        || {
            log.borrow_mut().push("query-gradient".to_string());
            303
        },
        |el| {
            log.borrow_mut().push(format!("rect-for:{el}"));
            (10.0, 20.0, rect_wh.0, rect_wh.1)
        },
        |el, prop, value| {
            log.borrow_mut()
                .push(format!("set-prop:{el}:{prop}:{value}"));
        },
        || log.borrow_mut().push("update-font-button".to_string()),
        || log.borrow_mut().push("update-case-button".to_string()),
        || log.borrow_mut().push("update-size-button".to_string()),
        || {
            log.borrow_mut()
                .push("update-color-control-slider".to_string())
        },
        || log.borrow_mut().push("update-button-toggle".to_string()),
        || log.borrow_mut().push("update-dot".to_string()),
        || log.borrow_mut().push("update-circle-radius".to_string()),
        || log.borrow_mut().push("on-update-zap-value".to_string()),
        || log.borrow_mut().push("on-update-zap-button".to_string()),
        || log.borrow_mut().push("on-update-code-button".to_string()),
    )
}

// H1 happy: the FULL 22-leg sequence (no editor-set — the texts
// EQUAL) + the written triple rides (no guard/normalize fire).
#[test]
fn conv_happy_full_legs() {
    let log = RefCell::new(Vec::<String>::new());
    let ret = run_conv(&log, &data(|_| {}), "color: red", (800.0, 600.0));
    assert_eq!(
        *log.borrow(),
        vec![
            "defaults",
            "editor-get",
            "get-el:zen-boost-name-text",
            "text-content:My Boost",
            "query-dot-primary",
            "query-dot-secondary",
            "query-gradient",
            "rect-for:303",
            "set-prop:101:left:400px",
            "set-prop:101:top:300px",
            "set-prop:202:left:200px",
            "set-prop:202:top:450px",
            "update-font-button",
            "update-case-button",
            "update-size-button",
            "update-color-control-slider",
            "update-button-toggle",
            "update-dot",
            "update-circle-radius",
            "on-update-zap-value",
            "on-update-zap-button",
            "on-update-code-button",
        ],
        "the FULL 22-leg sequence"
    );
    assert_eq!(ret, (1.25, 0.5, 0.5), "the written triple rides");
}

// H2 editor sync: DIFFERENT → the set leg fires with the css;
// EQUAL → NO set; EMPTY css + EMPTY editor text → NO set (the ""
// rides — the `|| ""` absorbtion).
#[test]
fn conv_editor_text_sync() {
    let log = RefCell::new(Vec::<String>::new());
    run_conv(&log, &data(|_| {}), "OLD TEXT", (800.0, 600.0));
    assert_eq!(log.borrow()[1], "editor-get");
    assert_eq!(log.borrow()[2], "editor-set:color: red");
    let log2 = RefCell::new(Vec::<String>::new());
    run_conv(&log2, &data(|_| {}), "color: red", (800.0, 600.0));
    assert!(
        !log2.borrow().iter().any(|l| l.starts_with("editor-set:")),
        "EQUAL texts → NO set leg"
    );
    let log3 = RefCell::new(Vec::<String>::new());
    run_conv(
        &log3,
        &data(|d| d.custom_css = String::new()),
        "",
        (800.0, 600.0),
    );
    assert!(
        !log3.borrow().iter().any(|l| l.starts_with("editor-set:")),
        "EMPTY css + EMPTY text → NO set"
    );
}

// H3 sizeOverride falsy guard: 0 / -0 / NaN → 1; Infinity TRUTHY
// → rides; 1.25 / 0.5 → ride.
#[test]
fn conv_size_override_guard() {
    let g = |size: f64| {
        let log = RefCell::new(Vec::<String>::new());
        run_conv(
            &log,
            &data(move |d| d.size_override = size),
            "color: red",
            (800.0, 600.0),
        )
        .0
    };
    assert_eq!(g(0.0), 1.0, "0 falsy → 1");
    assert_eq!(g(-0.0), 1.0, "-0 falsy → 1 (-0.0 == 0.0)");
    assert_eq!(g(f64::NAN), 1.0, "NaN falsy → 1");
    assert_eq!(g(f64::INFINITY), f64::INFINITY, "Inf TRUTHY → rides");
    assert_eq!(g(1.25), 1.25, "kept");
    assert_eq!(g(0.5), 0.5, "kept");
}

// H4 normalization: STRICT bounds — x OUT → BOTH axes divide
// (x/=w, y/=h); x==1 / y==1 boundary → NO; negative → YES; y OUT
// alone → BOTH divide.
#[test]
fn conv_dot_normalization() {
    let log = RefCell::new(Vec::<String>::new());
    let ret = run_conv(&log, &data(|d| d.dot_x = 2.0), "color: red", (800.0, 600.0));
    assert_eq!(ret, (1.25, 2.0 / 800.0, 0.5 / 600.0));
    assert_eq!(
        log.borrow()[8],
        "set-prop:101:left:2px",
        "the round-trip (2/800)*800 = 2"
    );
    let ret = run_conv(
        &RefCell::new(Vec::new()),
        &data(|d| {
            d.dot_x = 1.0;
            d.dot_y = 1.0;
        }),
        "color: red",
        (800.0, 600.0),
    );
    assert_eq!(ret, (1.25, 1.0, 1.0), "the boundary → NO normalize");
    let ret = run_conv(
        &RefCell::new(Vec::new()),
        &data(|d| d.dot_x = -0.1),
        "color: red",
        (800.0, 600.0),
    );
    assert_eq!(ret, (1.25, -0.1 / 800.0, 0.5 / 600.0));
    let ret = run_conv(
        &RefCell::new(Vec::new()),
        &data(|d| d.dot_y = 2.0),
        "color: red",
        (800.0, 600.0),
    );
    assert_eq!(ret, (1.25, 0.5 / 800.0, 2.0 / 600.0), "y alone → BOTH");
}

// H4-NaN: the NaN x ALONE → all four comparisons FALSE → NO
// normalize (NaN + y ride); NaN x + y OUT → the y-leg triggers →
// both divide (NaN/w = NaN).
#[test]
fn conv_nan_ride() {
    let log = RefCell::new(Vec::<String>::new());
    let ret = run_conv(
        &log,
        &data(|d| d.dot_x = f64::NAN),
        "color: red",
        (800.0, 600.0),
    );
    assert!(ret.1.is_nan(), "the NaN x rides");
    assert_eq!(ret.2, 0.5);
    assert_eq!(log.borrow()[8], "set-prop:101:left:NaNpx", "NaN*w = NaN");
    let ret = run_conv(
        &RefCell::new(Vec::new()),
        &data(|d| {
            d.dot_x = f64::NAN;
            d.dot_y = 2.0;
        }),
        "color: red",
        (800.0, 600.0),
    );
    assert!(ret.1.is_nan(), "NaN/w = NaN");
    assert_eq!(ret.2, 2.0 / 600.0);
}

// H5 zero-dimension: w=0 + x out → x/0 = Inf → Inf*0 = NaN →
// "NaNpx" BOTH axes; the secondary pos NOT normalized → 2*0 = 0 →
// "0px" (the f64 === the JS IEEE).
#[test]
fn conv_zero_rect_nan_px() {
    let log = RefCell::new(Vec::<String>::new());
    run_conv(
        &log,
        &data(|d| {
            d.dot_x = 2.0;
            d.dot_sec_x = 2.0;
            d.dot_sec_y = 2.0;
        }),
        "color: red",
        (0.0, 0.0),
    );
    let legs = log.borrow();
    assert_eq!(
        legs[8], "set-prop:101:left:NaNpx",
        "2/0 = Inf → Inf*0 = NaN"
    );
    assert_eq!(legs[9], "set-prop:101:top:NaNpx");
    assert_eq!(legs[10], "set-prop:202:left:0px", "secondary — 2*0 = 0");
    assert_eq!(legs[11], "set-prop:202:top:0px");
}

// H6 px formats: the fraction (1/3)*3 = 1 → "1px"; the zeros →
// "0px"; 0.1*800 = 80 (the IEEE round) → "80px" (the Rust Display
// === the JS number-to-string — the B280 D5 precedent).
#[test]
fn conv_px_formats() {
    let log = RefCell::new(Vec::<String>::new());
    run_conv(
        &log,
        &data(|d| d.dot_x = 1.0 / 3.0),
        "color: red",
        (3.0, 3.0),
    );
    assert_eq!(log.borrow()[8], "set-prop:101:left:1px");
    let log2 = RefCell::new(Vec::<String>::new());
    run_conv(
        &log2,
        &data(|d| {
            d.dot_x = 0.0;
            d.dot_y = 0.0;
        }),
        "color: red",
        (800.0, 600.0),
    );
    assert_eq!(log2.borrow()[8], "set-prop:101:left:0px");
    assert_eq!(log2.borrow()[9], "set-prop:101:top:0px");
    let log3 = RefCell::new(Vec::<String>::new());
    run_conv(
        &log3,
        &data(|d| d.dot_x = 0.1),
        "color: red",
        (800.0, 600.0),
    );
    assert_eq!(log3.borrow()[8], "set-prop:101:left:80px");
}

// H12 the SECONDARY pos NOT normalized: dotSecX=2 / dotSecY=-3 →
// the MULTIPLY-BACK does not apply (no division — the primary
// dotPos ONLY).
#[test]
fn conv_secondary_not_normalized() {
    let log = RefCell::new(Vec::<String>::new());
    run_conv(
        &log,
        &data(|d| {
            d.dot_sec_x = 2.0;
            d.dot_sec_y = -3.0;
        }),
        "color: red",
        (800.0, 600.0),
    );
    let legs = log.borrow();
    assert_eq!(
        legs[10], "set-prop:202:left:1600px",
        "2*800 — NO division (primary-only normalize)"
    );
    assert_eq!(legs[11], "set-prop:202:top:-1800px");
}

// H10 written-state: the no-fire ride; the guard fire; the
// normalize fire (the B251/B281/B282 convention — the triple).
#[test]
fn conv_written_state() {
    let ret = run_conv(
        &RefCell::new(Vec::new()),
        &data(|_| {}),
        "color: red",
        (800.0, 600.0),
    );
    assert_eq!(ret, (1.25, 0.5, 0.5), "no fire → ride");
    let ret = run_conv(
        &RefCell::new(Vec::new()),
        &data(|d| d.size_override = 0.0),
        "color: red",
        (800.0, 600.0),
    );
    assert_eq!(ret, (1.0, 0.5, 0.5), "guard fire");
    let ret = run_conv(
        &RefCell::new(Vec::new()),
        &data(|d| {
            d.dot_x = 5.0;
            d.dot_y = -1.0;
        }),
        "color: red",
        (100.0, 100.0),
    );
    assert_eq!(ret, (1.25, 5.0 / 100.0, -1.0 / 100.0), "normalize fire");
}

// H11 the defaults seam: called EXACTLY ONCE per run (the verbatim
// sequence leg — the value feeds the typed-no-op loops).
#[test]
fn conv_defaults_call_count() {
    let log = RefCell::new(Vec::<String>::new());
    run_conv(&log, &data(|_| {}), "color: red", (800.0, 600.0));
    assert_eq!(
        log.borrow().iter().filter(|l| *l == "defaults").count(),
        1,
        "the seam CALL exactly once"
    );
}

// H13 purity: identical input twice → identical legs + return;
// ×1000 runs (the convention).
#[test]
fn conv_purity_1000_calls() {
    let d = data(|d| {
        d.dot_x = 2.0;
        d.size_override = 0.0;
    });
    let log1 = RefCell::new(Vec::<String>::new());
    let out1 = run_conv(&log1, &d, "x", (800.0, 600.0));
    let legs1 = log1.borrow().clone();
    for _ in 0..1000 {
        let log = RefCell::new(Vec::<String>::new());
        assert_eq!(
            run_conv(&log, &d, "x", (800.0, 600.0)),
            out1,
            "purity violated"
        );
        assert_eq!(*log.borrow(), legs1, "legs violated");
    }
}

// CHAIN-WITNESS (the B275-B281 D6 pattern — the picker-dot family):
// the REAL update_dot (Q0493) + the REAL update_circle_radius
// (Q0495, B280 DONE) wired into the CONSECUTIVE seams — the real
// ports' legs ride INSIDE the follow-up sequence (2 dot legs + 7
// circle legs between the update-button-toggle leg and the
// on-update-zap-value leg — the source order preserved). Geometry:
// the B281 circle rect (100,100,200,200) — cx = width/2 = 100, cy
// = height/2 = 100 (the B280 C4 QUIRK: NO rect.left), radius=75.
#[test]
fn chain_witness_real_dot_and_circle() {
    let log = RefCell::new(Vec::<String>::new());
    let _ret = update_all_visuals(
        "color: red",
        "My Boost",
        1.25,
        0.5,
        0.5,
        0.25,
        0.75,
        || {
            log.borrow_mut().push("defaults".to_string());
            get_empty_boost_entry()
        },
        || {
            log.borrow_mut().push("editor-get".to_string());
            "color: red".to_string()
        },
        |css| log.borrow_mut().push(format!("editor-set:{css}")),
        |id| {
            log.borrow_mut().push(format!("get-el:{id}"));
            404
        },
        |_el, text| log.borrow_mut().push(format!("text-content:{text}")),
        || {
            log.borrow_mut().push("query-dot-primary".to_string());
            101
        },
        || {
            log.borrow_mut().push("query-dot-secondary".to_string());
            202
        },
        || {
            log.borrow_mut().push("query-gradient".to_string());
            303
        },
        |el| {
            log.borrow_mut().push(format!("rect-for:{el}"));
            (10.0, 20.0, 800.0, 600.0)
        },
        |el, prop, value| {
            log.borrow_mut()
                .push(format!("set-prop:{el}:{prop}:{value}"));
        },
        || log.borrow_mut().push("update-font-button".to_string()),
        || log.borrow_mut().push("update-case-button".to_string()),
        || log.borrow_mut().push("update-size-button".to_string()),
        || {
            log.borrow_mut()
                .push("update-color-control-slider".to_string())
        },
        || log.borrow_mut().push("update-button-toggle".to_string()),
        // The REAL Q0493 port via the seam.
        || {
            log.borrow_mut().push("update-dot".to_string());
            update_dot(0.5, 90.0, Some(0.0), 101, 202, |el, prop, value| {
                log.borrow_mut()
                    .push(format!("dot-set-prop:{el}:{prop}:{value}"));
            });
        },
        // The REAL Q0495 port via the seam (the B281 wiring).
        || {
            log.borrow_mut().push("update-circle-radius".to_string());
            update_circle_radius(
                0.5,
                90.0,
                Some(90.0),
                || {
                    log.borrow_mut().push("circle-query-gradient".to_string());
                    101
                },
                |el| {
                    log.borrow_mut().push(format!("circle-rect-for:{el}"));
                    (100.0, 100.0, 200.0, 200.0)
                },
                || {
                    log.borrow_mut().push("circle-query-circle".to_string());
                    202
                },
                |el, attr, value| {
                    log.borrow_mut()
                        .push(format!("circle-set-attr:{el}:{attr}:{value}"));
                },
                |el, prop, value| {
                    log.borrow_mut()
                        .push(format!("circle-set-prop:{el}:{prop}:{value}"));
                },
                |cx, cy, r, c1, c2| {
                    log.borrow_mut()
                        .push(format!("circle-arc-fill:{cx}:{cy}:{r}:{c1}:{c2}"));
                },
            );
        },
        || log.borrow_mut().push("on-update-zap-value".to_string()),
        || log.borrow_mut().push("on-update-zap-button".to_string()),
        || log.borrow_mut().push("on-update-code-button".to_string()),
    );
    let legs = log.borrow();
    assert_eq!(
        legs.len(),
        31,
        "the FULL leg count (22 outer + 2 dot + 7 circle)"
    );
    assert_eq!(
        &legs[17..28],
        &[
            "update-dot",
            "dot-set-prop:101:--zen-theme-picker-dot-color:hsl(90deg, 50%, 55%)",
            "dot-set-prop:202:--zen-theme-picker-dot-color:hsl(90deg, 50%, 20%)",
            "update-circle-radius",
            "circle-query-gradient",
            "circle-rect-for:101",
            "circle-query-circle",
            "circle-set-attr:202:animated:false",
            "circle-set-prop:202:width:75px",
            "circle-set-prop:202:height:75px",
            "circle-arc-fill:100:100:75:hsl(90deg, 50%, 55%):hsl(180deg, 50%, 20%)",
        ],
        "the TWO REAL ports' legs ride CONSECUTIVELY (the source order preserved)"
    );
    assert_eq!(
        &legs[28..31],
        &[
            "on-update-zap-value",
            "on-update-zap-button",
            "on-update-code-button"
        ],
        "the trailing zap/code legs"
    );
}

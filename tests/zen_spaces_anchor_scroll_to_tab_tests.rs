// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#anchorScrollToTab(button)` —
// `src/zen/spaces/ZenSpace.mjs:573` (Q2553): the pill anchoring
// (bounds FIRST, then scrollClientRect, then the TWO CSS custom-
// property writes; B084 js_round ties toward +∞; js_px renders
// negative zero as `0px`). Pins from probe b129_probe.js P2/P4/
// P5/P6 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::anchor_scroll_to_tab;

/// Run the port with the given rects; returns the written pairs.
fn run(space: (f64, f64), port: (f64, f64), rec: &std::cell::RefCell<Vec<String>>) {
    anchor_scroll_to_tab(
        5, // button handle
        move || {
            rec.borrow_mut().push("getBounds".to_string());
            space
        },
        move || {
            rec.borrow_mut().push("getClientRect".to_string());
            port
        },
        |button, name, value| {
            rec.borrow_mut()
                .push(format!("setProperty:{button}:{name}:{value}"));
        },
    );
}

#[test]
fn unit_sequence_pinned() {
    // P2a: getBounds FIRST, then getClientRect, then the TWO
    // writes — the fixed order.
    let rec = std::cell::RefCell::new(Vec::new());
    run((100.0, 900.0), (150.0, 800.0), &rec);
    assert_eq!(
        *rec.borrow(),
        vec![
            "getBounds",
            "getClientRect",
            "setProperty:5:--zen-scroll-to-tab-top:50px",
            "setProperty:5:--zen-scroll-to-tab-bottom:100px",
        ]
    );
}

#[test]
fn unit_literals_verbatim() {
    // P2b: VERBATIM "--zen-scroll-to-tab-top" / "-bottom".
    let rec = std::cell::RefCell::new(Vec::new());
    run((0.0, 10.0), (1.0, 2.0), &rec);
    let rec = rec.borrow();
    assert!(rec[2].contains("--zen-scroll-to-tab-top:"));
    assert!(rec[3].contains("--zen-scroll-to-tab-bottom:"));
}

#[test]
fn unit_arithmetic_pinned() {
    // P2c/P2g: top = port.top - space.top; bottom = space.bottom
    // - port.bottom — negative differences render with the sign.
    let rec = std::cell::RefCell::new(Vec::new());
    run((100.0, 5.0), (30.0, 20.0), &rec);
    // top = 30-100 = -70; bottom = 5-20 = -15
    assert!(rec.borrow()[2].ends_with("-70px"));
    assert!(rec.borrow()[3].ends_with("-15px"));
}

#[test]
fn unit_ties_toward_plus_infinity() {
    // P2d QUIRK: Math.round ties toward +∞ — 2.5 → 3, -2.5 → -2
    // (NOT -3; Rust f64::round diverges).
    let rec = std::cell::RefCell::new(Vec::new());
    run((0.0, 0.0), (2.5, 0.0), &rec);
    // top = 2.5-0 = 2.5 → 3
    assert!(rec.borrow()[2].ends_with("3px"));
    let rec2 = std::cell::RefCell::new(Vec::new());
    run((0.0, 0.0), (-2.5, 0.0), &rec2);
    // top = -2.5 → -2
    assert!(rec2.borrow()[2].ends_with("-2px"));
}

#[test]
fn unit_negative_zero_renders_zero() {
    // P2e/P2f QUIRK: a difference in [-0.5, 0) rounds to -0 and
    // String(-0) = "0" → "0px" (Rust format!(-0.0) = "-0" would
    // DIVERGE).
    let rec = std::cell::RefCell::new(Vec::new());
    run((0.0, 0.0), (-0.4, 0.0), &rec);
    assert!(rec.borrow()[2].ends_with("0px"));
    assert!(!rec.borrow()[2].ends_with("-0px"));
    let rec2 = std::cell::RefCell::new(Vec::new());
    run((0.0, 0.0), (-0.5, 0.0), &rec2);
    // Math.round(-0.5) = -0 → "0px"
    assert!(rec2.borrow()[2].ends_with("0px"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference: the JS round (ties toward +∞) and
    // the String() template rendering, re-implemented here.
    let reference = |space: (f64, f64), port: (f64, f64)| -> Vec<String> {
        let js_round = |x: f64| -> f64 {
            if x.is_nan() || x.is_infinite() || x == 0.0 {
                return x;
            }
            (x + 0.5).floor()
        };
        let render = |x: f64| -> String {
            if x.is_nan() {
                return "NaNpx".to_string();
            }
            if x.is_infinite() {
                return if x > 0.0 {
                    "Infinitypx".to_string()
                } else {
                    "-Infinitypx".to_string()
                };
            }
            if x == 0.0 {
                return "0px".to_string();
            }
            format!("{x}px")
        };
        vec![
            render(js_round(port.0 - space.0)),
            render(js_round(space.1 - port.1)),
        ]
    };
    let cases = [
        ((100.0, 900.0), (150.0, 800.0)),
        ((0.0, 0.0), (2.5, -2.5)),
        ((0.0, 0.0), (-0.4, -0.5)),
        ((100.0, 5.0), (30.0, 20.0)),
    ];
    for (space, port) in cases {
        let rec = std::cell::RefCell::new(Vec::new());
        run(space, port, &rec);
        let got: Vec<String> = rec
            .borrow()
            .iter()
            .filter(|e| e.starts_with("setProperty"))
            .map(|e| e.rsplit(':').next().unwrap_or("").to_string())
            .collect();
        assert_eq!(got, reference(space, port), "space={space:?} port={port:?}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record.
    for i in 0..1000 {
        let rec = std::cell::RefCell::new(Vec::new());
        run((100.0, 900.0), (150.0, 800.0), &rec);
        assert_eq!(rec.borrow().len(), 4, "i={i}");
        assert!(rec.borrow()[2].ends_with("50px"), "i={i}");
        assert!(rec.borrow()[3].ends_with("100px"), "i={i}");
    }
}

#[test]
fn security_rects_are_data() {
    // P6: the rects are host data — the port only subtracts and
    // renders; no interpretation surface.
    let rec = std::cell::RefCell::new(Vec::new());
    run((0.0, f64::MAX), (f64::MIN, 0.0), &rec);
    for entry in rec.borrow().iter() {
        assert!(!entry.contains('<'), "{entry}");
        assert!(!entry.contains(';'), "{entry}");
    }
}

#[test]
fn family_link_b084_js_round() {
    // P4b: the rounding IS the shared B084 js_round — pinned by
    // the tie behaviour matching the B084 probe pins (2.5 → 3,
    // -2.5 → -2, -0.4 → -0 rendered "0px"). The consumer is
    // #showScrollToTab (Q2552, NS row).
    let rec = std::cell::RefCell::new(Vec::new());
    run((0.0, 0.0), (2.5, -2.5), &rec);
    assert!(rec.borrow()[2].ends_with("3px"));
    let rec2 = std::cell::RefCell::new(Vec::new());
    run((0.0, 0.0), (0.0, -0.4), &rec2);
    // bottom = 0 - (-0.4) = 0.4 → 0 → "0px"
    assert!(rec2.borrow()[3].ends_with("0px"));
}

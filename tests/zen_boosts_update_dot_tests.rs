// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateDot()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:1015` (Q0493 — size 20, SYNC):
// the TWO setProperty legs (primary FIRST) with the CSS literal
// «--zen-theme-picker-dot-color» VERBATIM ×2 + the TWO hsl templates
// PORT-SIDE (lightness 55%/20%; the delta on the ANGLE only); the
// `?? 0` NULLISH default PORT-SIDE; the dot handles ride as
// PARAMETERS (the init_color_picker B256 query-selector host-side
// precedent). The f64 Display == the JS number-to-string for finite
// values (probe D5 pins the exact IEEE products/sums); NaN flows as
// «NaN» (reachable: radius=0 → 0/0 — probe D6). Pins from probe
// b261_probe.js D1–D7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::update_dot;
use std::cell::RefCell;

const DOT_P: u64 = 11;
const DOT_S: u64 = 22;
const CSS_PROP: &str = "--zen-theme-picker-dot-color";

fn run(distance: f64, angle: f64, delta: Option<f64>, log: &RefCell<Vec<String>>) {
    update_dot(
        distance,
        angle,
        delta,
        DOT_P,
        DOT_S,
        |handle, name, value| {
            let tag = if handle == DOT_P { "dotP" } else { "dotS" };
            log.borrow_mut().push(format!("prop:{tag}:{name}:{value}"))
        },
    );
}

#[test]
fn unit_set_property_order() {
    // D1: primary FIRST (:1026), secondary SECOND (:1030).
    let log = RefCell::new(Vec::<String>::new());
    run(0.5, 90.0, Some(0.0), &log);
    let legs = log.borrow();
    assert!(legs[0].starts_with("prop:dotP:"));
    assert!(legs[1].starts_with("prop:dotS:"));
    assert_eq!(legs.len(), 2);
}

#[test]
fn unit_css_literal_and_full_templates() {
    // D2: the CSS literal VERBATIM ×2 + the FULL templates — lightness
    // 55% (primary) vs 20% (secondary); distance 1 → 100%.
    let log = RefCell::new(Vec::<String>::new());
    run(1.0, 0.0, Some(0.0), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            format!("prop:dotP:{CSS_PROP}:hsl(0deg, 100%, 55%)"),
            format!("prop:dotS:{CSS_PROP}:hsl(0deg, 100%, 20%)"),
        ]
    );
}

#[test]
fn unit_lightness_and_delta_angle() {
    // D3: the delta rides on the ANGLE only (30 + 120 = 150); the
    // distance is NEVER delta'd (both 25%); lightness 55/20.
    let log = RefCell::new(Vec::<String>::new());
    run(0.25, 30.0, Some(120.0), &log);
    assert_eq!(
        *log.borrow(),
        vec![
            format!("prop:dotP:{CSS_PROP}:hsl(30deg, 25%, 55%)"),
            format!("prop:dotS:{CSS_PROP}:hsl(150deg, 25%, 20%)"),
        ]
    );
}

#[test]
fn unit_nullish_default_zero() {
    // D4: the ?? 0 default — None (undefined/null/absent) → +0; the
    // defined value rides through.
    let log = RefCell::new(Vec::<String>::new());
    run(0.0, 0.0, None, &log);
    assert_eq!(
        log.borrow()[1],
        format!("prop:dotS:{CSS_PROP}:hsl(0deg, 0%, 20%)")
    );
    let log = RefCell::new(Vec::<String>::new());
    run(0.0, 0.0, Some(120.0), &log);
    assert_eq!(
        log.borrow()[1],
        format!("prop:dotS:{CSS_PROP}:hsl(120deg, 0%, 20%)")
    );
}

#[test]
fn unit_number_formatting() {
    // D5: the f64 Display == the JS number-to-string (the B259
    // precedent). The EXACT IEEE strings pinned from Node:
    // 0.5*100 → "50"; 0.1234*100 → "12.34"; 10.1+0.2 →
    // "10.299999999999999"; -45 verbatim.
    let log = RefCell::new(Vec::<String>::new());
    run(0.5, -45.0, Some(0.0), &log);
    assert_eq!(
        log.borrow()[0],
        format!("prop:dotP:{CSS_PROP}:hsl(-45deg, 50%, 55%)")
    );
    let log = RefCell::new(Vec::<String>::new());
    run(0.1234, 0.0, Some(0.0), &log);
    assert_eq!(
        log.borrow()[0],
        format!("prop:dotP:{CSS_PROP}:hsl(0deg, 12.34%, 55%)")
    );
    let log = RefCell::new(Vec::<String>::new());
    run(0.0, 10.1, Some(0.2), &log);
    assert_eq!(
        log.borrow()[1],
        format!("prop:dotS:{CSS_PROP}:hsl(10.299999999999999deg, 0%, 20%)")
    );
}

#[test]
fn unit_nan_flows() {
    // D6: NaN flows as «NaN» (REACHABLE: radius=0 → 0/0 →
    // dotDistance NaN; probe D6). NaN delta → angle + NaN = NaN.
    let log = RefCell::new(Vec::<String>::new());
    run(f64::NAN, 90.0, Some(0.0), &log);
    assert_eq!(
        log.borrow()[0],
        format!("prop:dotP:{CSS_PROP}:hsl(90deg, NaN%, 55%)")
    );
    let log = RefCell::new(Vec::<String>::new());
    run(0.0, f64::NAN, Some(0.0), &log);
    assert_eq!(
        log.borrow()[0],
        format!("prop:dotP:{CSS_PROP}:hsl(NaNdeg, 0%, 55%)")
    );
    let log = RefCell::new(Vec::<String>::new());
    run(0.0, 5.0, Some(f64::NAN), &log);
    assert_eq!(
        log.borrow()[1],
        format!("prop:dotS:{CSS_PROP}:hsl(NaNdeg, 0%, 20%)")
    );
}

#[test]
fn purity_1000_numeric_matrix() {
    // D7 / purity x1000: the numeric matrix (incl. None/NaN) matches
    // the independent reference — stable answers, no drift.
    let dists = [0.0, 0.5, 1.0, 0.1234, f64::NAN, 0.001];
    let angles = [0.0, 90.0, -45.0, 10.1, f64::NAN, 359.99];
    let deltas: [Option<f64>; 7] = [
        None,
        None,
        Some(0.0),
        Some(120.0),
        Some(f64::NAN),
        Some(-30.0),
        Some(0.2),
    ];
    for i in 0..1000 {
        let distance = dists[i % dists.len()];
        let angle = angles[(i * 7) % angles.len()];
        let delta = deltas[(i * 11) % deltas.len()];
        let log = RefCell::new(Vec::<String>::new());
        run(distance, angle, delta, &log);
        // Independent reference:
        let d_delta = delta.unwrap_or(0.0);
        let d100 = distance * 100.0;
        let want = vec![
            format!("prop:dotP:{CSS_PROP}:hsl({angle}deg, {d100}%, 55%)"),
            format!(
                "prop:dotS:{CSS_PROP}:hsl({}deg, {d100}%, 20%)",
                angle + d_delta
            ),
        ];
        assert_eq!(*log.borrow(), want, "case {i}");
    }
}

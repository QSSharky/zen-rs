// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#serializeGradientColor(color)` —
// `src/zen/share/ZenShareManager.mjs:287` (Q2318 — size 35 —
// PRIVATE): the c-resolution chain (string → parse seam / array →
// slice(0, 3)) + the combined guard + the conditional field copies.
// Citation: ZenShareManager.mjs:287 — the queue row Q2318 (own
// line, exact, no range). Pins from probe b332_probe.js G1-G17
// (Node host-language reimplementation; NOT original-code runs).
// Host-resolved domains documented at the port: the Number()
// coercion (G6), the nullish color (G11 — all-default input), the
// non-numeric lightness domain, the exponential-notation String()
// divergence (the D6 precedent).
use rewritten_rust::zen::share::{
    serialize_gradient_color, GradientColorC, GradientColorInput, GradientColorPosition,
    SerializedGradientColor,
};
use std::cell::RefCell;
use std::rc::Rc;

struct ParseEnv {
    calls: Vec<String>,
    result: Option<[f64; 3]>,
}

fn parse_env(result: Option<[f64; 3]>) -> Rc<RefCell<ParseEnv>> {
    Rc::new(RefCell::new(ParseEnv {
        calls: Vec::new(),
        result,
    }))
}

fn run(env: &Rc<RefCell<ParseEnv>>, color: GradientColorInput) -> Option<SerializedGradientColor> {
    let e = Rc::clone(env);
    serialize_gradient_color(color, move |value| {
        let mut e = e.borrow_mut();
        e.calls.push(value.to_string());
        e.result
    })
}

fn base() -> GradientColorInput {
    GradientColorInput::default()
}

// G1: array c [1, 2, 3] → kept; the absent type → the VERBATIM "".
#[test]
fn gradient_array_kept_type_empty() {
    let env = parse_env(None);
    let mut color = base();
    color.c = GradientColorC::Elements(vec![1.0, 2.0, 3.0]);
    let out = run(&env, color).expect("triple kept");
    assert_eq!(out.c, [1.0, 2.0, 3.0]);
    assert_eq!(out.kind, ""); // :301 VERBATIM fallback
    assert!(env.borrow().calls.is_empty()); // the parse seam NOT called
}

// G2: string c → the parse seam called EXACTLY ONCE with the
// string; the parsed triple kept.
#[test]
fn gradient_string_parses_once() {
    let env = parse_env(Some([1.0, 0.0, 0.0]));
    let mut color = base();
    color.c = GradientColorC::Css("red".to_string());
    let out = run(&env, color).expect("parsed triple");
    assert_eq!(out.c, [1.0, 0.0, 0.0]);
    assert_eq!(env.borrow().calls, vec!["red".to_string()]);
}

// G3: string c, the parse result None → the guard rejects.
#[test]
fn gradient_parse_null_rejected() {
    let env = parse_env(None);
    let mut color = base();
    color.c = GradientColorC::Css("bad".to_string());
    assert!(run(&env, color).is_none());
    assert_eq!(env.borrow().calls.len(), 1); // still called once
}

// G4: array length 2 → the length guard rejects.
#[test]
fn gradient_short_array_rejected() {
    let env = parse_env(None);
    let mut color = base();
    color.c = GradientColorC::Elements(vec![1.0, 2.0]);
    assert!(run(&env, color).is_none());
}

// G5: array length 4 → slice(0, 3) keeps the first three.
#[test]
fn gradient_slice_clamps() {
    let env = parse_env(None);
    let mut color = base();
    color.c = GradientColorC::Elements(vec![1.0, 2.0, 3.0, 4.0]);
    let out = run(&env, color).expect("first three");
    assert_eq!(out.c, [1.0, 2.0, 3.0]);
}

// G7: a NaN member → the isFinite guard rejects (the host-side
// Number() coercion that produces NaN is documented — probe G6).
#[test]
fn gradient_nan_member_rejected() {
    let env = parse_env(None);
    let mut color = base();
    color.c = GradientColorC::Elements(vec![1.0, f64::NAN, 3.0]);
    assert!(run(&env, color).is_none());
}

// G8: an Infinity member → rejected.
#[test]
fn gradient_infinity_member_rejected() {
    let env = parse_env(None);
    let mut color = base();
    color.c = GradientColorC::Elements(vec![1.0, f64::INFINITY, 3.0]);
    assert!(run(&env, color).is_none());
}

// G9: the Other domain (number/object c) → !Array.isArray rejects.
#[test]
fn gradient_other_rejected() {
    let env = parse_env(None);
    let mut color = base();
    color.c = GradientColorC::Other;
    assert!(run(&env, color).is_none());
}

// G10/G11: the missing c and the nullish color (the host maps both
// to the all-default input) → the guard rejects identically.
#[test]
fn gradient_default_input_rejected() {
    let env = parse_env(None);
    assert!(run(&env, base()).is_none());
}

// G12: the type — a string copies; the absent (non-string) → the
// VERBATIM "".
#[test]
fn gradient_type_guard() {
    let env = parse_env(None);
    let mut color = base();
    color.c = GradientColorC::Elements(vec![1.0, 2.0, 3.0]);
    color.kind = Some("linear".to_string());
    assert_eq!(run(&env, color.clone()).expect("out").kind, "linear");
    let mut color2 = color;
    color2.kind = None;
    assert_eq!(run(&env, color2).expect("out").kind, "");
}

// G13: isCustom/isPrimary — only Some copies; None stays ABSENT
// (Option = key absence — the typeof guards :302/:305).
#[test]
fn gradient_boolean_fields_absent_or_copied() {
    let env = parse_env(None);
    let mut color = base();
    color.c = GradientColorC::Elements(vec![1.0, 2.0, 3.0]);
    color.is_custom = Some(true);
    color.is_primary = Some(false);
    let out = run(&env, color).expect("out");
    assert_eq!(out.is_custom, Some(true));
    assert_eq!(out.is_primary, Some(false));
    let out2 = run(&env, base_with_triple()).expect("out2");
    assert_eq!(out2.is_custom, None); // absent — not null
    assert_eq!(out2.is_primary, None);
}

fn base_with_triple() -> GradientColorInput {
    let mut color = base();
    color.c = GradientColorC::Elements(vec![1.0, 2.0, 3.0]);
    color
}

// G14: algorithm — a string copies; None stays absent.
#[test]
fn gradient_algorithm_field() {
    let env = parse_env(None);
    let mut color = base_with_triple();
    color.algorithm = Some("spline".to_string());
    assert_eq!(
        run(&env, color).expect("out").algorithm,
        Some("spline".to_string())
    );
    assert_eq!(run(&env, base_with_triple()).expect("out").algorithm, None);
}

// G15: lightness — the !== undefined/null guard admits 0 and NaN;
// String() converts (the js_number_to_string mirror).
#[test]
fn gradient_lightness_string_conversion() {
    let env = parse_env(None);
    let mut color = base_with_triple();
    color.lightness = Some(50.0);
    assert_eq!(
        run(&env, color.clone()).expect("out").lightness.as_deref(),
        Some("50")
    );
    color.lightness = Some(25.5);
    assert_eq!(
        run(&env, color.clone()).expect("out").lightness.as_deref(),
        Some("25.5")
    );
    color.lightness = Some(0.0); // 0 PASSES the guard (G15 quirk)
    assert_eq!(
        run(&env, color.clone()).expect("out").lightness.as_deref(),
        Some("0")
    );
    color.lightness = Some(f64::NAN); // NaN PASSES too
    assert_eq!(
        run(&env, color.clone()).expect("out").lightness.as_deref(),
        Some("NaN")
    );
    color.lightness = Some(f64::INFINITY);
    assert_eq!(
        run(&env, color.clone()).expect("out").lightness.as_deref(),
        Some("Infinity")
    );
    color.lightness = Some(f64::NEG_INFINITY);
    assert_eq!(
        run(&env, color).expect("out").lightness.as_deref(),
        Some("-Infinity")
    );
    // None (undefined/null) stays ABSENT
    let out = run(&env, base_with_triple()).expect("out");
    assert_eq!(out.lightness, None);
}

// G16: position — both coordinates finite → copied; a NaN member
// or the absence → the field absent.
#[test]
fn gradient_position_guard() {
    let env = parse_env(None);
    let mut color = base_with_triple();
    color.position = Some([1.0, 2.0]);
    let out = run(&env, color.clone()).expect("out");
    assert_eq!(out.position, Some(GradientColorPosition { x: 1.0, y: 2.0 }));
    color.position = Some([f64::NAN, 2.0]);
    assert_eq!(run(&env, color.clone()).expect("out").position, None);
    color.position = Some([1.0, f64::INFINITY]);
    assert_eq!(run(&env, color).expect("out").position, None);
}

// G17: the full-field output (the combined happy path) — value
// semantics (the Rust mirror of the fresh JS `out` object; the
// identity quirk «out.c !== input.c» is unrepresentable and
// documented — the take/slice produces a new vector).
#[test]
fn gradient_full_output() {
    let env = parse_env(Some([9.0, 8.0, 7.0]));
    let mut color = base();
    color.c = GradientColorC::Css("red".to_string());
    color.kind = Some("radial".to_string());
    color.is_custom = Some(true);
    color.is_primary = Some(false);
    color.algorithm = Some("ease".to_string());
    color.lightness = Some(42.0);
    color.position = Some([0.5, 0.25]);
    let out = run(&env, color).expect("out");
    assert_eq!(out.c, [9.0, 8.0, 7.0]);
    assert_eq!(out.kind, "radial");
    assert_eq!(out.is_custom, Some(true));
    assert_eq!(out.is_primary, Some(false));
    assert_eq!(out.algorithm, Some("ease".to_string()));
    assert_eq!(out.lightness.as_deref(), Some("42"));
    assert_eq!(
        out.position,
        Some(GradientColorPosition { x: 0.5, y: 0.25 })
    );
}

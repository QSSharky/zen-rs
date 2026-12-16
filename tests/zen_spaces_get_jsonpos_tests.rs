// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getJSONPos` —
// `src/zen/spaces/ZenGradientGenerator.mjs:822` (Q2425):
// `JSON.stringify({ x: Math.round(x), y: Math.round(y) })` — B084 js_round
// (ties toward +∞, `-0` results) + JSON number rules (integer digits;
// `-0` → `0`; NaN/±Inf → `null`). Probe pins: (73.5, 59.2) →
// `{"x":74,"y":59}`; (2.5, 1.5) → `{"x":3,"y":2}`; (−0.4, −0.3) →
// `{"x":0,"y":0}`; (NaN, 5) → `{"x":null,"y":5}`; 1e20 → integer digits.
// Expected values pinned by local Node v24 host-language probes; NOT
// original-code runs.
use rewritten_rust::zen::spaces::get_jsonpos;

#[test]
fn unit_anchors() {
    // Probe: 73.5 ties toward +∞ → 74; 59.2 → 59.
    assert_eq!(get_jsonpos(73.5, 59.2), "{\"x\":74,\"y\":59}");
    // Probe: plain integers pass through the rounding.
    assert_eq!(get_jsonpos(0.0, 0.0), "{\"x\":0,\"y\":0}");
}

#[test]
fn rounding_ties_and_negative_zero() {
    // Probe: (2.5, 1.5) → 3, 2 (both ties up).
    assert_eq!(get_jsonpos(2.5, 1.5), "{\"x\":3,\"y\":2}");
    // Probe: -0.5 → -0 → JSON "0" (NO minus); 2.5 → 3.
    assert_eq!(get_jsonpos(-0.5, 2.5), "{\"x\":0,\"y\":3}");
    // Probe: (-0.4, -0.3) both round into [-0.5, 0) → -0 → "0".
    assert_eq!(get_jsonpos(-0.4, -0.3), "{\"x\":0,\"y\":0}");
    // Probe: (-0.0, -0.0) → Math.round keeps -0 → "0".
    assert_eq!(get_jsonpos(-0.0, -0.0), "{\"x\":0,\"y\":0}");
    // -128.5 ties toward +∞ → -128 (NOT -129).
    assert_eq!(get_jsonpos(-128.5, 0.4), "{\"x\":-128,\"y\":0}");
}

#[test]
fn json_null_rules() {
    // Probe: NaN → null; the other coordinate still renders.
    assert_eq!(get_jsonpos(f64::NAN, 5.0), "{\"x\":null,\"y\":5}");
    // Probe: +Inf and -Inf → null.
    assert_eq!(
        get_jsonpos(f64::INFINITY, f64::NEG_INFINITY),
        "{\"x\":null,\"y\":null}"
    );
}

#[test]
fn structure_key_order_and_spacing() {
    // JSON.stringify produces NO spaces and the insertion key order x, y.
    let s = get_jsonpos(128.5, 0.4);
    assert_eq!(s, "{\"x\":129,\"y\":0}");
    assert!(!s.contains(' '));
    assert!(s.starts_with("{\"x\":"));
    assert!(s.contains(",\"y\":"));
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(get_jsonpos(73.5, 59.2), "{\"x\":74,\"y\":59}");
        assert_eq!(get_jsonpos(f64::NAN, 0.0), "{\"x\":null,\"y\":0}");
    }
}

#[test]
fn edge_large_coordinates() {
    // Probe: 1e20 renders as integer digits (Rust Display matches JSON
    // here; the 1e21 exponential switch is a documented domain limit).
    assert_eq!(
        get_jsonpos(1e20, 1.0),
        "{\"x\":100000000000000000000,\"y\":1}"
    );
    // Negative large: -1e20 → -integer digits.
    assert_eq!(
        get_jsonpos(-1e20, 0.0),
        "{\"x\":-100000000000000000000,\"y\":0}"
    );
}

#[test]
fn family_round_then_render() {
    // The two stages are independent: rounding (B084 js_round) then JSON
    // rendering. A value that rounds to a negative integer keeps the sign.
    assert_eq!(get_jsonpos(-73.5, -59.2), "{\"x\":-73,\"y\":-59}");
    // -73.5 + 0.5 = -73 → floor -73 (tie toward +∞); -59.2 → -59.
    assert_eq!(get_jsonpos(0.4, -0.6), "{\"x\":0,\"y\":-1}");
}

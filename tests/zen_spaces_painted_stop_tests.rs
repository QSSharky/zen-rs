// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `paintedStop` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1733` (Q2470): private
// `#paintedStop(rgb, alpha, forToolbar)` — channels `toFixed(2)`, alpha
// `windowAlpha·alpha` when translucent else `alpha`, all through
// `toFixed(4)` (ties toward +∞; `-0` prints `0.00`; `-0.004` prints
// `-0.00`). Probe pins: `rgba(73.50, 73.50, 73.50, 0.2562)`,
// `rgba(128.00, 0.00, 64.00, 1.0000)`, `rgba(100.00, 200.13, 59.33,
// 0.4356)`. Expected values pinned by local Node v24 host-language probes;
// NOT original-code runs.
use rewritten_rust::zen::spaces::{painted_stop, window_alpha};

#[test]
fn unit_anchors() {
    // Probe: translucent li=0.5 alpha=0.5 → channels 73.5 → "73.50";
    // value = wa(0.5)·0.5 = 0.25625 → toFixed(4) = "0.2562" (NOT an
    // exact binary tie — it rounds DOWN).
    assert_eq!(
        painted_stop([73.5, 73.5, 73.5], 0.5, false, false, true, 0.5),
        "rgba(73.50, 73.50, 73.50, 0.2562)"
    );
    // Probe: opaque li=1 alpha=1 → channels exact, value "1.0000".
    assert_eq!(
        painted_stop([128.0, 0.0, 64.0], 1.0, false, false, false, 1.0),
        "rgba(128.00, 0.00, 64.00, 1.0000)"
    );
}

#[test]
fn channel_tie_and_binary_artefact_pins() {
    // Probe: 100.005 (binary < decimal) → "100.00"; 200.125 (EXACT
    // binary tie) → "200.13" (ties toward +∞); 59.33 → "59.33".
    assert_eq!(
        painted_stop([100.005, 200.125, 59.33], 0.85, false, false, true, 0.5),
        "rgba(100.00, 200.13, 59.33, 0.4356)"
    );
    // Probe: 123.456 → "123.46" (rounds up, not a tie).
    let s = painted_stop([123.456, 0.0, 0.0], 0.0, false, false, false, 0.0);
    assert!(s.starts_with("rgba(123.46,"));
}

#[test]
fn value_alpha_wiring() {
    // Translucent: value = window_alpha(li)·alpha — probe: li=0.5,
    // alpha=0.5 → 0.25625 → "0.2562".
    assert_eq!(
        painted_stop([0.0, 0.0, 0.0], 0.5, false, false, true, 0.5),
        "rgba(0.00, 0.00, 0.00, 0.2562)"
    );
    // Opaque: value = alpha itself → "0.5000".
    assert_eq!(
        painted_stop([0.0, 0.0, 0.0], 0.5, false, false, false, 0.5),
        "rgba(0.00, 0.00, 0.00, 0.5000)"
    );
    // Toolbar surface: (T,T,F) → translucent via the sidebar pref.
    assert_eq!(
        painted_stop([0.0, 0.0, 0.0], 1.0, true, true, false, 1.0),
        "rgba(0.00, 0.00, 0.00, 1.0000)"
    );
    // wa(1) = 1.0 exactly (B082 pin) → alpha 0.3 → "0.3000".
    assert_eq!(window_alpha(1.0), 1.0);
    assert!(painted_stop([0.0, 0.0, 0.0], 0.3, false, false, true, 1.0).ends_with("0.3000)"));
}

#[test]
fn sign_and_zero_pins() {
    // Probe: (-0.004).toFixed(2) = "-0.00" — sign KEPT, magnitude zero.
    let s = painted_stop([-0.004, -0.004, -0.004], 0.0, false, false, false, 0.0);
    assert_eq!(s, "rgba(-0.00, -0.00, -0.00, 0.0000)");
    // Probe: (-0).toFixed(2) = "0.00" — negative zero prints NO sign.
    let z = painted_stop([-0.0, -0.0, -0.0], 0.0, false, false, false, 0.0);
    assert_eq!(z, "rgba(0.00, 0.00, 0.00, 0.0000)");
    // Probe: (-0.0001).toFixed(4) = "-0.0001" — the VALUE slot (f=4;
    // channels use f=2, where -0.0001 would be "-0.00").
    let t = painted_stop([0.0, 0.0, 0.0], -0.0001, false, false, false, 0.0);
    assert_eq!(t, "rgba(0.00, 0.00, 0.00, -0.0001)");
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(
            painted_stop([73.5, 73.5, 73.5], 0.5, false, false, true, 0.5),
            "rgba(73.50, 73.50, 73.50, 0.2562)"
        );
    }
}

#[test]
fn edge_nan_inf_channels_and_alpha() {
    // Probe: NaN.toFixed(2) = "NaN" — a NaN channel prints literally.
    let nan = painted_stop([f64::NAN, 0.0, 0.0], 0.0, false, false, false, 0.0);
    assert_eq!(nan, "rgba(NaN, 0.00, 0.00, 0.0000)");
    // Probe: Infinity.toFixed(2) = "Infinity"; -Infinity → "-Infinity".
    let inf = painted_stop(
        [f64::INFINITY, f64::NEG_INFINITY, 0.0],
        0.0,
        false,
        false,
        false,
        0.0,
    );
    assert_eq!(inf, "rgba(Infinity, -Infinity, 0.00, 0.0000)");
    // NaN alpha (opaque) → "NaN" in the 4th slot.
    let na = painted_stop([0.0, 0.0, 0.0], f64::NAN, false, false, false, 0.0);
    assert_eq!(na, "rgba(0.00, 0.00, 0.00, NaN)");
}

#[test]
fn family_fixed_width_format() {
    // Channels are ALWAYS two decimals, the value ALWAYS four
    // (probe: 0.175 → "0.1750", 73.5 → "73.50", 0 → "0.0000").
    let s = painted_stop([59.0, 60.0, 61.0], 0.175, false, false, false, 0.0);
    assert_eq!(s, "rgba(59.00, 60.00, 61.00, 0.1750)");
    // Translucent value: wa(0)·0.5 = 0.35·0.5 = 0.175 → "0.1750".
    let t = painted_stop([59.0, 60.0, 61.0], 0.5, false, false, true, 0.0);
    assert_eq!(t, "rgba(59.00, 60.00, 61.00, 0.1750)");
}

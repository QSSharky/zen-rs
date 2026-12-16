// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `paintAlpha` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1639` (Q2465): private
// `#paintAlpha(forToolbar = false)` — `#isTranslucent(forToolbar) ?
// this.translucentLayerAlpha : this.layerAlpha` (B082 getters over
// layerIntensity). Probe pins: li=0.5 → 0.8574999999999999 (translucent) /
// 0.37 (opaque); li=1 → 0.88 / 0.8799999999999999; li=0 → 0.85 / 0.2.
use rewritten_rust::zen::spaces::{layer_alpha, paint_alpha, translucent_layer_alpha};

#[test]
fn unit_anchors() {
    // Probe: opaque li=0.5 → layer_alpha(0.5) = 0.37.
    assert_eq!(paint_alpha(false, false, false, 0.5), 0.37);
    // Probe: translucent li=0.5 → 0.8574999999999999 (0.85 + 0.03·0.25
    // lands one ulp below 0.8575).
    assert_eq!(paint_alpha(false, false, true, 0.5), 0.8574999999999999);
}

#[test]
fn endpoints() {
    // Probe pins: li=0 → 0.2 (opaque) / 0.85 (translucent) — the MIN
    // constants exactly; li=1 → 0.8799999999999999 / 0.88 (the opaque sum
    // lands one ulp below 0.88, the translucent sum is exact).
    assert_eq!(paint_alpha(false, false, false, 0.0), 0.2);
    assert_eq!(paint_alpha(false, false, true, 0.0), 0.85);
    assert_eq!(paint_alpha(false, false, false, 1.0), 0.8799999999999999);
    assert_eq!(paint_alpha(false, false, true, 1.0), 0.88);
}

#[test]
fn branch_selection_by_seams() {
    // (T,T,F): toolbar → sidebar=true → translucent.
    assert_eq!(paint_alpha(true, true, false, 0.5), 0.8574999999999999);
    // (F,F,T): non-toolbar → cbt=true → translucent.
    assert_eq!(paint_alpha(false, false, true, 0.5), 0.8574999999999999);
    // (F,F,F): opaque.
    assert_eq!(paint_alpha(false, false, false, 0.5), 0.37);
    // (T,F,T): toolbar → sidebar=false beats cbt=true → opaque.
    assert_eq!(paint_alpha(true, false, true, 0.5), 0.37);
}

#[test]
fn independent_reference_b082_formulas() {
    // Independent reference: the B082 expressions `0.2 + (0.88 - 0.2)·li²`
    // and `0.85 + (0.88 - 0.85)·li²` (NOTE: `0.88 - 0.85` is
    // 0.030000000000000027, NOT 0.03 — B082 docstring) over a grid, with
    // `li * li` in place of `powf(2.0)` (B082 probe: V8 `x ** 2 === x * x`
    // on the whole grid; glibc pow correctly rounded → identical).
    for li in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
        let opaque = 0.2 + (0.88 - 0.2) * (li * li);
        let translucent = 0.85 + (0.88 - 0.85) * (li * li);
        assert_eq!(paint_alpha(false, false, false, li), opaque);
        assert_eq!(paint_alpha(false, false, true, li), translucent);
        // Cross-check against the B082 ports themselves.
        assert_eq!(paint_alpha(false, false, false, li), layer_alpha(li));
        assert_eq!(
            paint_alpha(false, false, true, li),
            translucent_layer_alpha(li)
        );
    }
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(
            paint_alpha(false, false, false, 0.5).to_bits(),
            0.37_f64.to_bits()
        );
        assert_eq!(
            paint_alpha(false, false, true, 0.5).to_bits(),
            0.8574999999999999_f64.to_bits()
        );
    }
}

#[test]
fn edge_nan_infinity_intensity() {
    // NaN li poisons both branches (powf(NaN) = NaN).
    assert!(paint_alpha(false, false, false, f64::NAN).is_nan());
    assert!(paint_alpha(false, false, true, f64::NAN).is_nan());
    // +Infinity: li² = Inf → both branches Inf.
    assert_eq!(
        paint_alpha(false, false, false, f64::INFINITY),
        f64::INFINITY
    );
    assert_eq!(
        paint_alpha(false, false, true, f64::INFINITY),
        f64::INFINITY
    );
}

#[test]
fn family_monotonic_in_intensity() {
    // Both branches are monotone non-decreasing in li over [0, 1]
    // (li² is monotone there; coefficients positive).
    let mut prev_o = f64::NEG_INFINITY;
    let mut prev_t = f64::NEG_INFINITY;
    for i in 0..=10 {
        let li = i as f64 / 10.0;
        let o = paint_alpha(false, false, false, li);
        let t = paint_alpha(false, false, true, li);
        assert!(o >= prev_o);
        assert!(t >= prev_t);
        prev_o = o;
        prev_t = t;
    }
    // The translucent branch always exceeds the opaque one at li > 0
    // (0.85 + 0.03·li² > 0.2 + 0.68·li² ⟺ 0.65 > 0.65·li² ⟺ li² < 1).
    for li in [0.1, 0.5, 0.9] {
        assert!(paint_alpha(false, false, true, li) > paint_alpha(false, false, false, li));
    }
}

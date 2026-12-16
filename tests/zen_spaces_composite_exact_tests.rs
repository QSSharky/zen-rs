// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `compositeExact` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1558` (Q2457): the SAME
// over-underlay lerp WITHOUT rounding (private `#compositeExact` in the
// original; the queue captured the name). Probe pins: 73.5/67.6/46.25
// exact values, NaN-alpha poisoning. Expected values pinned by local
// Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{composite_exact, composite_over_underlay};

const DARK: [i32; 3] = [19, 19, 19];
const LIGHT: [i32; 3] = [255, 255, 255];

#[test]
fn unit_anchors() {
    // Probe: dark, α=0.5, 128 → 73.5 exactly.
    assert_eq!(
        composite_exact([128.0, 128.0, 128.0], 0.5, DARK),
        [73.5, 73.5, 73.5]
    );
    // Probe: α=0.25 → 46.25 exactly.
    assert_eq!(
        composite_exact([128.0, 128.0, 128.0], 0.25, DARK),
        [46.25, 46.25, 46.25]
    );
}

#[test]
fn alpha_endpoints() {
    // α=0 → the underlay values; α=1 → the channels (exact arithmetic,
    // no rounding to hide the endpoints).
    assert_eq!(
        composite_exact([128.0, 0.0, 64.0], 0.0, DARK),
        [19.0, 19.0, 19.0]
    );
    assert_eq!(
        composite_exact([128.0, 0.0, 64.0], 1.0, DARK),
        [128.0, 0.0, 64.0]
    );
    assert_eq!(
        composite_exact([128.0, 0.0, 64.0], 0.0, LIGHT),
        [255.0, 255.0, 255.0]
    );
}

#[test]
fn fractional_domain() {
    // Probe: α=0.6, 100, dark → 67.6 (the rounded sibling gives 68).
    assert_eq!(
        composite_exact([100.0, 100.0, 100.0], 0.6, DARK),
        [67.6, 67.6, 67.6]
    );
    // Light underlay: 128*0.5 + 255*0.5 = 191.5 (the rounded sibling
    // gives 192).
    assert_eq!(
        composite_exact([128.0, 128.0, 128.0], 0.5, LIGHT),
        [191.5, 191.5, 191.5]
    );
}

#[test]
fn rounding_pair_relationship() {
    // The pair differs ONLY by JS Math.round: for every probe case the
    // rounded value is the exact value rounded half-toward-+∞.
    let cases: [([f64; 3], f64, [i32; 3]); 4] = [
        ([128.0, 128.0, 128.0], 0.5, DARK),
        ([100.0, 100.0, 100.0], 0.6, DARK),
        ([128.0, 128.0, 128.0], 0.5, LIGHT),
        ([0.5, 1.5, 2.5], 0.5, [0, 0, 0]),
    ];
    for (rgb, alpha, und) in cases {
        let exact = composite_exact(rgb, alpha, und);
        let rounded = composite_over_underlay(rgb, alpha, und);
        for i in 0..3 {
            assert!(exact[i] >= 0.0);
            // Half-toward-+∞ on the exact values (probe pins each pair).
            assert_eq!(rounded[i], (exact[i] + 0.5).floor());
        }
    }
}

#[test]
fn edge_nan_infinity_alpha() {
    // Probe: NaN alpha → all NaN (channel*NaN + underlay*NaN).
    let nan = composite_exact([128.0, 0.0, 0.0], f64::NAN, DARK);
    assert!(nan.iter().all(|v| v.is_nan()));
    // +Infinity alpha: Inf + (-Inf) = NaN on the 128 channel; 0*Inf =
    // NaN on the zero channels (probe: the rounded sibling gives all
    // NaN too; the exact composite keeps NaN as NaN).
    let inf = composite_exact([128.0, 0.0, 0.0], f64::INFINITY, DARK);
    assert!(inf.iter().all(|v| v.is_nan()));
}

#[test]
fn purity_determinism() {
    let a = composite_exact([100.0, 150.0, 200.0], 0.35, DARK);
    let b = composite_exact([100.0, 150.0, 200.0], 0.35, DARK);
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
}

#[test]
fn family_seam_wiring() {
    // Same documented seams as the rounded sibling: B083 underlay +
    // B082 layer_alpha(0.5) = 0.37 (probe: the double closest to 0.37;
    // 1-α = 0.63) → 128*0.37 + 19*0.63 = 59.33 exact.
    use rewritten_rust::zen::spaces::{layer_alpha, underlay};
    let result = composite_exact([128.0, 128.0, 128.0], layer_alpha(0.5), underlay(true));
    assert_eq!(result, [59.33, 59.33, 59.33]);
    // The exact value stays fractional; the rounded sibling gives 59.
    let rounded = composite_over_underlay([128.0, 128.0, 128.0], layer_alpha(0.5), underlay(true));
    assert_eq!(rounded, [59.0, 59.0, 59.0]);
}

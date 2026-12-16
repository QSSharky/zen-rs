// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `compositeOverUnderlay` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1551` (Q2456): the ROUNDED
// over-composite `Math.round(channel * alpha + underlay[i] * (1 -
// alpha))` per channel. Seams: the original default `alpha =
// this.layerAlpha` (B082 port) and `this.underlay` (B083 port) resolve
// at call sites. Probe pins: α=0 → underlay exactly, α=1 → the channel,
// 73.5 → 74, 191.5 → 192. Expected values pinned by local Node v24
// host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{
    composite_exact, composite_over_underlay, layer_alpha, underlay,
};

const DARK: [i32; 3] = [19, 19, 19];
const LIGHT: [i32; 3] = [255, 255, 255];

#[test]
fn unit_anchors() {
    // Probe: dark underlay, α=0.5, channel 128 → 73.5 → 74.
    assert_eq!(
        composite_over_underlay([128.0, 128.0, 128.0], 0.5, DARK),
        [74.0, 74.0, 74.0]
    );
    // Probe: light underlay, α=0.5, channel 128 → 191.5 → 192.
    assert_eq!(
        composite_over_underlay([128.0, 128.0, 128.0], 0.5, LIGHT),
        [192.0, 192.0, 192.0]
    );
}

#[test]
fn alpha_endpoints() {
    // α=0 → the underlay EXACTLY (channel*0 + underlay*1; probe).
    assert_eq!(
        composite_over_underlay([128.0, 0.0, 64.0], 0.0, DARK),
        [19.0, 19.0, 19.0]
    );
    assert_eq!(
        composite_over_underlay([128.0, 0.0, 64.0], 0.0, LIGHT),
        [255.0, 255.0, 255.0]
    );
    // α=1 → the channel (underlay*0 vanishes; probe).
    assert_eq!(
        composite_over_underlay([128.0, 0.0, 64.0], 1.0, DARK),
        [128.0, 0.0, 64.0]
    );
}

#[test]
fn rounding_of_fractional_channels() {
    // Probe: α=0.5 over a zero underlay with channels 0.5/1.5/2.5 →
    // 0.25/0.75/1.25 → 0/1/1.
    assert_eq!(
        composite_over_underlay([0.5, 1.5, 2.5], 0.5, [0, 0, 0]),
        [0.0, 1.0, 1.0]
    );
    // Probe: α=0.6, channel 100, dark → 67.6 → 68.
    assert_eq!(
        composite_over_underlay([100.0, 100.0, 100.0], 0.6, DARK),
        [68.0, 68.0, 68.0]
    );
}

#[test]
fn edge_nan_infinity_alpha() {
    // NaN alpha poisons every channel (probe).
    let nan = composite_over_underlay([128.0, 0.0, 0.0], f64::NAN, DARK);
    assert!(nan.iter().all(|v| v.is_nan()));
    // +Infinity alpha: 128*Inf = Inf, 19*(1-Inf) = -Inf → Inf - Inf =
    // NaN; zero channels give 0*Inf = NaN directly (probe: all NaN).
    let inf = composite_over_underlay([128.0, 0.0, 0.0], f64::INFINITY, DARK);
    assert!(inf.iter().all(|v| v.is_nan()));
}

#[test]
fn purity_determinism() {
    let a = composite_over_underlay([100.0, 150.0, 200.0], 0.35, DARK);
    let b = composite_over_underlay([100.0, 150.0, 200.0], 0.35, DARK);
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
}

#[test]
fn family_rounds_the_exact_composite() {
    // The composite pair differs ONLY by the rounding: the exact
    // composite (Q2457) keeps 73.5/67.6/46.25, the rounded one gives
    // 74/68/46 (probe pins both levels).
    assert_eq!(
        composite_exact([128.0, 128.0, 128.0], 0.5, DARK),
        [73.5, 73.5, 73.5]
    );
    assert_eq!(
        composite_over_underlay([128.0, 128.0, 128.0], 0.5, DARK),
        [74.0, 74.0, 74.0]
    );
    assert_eq!(
        composite_exact([100.0, 100.0, 100.0], 0.6, DARK),
        [67.6, 67.6, 67.6]
    );
    assert_eq!(
        composite_over_underlay([100.0, 100.0, 100.0], 0.6, DARK),
        [68.0, 68.0, 68.0]
    );
    assert_eq!(
        composite_exact([128.0, 128.0, 128.0], 0.25, DARK),
        [46.25, 46.25, 46.25]
    );
}

#[test]
fn family_seam_wiring_b082_b083() {
    // The documented seams wired: B083 underlay(is_dark_mode) picks the
    // backdrop, B082 layer_alpha(0.5) supplies the default alpha.
    let dark_underlay = underlay(true);
    assert_eq!(dark_underlay, [19, 19, 19]);
    let alpha = layer_alpha(0.5);
    assert_eq!(alpha, 0.37);
    // 128*0.37 + 19*0.63 = 47.36 + 11.97 = 59.33 → 59.
    let result = composite_over_underlay([128.0, 128.0, 128.0], alpha, dark_underlay);
    assert_eq!(result, [59.0, 59.0, 59.0]);
}

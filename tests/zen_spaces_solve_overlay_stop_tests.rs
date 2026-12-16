// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `solveOverlayStop` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1710` (Q2469): under =
// paint(base), target = paint(mix_in_linear(base, overlay, t*0.9)),
// per-channel alpha resolution with u>0 / u<255 guards, alpha = min(1,
// alpha), color = min(255, max(0, (v - under*(1-alpha))/alpha)). Probe
// pins: formula block (b090_probe.js — alpha=1 path, ratio>1 clamp, u=0/
// u=255 guards, t=0 NaN edge, NaN-channel skip, t=-0, t=2) + REAL-chain
// vectors (b090_probe2.js — the chain reimplementation verified against
// the B083/B084 batch pins: layerAlpha(1)=0.8799999999999999,
// compositeExact 73.5, toGamma(1)=0.9999999999999999). Seam A =
// (for_toolbar=false, allow=false, can_be_transparent=false,
// layer_intensity=1, underlay=[0,0,0]). Expected values pinned by local
// Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{solve_overlay_stop, K_OVERLAY_MAX_ALPHA};

const SEAM_A: (bool, bool, bool, f64, [i32; 3]) = (false, false, false, 1.0, [0, 0, 0]);

fn solve_a(base: [f64; 3], overlay: [f64; 3], t: f64) -> ([f64; 3], f64) {
    solve_overlay_stop(
        base, overlay, t, SEAM_A.0, SEAM_A.1, SEAM_A.2, SEAM_A.3, SEAM_A.4,
    )
}

#[test]
fn unit_vector_v1() {
    // Probe-2 V1: base=[100,150,200], overlay=[200,100,50], t=0.5.
    let (color, alpha) = solve_a([100.0, 150.0, 200.0], [200.0, 100.0, 50.0], 0.5);
    assert_eq!(
        color,
        [196.4881079522493, 93.86540562927321, 89.77668271161018]
    );
    assert_eq!(alpha, 0.45);
}

#[test]
fn unit_vector_v2_t1() {
    // Probe-2 V2: base=[255,0,128], overlay=[0,255,128], t=1.
    let (color, alpha) = solve_a([255.0, 0.0, 128.0], [0.0, 255.0, 128.0], 1.0);
    assert_eq!(
        color,
        [62.13142634865458, 238.03533485687592, 112.63999999999999]
    );
    assert_eq!(alpha, 0.9);
}

#[test]
fn equal_colors_edges() {
    // Probe case6: t=0 with equal colours → alpha 0 → 0/0 = NaN color
    // (OUT OF DOMAIN — the call site uses t >= 1/11). Probe case9:
    // t=2 → alpha min(1, 1.8) = 1 → color = clamp(target) = the painted
    // base channels.
    let (color, alpha) = solve_a([100.0, 150.0, 200.0], [100.0, 150.0, 200.0], 0.0);
    assert_eq!(alpha, 0.0);
    assert!(color.iter().all(|c| c.is_nan()));
    let (color2, alpha2) = solve_a([100.0, 150.0, 200.0], [100.0, 150.0, 200.0], 2.0);
    assert_eq!(alpha2, 1.0);
    assert_eq!(
        color2,
        [87.99999999999999, 131.99999999999997, 175.99999999999997]
    );
}

#[test]
fn layer_intensity_zero_seam() {
    // Probe-2 V5: li=0 → paint_alpha = layer_alpha(0) = 0.2 (the
    // non-translucent branch at li=0).
    let (color, alpha) = solve_overlay_stop(
        [10.0, 20.0, 30.0],
        [200.0, 100.0, 50.0],
        0.5,
        false,
        false,
        false,
        0.0,
        [0, 0, 0],
    );
    assert_eq!(
        color,
        [59.70484560925022, 26.209103790703814, 10.57355865332174]
    );
    assert_eq!(alpha, 0.45);
}

#[test]
fn translucent_seam_vector() {
    // Probe-2 V6: for_toolbar=true + allow=true → the TRANSLUCENT
    // branch, li=0 → translucentLayerAlpha(0) = 0.85, underlay [19,19,19].
    let (color, alpha) = solve_overlay_stop(
        [100.0, 150.0, 200.0],
        [200.0, 100.0, 50.0],
        0.5,
        true,
        true,
        false,
        0.0,
        [19, 19, 19],
    );
    assert_eq!(
        color,
        [192.63964972660446, 93.51544861918433, 89.56611398280526]
    );
    assert_eq!(alpha, 0.45);
}

#[test]
fn alpha_color_ranges_property() {
    // Domain property over the call-site domain (t = j/11, j ≥ 1 — the
    // overlayLayers strip loop): alpha ∈ [0,1], color ∈ [0,255] (finite
    // inputs, t > 0 → the division is finite or the guards hold).
    let bases = [
        [0.0, 0.0, 0.0],
        [128.0, 64.0, 192.0],
        [255.0, 255.0, 255.0],
        [17.5, 240.25, 88.125],
    ];
    let overlays = [[255.0, 0.0, 0.0], [0.0, 255.0, 0.0], [128.0, 128.0, 128.0]];
    for base in bases {
        for overlay in overlays {
            for j in 1..=11 {
                let t = j as f64 / 11.0;
                let (color, alpha) = solve_a(base, overlay, t);
                assert!(
                    (0.0..=1.0).contains(&alpha) || alpha.is_nan(),
                    "alpha out of [0,1] at t={t}: {alpha}"
                );
                for c in color {
                    assert!(
                        (0.0..=255.0).contains(&c) || c.is_nan(),
                        "color channel out of [0,255] at t={t}: {c}"
                    );
                }
            }
        }
    }
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        let (color, alpha) = solve_a([100.0, 150.0, 200.0], [200.0, 100.0, 50.0], 0.5);
        assert_eq!(
            color,
            [196.4881079522493, 93.86540562927321, 89.77668271161018]
        );
        assert_eq!(alpha, 0.45);
        assert_eq!(K_OVERLAY_MAX_ALPHA, 0.9);
    }
}

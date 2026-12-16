// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `overlayLayers` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1678` (Q2468): the 64 CSS
// `linear-gradient` strips over the base gradient. Strings VERBATIM
// (probe-pinned LAYER0/LAYER63 full strings, b091_probe.js; position
// tokens 9.1…100.0; width `round(up, var(--zen-gradient-width) / 64,
// 1px)`). Seam: the flat paint fan-out (class-state mirror). Expected
// values pinned by local Node v24 host-language probes over the
// DONE-ported chain; NOT original-code runs.
use rewritten_rust::zen::spaces::{
    overlay_layers, K_GRADIENT_STOPS, K_OVERLAY_ANGLE, K_OVERLAY_END, K_OVERLAY_START,
    K_OVERLAY_STRIPS,
};

const RGBS: [[f64; 3]; 3] = [[255.0, 80.0, 0.0], [0.0, 40.0, 120.0], [255.0, 255.0, 0.0]];
const DARK: [i32; 3] = [19, 19, 19];
const WIDTH: &str = "round(up, var(--zen-gradient-width) / 64, 1px)";

fn seam_a() -> Vec<String> {
    overlay_layers(RGBS, false, false, false, 1.0, DARK)
}

#[test]
fn unit_layer0_full() {
    // Probe LAYER0_FULL (seam A: non-translucent, li=1, underlay dark).
    let layers = seam_a();
    assert_eq!(layers.len(), K_OVERLAY_STRIPS);
    assert_eq!(
        layers[0],
        format!("linear-gradient({K_OVERLAY_ANGLE}deg, transparent {}%, rgba(226.68, 255.00, 2.28, 0.1441) 9.1%, rgba(226.36, 255.00, 3.53, 0.2508) 18.2%, rgba(223.46, 255.00, 19.21, 0.3362) 27.3%, rgba(222.68, 255.00, 25.69, 0.4106) 36.4%, rgba(223.63, 255.00, 28.87, 0.4776) 45.5%, rgba(225.93, 255.00, 30.12, 0.5392) 54.5%, rgba(229.18, 255.00, 29.87, 0.5965) 63.6%, rgba(232.47, 253.84, 28.56, 0.6545) 72.7%, rgba(232.47, 246.35, 27.76, 0.7364) 81.8%, rgba(231.67, 239.66, 25.46, 0.8182) 90.9%, rgba(229.98, 233.57, 20.60, 0.9000) 100.0%) calc(0 * {WIDTH}) 0 / {WIDTH} 100% no-repeat", K_OVERLAY_START * 100.0)
    );
}

#[test]
fn unit_layer63_full() {
    // Probe LAYER63_FULL: the last strip (u = 63.5/64 — top of the
    // overlay ramp; calc(63 * width)).
    let layers = seam_a();
    assert_eq!(
        layers[63],
        format!("linear-gradient({K_OVERLAY_ANGLE}deg, transparent {}%, rgba(255.00, 230.67, 85.33, 0.2048) 9.1%, rgba(255.00, 227.20, 82.65, 0.3504) 18.2%, rgba(255.00, 223.21, 80.27, 0.4729) 27.3%, rgba(255.00, 229.88, 74.59, 0.5393) 36.4%, rgba(255.00, 234.67, 68.97, 0.5967) 45.5%, rgba(255.00, 238.32, 63.22, 0.6476) 54.5%, rgba(255.00, 241.24, 57.16, 0.6938) 63.6%, rgba(255.00, 243.65, 50.56, 0.7363) 72.7%, rgba(255.00, 245.68, 43.08, 0.7758) 81.8%, rgba(253.34, 246.04, 34.58, 0.8182) 90.9%, rgba(240.32, 236.65, 27.04, 0.9000) 100.0%) calc(63 * {WIDTH}) 0 / {WIDTH} 100% no-repeat", K_OVERLAY_START * 100.0)
    );
}

#[test]
fn branch_structure_all_layers() {
    // Structure over ALL 64 strips: prefix `linear-gradient(180deg,
    // transparent 0%, ` (0 * 100 prints as 0), suffix `no-repeat`, 11
    // painted rgba stops (kGradientStops - 1), the per-strip calc token.
    let layers = seam_a();
    assert_eq!(layers.len(), K_OVERLAY_STRIPS);
    for (i, layer) in layers.iter().enumerate() {
        assert!(
            layer.starts_with("linear-gradient(180deg, transparent 0%, "),
            "layer {i}: prefix mismatch"
        );
        assert!(layer.ends_with("no-repeat"), "layer {i}: suffix mismatch");
        assert_eq!(
            layer.matches("rgba(").count(),
            K_GRADIENT_STOPS - 1,
            "layer {i}: stop count"
        );
        assert!(
            layer.contains(&format!("calc({i} * {WIDTH}) 0 / {WIDTH} 100% ")),
            "layer {i}: calc token"
        );
    }
}

#[test]
fn branch_position_tokens() {
    // Probe POS_TOKENS: every strip carries the SAME 11 position tokens
    // (v = j/11, j = 1..11 — independent of u), in order. Space-prefixed
    // tokens are unambiguous ("% " never occurs inside rgba numbers).
    let layers = seam_a();
    let tokens = [
        " 9.1%", " 18.2%", " 27.3%", " 36.4%", " 45.5%", " 54.5%", " 63.6%", " 72.7%", " 81.8%",
        " 90.9%", " 100.0%",
    ];
    for (i, layer) in layers.iter().enumerate() {
        let mut cursor = 0usize;
        for tok in tokens {
            let found = layer[cursor..].find(tok).map(|p| cursor + p);
            assert!(
                found.is_some(),
                "layer {i}: token {tok:?} missing or out of order"
            );
            cursor = found.unwrap() + tok.len();
        }
    }
}

#[test]
fn branch_translucent_seam() {
    // Probe translucent seam (for_toolbar=true + allow=true → the
    // translucent branch, li=0.5 → windowAlpha(0.5) = 0.5125 scales the
    // painted alpha): first stop rgba(221.37, 255.00, 2.71, 0.0714).
    let layers = overlay_layers(RGBS, true, true, false, 0.5, DARK);
    assert!(
        layers[0].starts_with(
            "linear-gradient(180deg, transparent 0%, rgba(221.37, 255.00, 2.71, 0.0714) 9.1%"
        ),
        "translucent first stop: {}",
        &layers[0][..120.min(layers[0].len())]
    );
}

#[test]
fn branch_nan_rgbs() {
    // Probe NaN-rgb1: the NaN channels poison only the COLOR (both
    // strict comparisons in the alpha resolution fail → alpha stays
    // t*0.9 = 0.0818…); js_to_fixed(NaN, 2) prints "NaN".
    let layers = overlay_layers(
        [
            [f64::NAN, 0.0, 0.0],
            [0.0, 40.0, 120.0],
            [255.0, 255.0, 0.0],
        ],
        false,
        false,
        false,
        1.0,
        DARK,
    );
    assert!(
        layers[0].starts_with(
            "linear-gradient(180deg, transparent 0%, rgba(NaN, NaN, NaN, 0.0818) 9.1%"
        ),
        "NaN first stop: {}",
        &layers[0][..120.min(layers[0].len())]
    );
    assert!(layers[0].contains("NaN"));
}

#[test]
fn purity_determinism() {
    // Two identical runs → identical strings (pure over the seam).
    let a = seam_a();
    let b = seam_a();
    assert_eq!(a, b);
    assert_eq!(K_GRADIENT_STOPS, 12);
    assert_eq!(K_OVERLAY_ANGLE, 180);
    assert_eq!(K_OVERLAY_START, 0.0);
    assert_eq!(K_OVERLAY_END, 1.0);
    assert_eq!(K_OVERLAY_STRIPS, 64);
}

// NOTE: `kOverlayStart * 100` = 0.0 prints as `0` via Rust f64 Display —
// the probe pins the string "transparent 0%" (see unit_layer0_full).

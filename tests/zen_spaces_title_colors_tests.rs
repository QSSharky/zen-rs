// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `titleColors` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1966` (Q2487): the accent
// tinted toward black (light) and white (dark) via blend_colors (B084) at
// weight `kTextTint * 100`. Probe pins: kTextTint·100 === 12 EXACTLY
// (IEEE); [255,128,0] → light [31,15,0], dark [255,240,224]; [0,0,0] →
// [0,0,0]/[224,224,224]; [255,255,255] → [31,31,31]/[255,255,255];
// [128,128,128] → [15,15,15]/[240,240,240]; [30,60,90] → [4,7,11]/
// [228,232,235]. Expected values pinned by local Node v24 host-language
// probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{title_colors, TitleColors, K_TEXT_TINT};

#[test]
fn unit_anchors() {
    // Probe: the accent [255, 128, 0].
    let titles = title_colors([255.0, 128.0, 0.0]);
    assert_eq!(titles.light, [31.0, 15.0, 0.0]);
    assert_eq!(titles.dark, [255.0, 240.0, 224.0]);
    // The struct seam carries both halves.
    assert_eq!(
        titles,
        TitleColors {
            light: [31.0, 15.0, 0.0],
            dark: [255.0, 240.0, 224.0],
        }
    );
}

#[test]
fn constant_expression_is_exact_twelve() {
    // Probe: 0.12 * 100 === 12 EXACTLY in IEEE (the 2e-16 residue is far
    // below the half-ulp of 12) — the mirrored expression keeps the pins.
    assert!((K_TEXT_TINT * 100.0).to_bits() == 12.0_f64.to_bits());
    // And the blends at weight 12 reproduce the probe anchors through the
    // B084 blend directly (p = weight of rgb1: light = 12% accent + 88%
    // black).
    let titles = title_colors([255.0, 128.0, 0.0]);
    assert_eq!(titles.light[0], 31.0); // 255·0.12 = 30.599999999999998 → 31
}

#[test]
fn black_and_white_accent() {
    // Probe: [0, 0, 0] → light [0, 0, 0], dark [224, 224, 224]
    // (255·0.88 = 224.4 → 224).
    let black = title_colors([0.0, 0.0, 0.0]);
    assert_eq!(black.light, [0.0, 0.0, 0.0]);
    assert_eq!(black.dark, [224.0, 224.0, 224.0]);
    // Probe: [255, 255, 255] → light [31, 31, 31], dark [255, 255, 255].
    let white = title_colors([255.0, 255.0, 255.0]);
    assert_eq!(white.light, [31.0, 31.0, 31.0]);
    assert_eq!(white.dark, [255.0, 255.0, 255.0]);
}

#[test]
fn probe_family_values() {
    // Probe: [128, 128, 128] → light [15, 15, 15] (15.36 → 15), dark
    // [240, 240, 240] (15.36 + 224.4 = 239.76 → 240).
    let mid = title_colors([128.0, 128.0, 128.0]);
    assert_eq!(mid.light, [15.0, 15.0, 15.0]);
    assert_eq!(mid.dark, [240.0, 240.0, 240.0]);
    // Probe: [30, 60, 90] → light [4, 7, 11] (3.6→4, 7.2→7, 10.8→11),
    // dark [228, 232, 235] (228.0, 231.6→232, 235.2→235).
    let probe = title_colors([30.0, 60.0, 90.0]);
    assert_eq!(probe.light, [4.0, 7.0, 11.0]);
    assert_eq!(probe.dark, [228.0, 232.0, 235.0]);
}

#[test]
fn domain_integer_valued_and_bounded() {
    // Over the accent corners and midpoints every channel is integer-
    // valued (js_round) and inside [0, 255] for in-domain accents.
    let accents: [[f64; 3]; 6] = [
        [0.0, 0.0, 0.0],
        [255.0, 255.0, 255.0],
        [255.0, 0.0, 0.0],
        [0.0, 255.0, 0.0],
        [0.0, 0.0, 255.0],
        [127.0, 128.0, 129.0],
    ];
    for accent in accents {
        let t = title_colors(accent);
        for v in t.light.iter().chain(t.dark.iter()) {
            assert!(v.fract() == 0.0, "v={v}");
            assert!((0.0..=255.0).contains(v), "v={v}");
        }
    }
}

#[test]
fn purity_and_half_independence() {
    for _ in 0..3 {
        let t = title_colors([255.0, 128.0, 0.0]);
        assert_eq!(t.light, [31.0, 15.0, 0.0]);
        assert_eq!(t.dark, [255.0, 240.0, 224.0]);
    }
    // light ≠ dark for a non-midpoint accent (the two blends target 0 and
    // 255).
    let t = title_colors([100.0, 100.0, 100.0]);
    assert_ne!(t.light, t.dark);
    // The struct is Copy: halves survive duplication.
    let copied = t;
    assert_eq!(copied.light, t.light);
}

#[test]
fn monotone_channel_response() {
    // Each channel responds monotonically to its accent channel at the
    // 12% weight: raising an accent component never lowers the light
    // blend's output (0.12 ≥ 0 slope; the js_round steps are monotone).
    let base = title_colors([0.0, 0.0, 0.0]);
    let high = title_colors([255.0, 0.0, 0.0]);
    assert!(high.light[0] > base.light[0]); // 31 > 0
    assert_eq!(high.light[1], base.light[1]); // untouched channel 0 → 0
    assert_eq!(high.light[2], base.light[2]);
    let dark_low = title_colors([0.0, 0.0, 0.0]);
    let dark_high = title_colors([255.0, 0.0, 0.0]);
    // [255,0,0] dark[0] = 255·0.12 + 255·0.88 = 255; base dark[0] = 224.4
    // → 224 (probe4 pins).
    assert_eq!(dark_high.dark[0], 255.0);
    assert_eq!(dark_low.dark[0], 224.0);
}

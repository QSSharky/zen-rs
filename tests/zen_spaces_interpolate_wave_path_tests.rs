// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.

// Clean-room unit under test: `interpolateWavePath` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2508` (Q2511): LINE/SINE
// blend with M/C Y-interpolation around referenceY=27.3, L VERBATIM
// quirk, inclusive thresholds, `.trim()`. The `forEach` lambda
// (:2523 — Q2512) closes by this covering-method port (B079 mechanism:
// lambda-body tests belong to the covering method; FINDINGS B093).
// Probe pins (/tmp/opencode/b093_probe.js E/T/I/N-series, Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{interpolate_wave_path, WavePoint, K_WAVE_REFERENCE_Y};

const LINE: &str = "M 0 27.3 L 100 27.3";
const SINE: &str = "M 0 27.3 C 33 0 66 54.6 100 27.3";

fn pts() -> Vec<WavePoint> {
    vec![
        WavePoint::M { x: 0.0, y: 27.3 },
        WavePoint::C {
            x1: 33.0,
            y1: 0.0,
            x2: 66.0,
            y2: 54.6,
            x: 100.0,
            y: 27.3,
        },
        WavePoint::L { x: 100.0, y: 40.0 },
    ]
}

#[test]
fn unit_empty_points_branch() {
    // Probe E1/E2/E4: empty point set → the raw progress < 0.5 ? LINE :
    // SINE mirror; -0 < 0.5 → LINE.
    assert_eq!(interpolate_wave_path(LINE, SINE, &[], 0.3), LINE);
    assert_eq!(interpolate_wave_path(LINE, SINE, &[], 0.7), SINE);
    assert_eq!(interpolate_wave_path(LINE, SINE, &[], -0.0), LINE);
}

#[test]
fn branch_thresholds_inclusive() {
    // Probe T1–T5: the thresholds are INCLUSIVE — 0.001 → LINE (≤),
    // 0.999 → SINE (≥); outside the open interval the raw paths return.
    let p = pts();
    assert_eq!(interpolate_wave_path(LINE, SINE, &p, 0.0), LINE);
    assert_eq!(interpolate_wave_path(LINE, SINE, &p, 0.001), LINE);
    assert_eq!(interpolate_wave_path(LINE, SINE, &p, 0.999), SINE);
    assert_eq!(interpolate_wave_path(LINE, SINE, &p, 1.0), SINE);
    assert_eq!(interpolate_wave_path(LINE, SINE, &p, -1.0), LINE);
}

#[test]
fn branch_interpolation_m_and_c() {
    // Probe I1/I2/N4: M/C Y-coordinates interpolate around 27.3 (t=0.5:
    // 0→13.65, 54.6→40.95; t=0.25: 20.475/34.125); X verbatim.
    let p = pts();
    assert_eq!(
        interpolate_wave_path(LINE, SINE, &p, 0.5),
        "M 0 27.3 C 33 13.65 66 40.95 100 27.3 L 100 40"
    );
    assert_eq!(
        interpolate_wave_path(LINE, SINE, &p, 0.25),
        "M 0 27.3 C 33 20.475 66 34.125 100 27.3 L 100 40"
    );
    let c_only = vec![WavePoint::C {
        x1: 33.0,
        y1: 0.0,
        x2: 66.0,
        y2: 54.6,
        x: 100.0,
        y: 27.3,
    }];
    assert_eq!(
        interpolate_wave_path(LINE, SINE, &c_only, 0.5),
        "C 33 13.65 66 40.95 100 27.3"
    );
    // Probe N6: the anchor identity — referenceY maps to itself.
    assert_eq!(K_WAVE_REFERENCE_Y + (0.0 - K_WAVE_REFERENCE_Y) * 0.5, 13.65);
}

#[test]
fn branch_l_verbatim_quirk() {
    // Probe I1/N3: the QUIRK — the L case prints the RAW y (NO
    // interpolation): at t=0.5 the L y stays 40 while M/C y's move;
    // integer coordinates render bare ("12", "100").
    let p = pts();
    assert_eq!(
        interpolate_wave_path(LINE, SINE, &p, 0.5),
        "M 0 27.3 C 33 13.65 66 40.95 100 27.3 L 100 40"
    );
    let ints = vec![
        WavePoint::M { x: 12.0, y: 27.3 },
        WavePoint::L { x: 100.0, y: 27.3 },
    ];
    assert_eq!(
        interpolate_wave_path(LINE, SINE, &ints, 0.5),
        "M 12 27.3 L 100 27.3"
    );
}

#[test]
fn edge_special_progress_values() {
    // Probe E3: NaN < 0.5 is false → the EMPTY branch returns SINE.
    // Probe I3: NaN progress in a NON-empty set leaks through the
    // interpolation (every interpolated y prints "NaN"; the L segment
    // stays verbatim) — NaN <= 0.001 / >= 0.999 are both false.
    assert_eq!(interpolate_wave_path(LINE, SINE, &[], f64::NAN), SINE);
    let p = pts();
    assert_eq!(
        interpolate_wave_path(LINE, SINE, &p, f64::NAN),
        "M 0 NaN C 33 NaN 66 NaN 100 NaN L 100 40"
    );
}

#[test]
fn domain_number_formatting() {
    // Probe N1: shortest round-trip rendering agrees between JS String
    // and Rust Display on the in-domain value (0.1+0.2).
    let n1 = vec![WavePoint::M {
        x: 0.1 + 0.2,
        y: 10.0,
    }];
    assert_eq!(
        interpolate_wave_path(LINE, SINE, &n1, 0.5),
        "M 0.30000000000000004 18.65"
    );
    // Probe N2 — DOMAIN-LIMIT DIVERGENCE PINNED (js_number_to_string
    // doc, paint_pipeline.rs:28): OUTSIDE [1e-6, 1e21) JS String(1e-7)
    // = "1e-7" (exponential) while Rust Display stays decimal → the Rust
    // port prints "0.0000001" (FINDINGS B093; the helper is the single
    // source — no private copy).
    let n2 = vec![WavePoint::L { x: 5.0, y: 1e-7 }];
    assert_eq!(interpolate_wave_path(LINE, SINE, &n2, 0.5), "L 5 0.0000001");
    // Probe N5: trailing space per segment, final trim — no leading
    // space, no trailing space between/after segments.
    let n5 = vec![
        WavePoint::M { x: 1.0, y: 0.0 },
        WavePoint::M { x: 2.0, y: 54.6 },
    ];
    assert_eq!(
        interpolate_wave_path(LINE, SINE, &n5, 0.5),
        "M 1 13.65 M 2 40.95"
    );
}

#[test]
fn purity_determinism() {
    // Repeated identical calls → identical results (pure over the
    // caller-owned state parameters).
    let p = pts();
    for _ in 0..3 {
        assert_eq!(
            interpolate_wave_path(LINE, SINE, &p, 0.5),
            "M 0 27.3 C 33 13.65 66 40.95 100 27.3 L 100 40"
        );
        assert_eq!(interpolate_wave_path(LINE, SINE, &[], 0.5), SINE);
    }
}

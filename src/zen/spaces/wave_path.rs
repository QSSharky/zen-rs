// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Wave-path family of `ZenGradientGenerator.mjs` (B093 cluster Q2511):
//! the sine-wave path interpolation (`interpolateWavePath` :2508 — a
//! PRIVATE method reading the `#linePath` :185 / `#sinePath` :186 /
//! `#sinePoints` :188 class-field state; the caller-owned-state
//! convention (B089 `recalculateDots` / B092 `editingWorkspaceId`
//! precedents) passes them as parameters). The `WavePoint` enum is the
//! shared data shape of the parsed path points — `parseSinePath`
//! (Q2395 :101, queued) produces `Vec<WavePoint>`; the discriminants
//! mirror the `p.type` string switch (:2524-2540). The `forEach` lambda
//! (:2523 — Q2512) closes by THIS port (B079 mechanism: lambda-body
//! tests belong to the covering method; FINDINGS B093 record).

use super::paint_pipeline::js_number_to_string;

/// `referenceY` (`ZenGradientGenerator.mjs:2511` — the local literal:
/// the interpolation anchor for the M/C Y-coordinates; the X-coordinates
/// pass through verbatim).
pub const K_WAVE_REFERENCE_Y: f64 = 27.3;

/// One parsed point of a sine-wave SVG path — the mirror of the
/// `{ x, y, type }` / `{ x1, y1, x2, y2, x, y, type }` objects pushed by
/// `parseSinePath` (`ZenGradientGenerator.mjs:101`, Q2395 — queued; the
/// enum is the shared data shape both sides consume). Discriminants
/// `M` / `C` / `L` mirror the `p.type` switch cases (:2525/:2530/:2537);
/// the C payload keeps the JS field names (x1/y1/x2/y2/x/y).
#[derive(Debug, Clone, PartialEq)]
pub enum WavePoint {
    M {
        x: f64,
        y: f64,
    },
    C {
        x1: f64,
        y1: f64,
        x2: f64,
        y2: f64,
        x: f64,
        y: f64,
    },
    L {
        x: f64,
        y: f64,
    },
}

/// `interpolateWavePath` (`ZenGradientGenerator.mjs:2508`, Q2511) — the
/// private `#interpolateWavePath(progress)`: blends the straight LINE and
/// sine SINE wave paths point-by-point at `progress` t ∈ (0.001, 0.999).
/// Probe pins (/tmp/opencode/b093_probe.js E/T/I/N-series, Node v24
/// host-language reimplementation over the original body; NOT
/// original-code runs):
/// - EMPTY points (:2512-2514): `progress < 0.5 ? line : sine` — E1
///   0.3 → LINE; E2 0.7 → SINE; E3 NaN → SINE (NaN < 0.5 is false);
///   E4 -0 → LINE.
/// - THRESHOLDS (:2515-2520) INCLUSIVE: T2 0.001 → LINE (≤), T3 0.999 →
///   SINE (≥); T1 0 / T5 -1 → LINE; T4 1 → SINE.
/// - M/C interpolate the Y-coordinates around `referenceY = 27.3`; the
///   X-coordinates pass through VERBATIM; I1 t=0.5 → "M 0 27.3 C 33
///   13.65 66 40.95 100 27.3 L 100 40"; I2 t=0.25 → "M 0 27.3 C 33
///   20.475 66 34.125 100 27.3 L 100 40".
/// - QUIRK (:2537-2539): the `L` case is VERBATIM — `L ${p.x} ${p.y} `
///   prints the RAW y, NO interpolation (I1: "L 100 40" at t=0.5 — the
///   L y stays 40 while the M/C y's move). Documented, NOT fixed.
/// - Each segment ends with a trailing space; the result is `.trim()`ed
///   (:2542 — JS trim ≡ Rust trim on the numeric domain); N5 two M's →
///   "M 1 13.65 M 2 40.95" (no leading space, trailing trimmed).
/// - NaN in a NON-empty point set leaks through the interpolation
///   (:2526/:2531-2533): I3 → "M 0 NaN C 33 NaN 66 NaN 100 NaN L 100
///   40" (the L segment stays verbatim).
///
/// NUMBER FORMATTING: the template literals `${p.x}` etc. are JS
/// `String(x)` — mirrored by `js_number_to_string` (paint_pipeline.rs:35,
/// pub(crate) since B093 — the B091 `js_to_fixed` single-source
/// precedent). DOMAIN LIMIT (documented at the helper): outside
/// [1e-6, 1e21) JS switches to exponential notation while Rust `Display`
/// stays decimal — probe N2 pins the divergence (JS "1e-7" vs Rust
/// "0.0000001"; the wave-path domain CAN leave it — FINDINGS B093).
/// N1 0.1+0.2 → "0.30000000000000004" (shortest round-trip — Rust
/// `Display` agrees on the in-domain values).
pub fn interpolate_wave_path(
    line_path: &str,
    sine_path: &str,
    sine_points: &[WavePoint],
    progress: f64,
) -> String {
    // JS: if (this.#sinePoints.length === 0) {
    //       return progress < 0.5 ? linePath : sinePath;
    //     }
    if sine_points.is_empty() {
        return if progress < 0.5 {
            line_path.to_string()
        } else {
            sine_path.to_string()
        };
    }
    // JS: if (progress <= 0.001) { return linePath; }
    if progress <= 0.001 {
        return line_path.to_string();
    }
    // JS: if (progress >= 0.999) { return sinePath; }
    if progress >= 0.999 {
        return sine_path.to_string();
    }
    // JS: const t = progress;
    let t = progress;
    // JS: let newPathData = ""; this.#sinePoints.forEach(p => { switch ... })
    // — the per-segment strings (each with its trailing space) collected
    // in order (the overlay_layers Vec+push(format!) style), then joined.
    let mut segments: Vec<String> = Vec::new();
    for p in sine_points {
        match p {
            // JS case "M": const interpolatedY = referenceY + (p.y -
            // referenceY) * t; newPathData += `M ${p.x} ${interpolatedY} `;
            WavePoint::M { x, y } => {
                let interpolated_y = K_WAVE_REFERENCE_Y + (y - K_WAVE_REFERENCE_Y) * t;
                segments.push(format!(
                    "M {} {} ",
                    js_number_to_string(*x),
                    js_number_to_string(interpolated_y)
                ));
            }
            // JS case "C": the y1/y2/y interpolated, x1/x2/x verbatim;
            // `C ${p.x1} ${y1} ${p.x2} ${y2} ${p.x} ${y} `.
            WavePoint::C {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                let y1i = K_WAVE_REFERENCE_Y + (y1 - K_WAVE_REFERENCE_Y) * t;
                let y2i = K_WAVE_REFERENCE_Y + (y2 - K_WAVE_REFERENCE_Y) * t;
                let yi = K_WAVE_REFERENCE_Y + (y - K_WAVE_REFERENCE_Y) * t;
                segments.push(format!(
                    "C {} {} {} {} {} {} ",
                    js_number_to_string(*x1),
                    js_number_to_string(y1i),
                    js_number_to_string(*x2),
                    js_number_to_string(y2i),
                    js_number_to_string(*x),
                    js_number_to_string(yi)
                ));
            }
            // JS case "L": `L ${p.x} ${p.y} ` — VERBATIM, the y is NOT
            // interpolated (the I1 pin: "L 100 40" at t=0.5).
            WavePoint::L { x, y } => {
                segments.push(format!(
                    "L {} {} ",
                    js_number_to_string(*x),
                    js_number_to_string(*y)
                ));
            }
        }
    }
    // JS: return newPathData.trim();
    segments.join("").trim().to_string()
}

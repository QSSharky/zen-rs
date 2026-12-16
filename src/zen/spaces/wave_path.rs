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
//! (Q2395 :101 — DONE B098 as `parse_sine_path` in THIS module) produces
//! `Vec<WavePoint>`; the discriminants mirror the `p.type` string
//! switch (:2524-2540). The `forEach` lambda (:2523 — Q2512) closes by
//! THIS port (B079 mechanism: lambda-body tests belong to the covering
//! method; FINDINGS B093 record).

use super::paint_pipeline::js_number_to_string;

/// `referenceY` (`ZenGradientGenerator.mjs:2511` — the local literal:
/// the interpolation anchor for the M/C Y-coordinates; the X-coordinates
/// pass through verbatim).
pub const K_WAVE_REFERENCE_Y: f64 = 27.3;

/// One parsed point of a sine-wave SVG path — the mirror of the
/// `{ x, y, type }` / `{ x1, y1, x2, y2, x, y, type }` objects pushed by
/// `parseSinePath` (`ZenGradientGenerator.mjs:101`, Q2395 — DONE B098 as
/// `parse_sine_path` in THIS module; the enum is the shared data shape
/// both sides consume). Discriminants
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

/// `parseSinePath` (`ZenGradientGenerator.mjs:101`, Q2395) — the
/// module-level sine-path PARSER: scans `pathStr` for the
/// `[MCL]\s*[\d\s.\-,]+` commands (global match), splits each command
/// into coordinates and pushes `WavePoint`s (the shared data shape).
/// Probe pins (/tmp/opencode/b098_probe.js R1–R6 raw-engine + P1–P13
/// mirror; Node v24 host-language reimplementation; NOT original-code
/// runs):
/// - R1/P1: no match ("" / "abc" / bare "M" / lowercase "m1,2") →
///   null → the EMPTY point list.
/// - R2/P7 QUIRK: a whitespace-only run DOES match ("M " / "L ") —
///   trim leaves "" → split yields ONE empty token → Number("") === 0
///   → coords [0] → the y-coordinate is UNDEFINED (P7 pin) — the
///   WavePoint mirror represents undefined as NaN (the consumer
///   interpolate_wave_path only does arithmetic — undefined and NaN
///   poison every operation identically; FINDINGS B098 documents the
///   representation choice).
/// - R3/P6 QUIRK: leading/trailing separator runs yield EMPTY tokens
///   → Number("") === 0: "M10," → [10, 0]; "M,,20" → [0, 20].
/// - P5 QUIRK: the C length guard counts the empty tokens — a
///   TRAILING comma makes "C1,2,3,4,5,6," a 7-token list →
///   7 % 6 ≠ 0 → the command is SKIPPED entirely.
/// - R4/P8: the Number grammar — "" → 0; "-" / "." / "1.2.3" → NaN;
///   "5." → 5; ".5" → 0.5.
/// - R5/P9: "-0" is negative zero; a 400-digit integer OVERFLOWS to
///   ±Infinity (the Rust mirror reproduces BOTH — the shape-validated
///   parse Err branch maps to ±INFINITY).
/// - R6/P10b QUIRK: consecutive command letters — "ML3,4" scans M
///   (no class run → no match), then L takes the run → [L].
/// - P10/P11: command order preserved; junk stops the class run
///   ("M10,20abc" → [10, 20]); "M1,2L3,4M5,6" → three points in order.
/// - P12/P13: pure — a fresh list per call, deep-equal repeats; long
///   junk input terminates (total).
///
/// SEAMS: none — a pure string→Vec<WavePoint> parser (the
/// module-level `function parseSinePath` — no `this`, no DOM, no FFI).
/// The `#sinePoints = parseSinePath(this.#sinePath)` field
/// initializer (:188) is caller-side state (the B089/B092
/// caller-owned convention).
pub fn parse_sine_path(path_str: &str) -> Vec<WavePoint> {
    // JS: const points = [];
    let mut points: Vec<WavePoint> = Vec::new();
    // JS: const commands = pathStr.match(/[MCL]\s*[\d\s.\-,]+/g);
    let commands = command_matches(path_str);
    // JS: if (!commands) { return points; } — null ≡ no match; the
    // early return yields the SAME empty list the initializer made.
    if commands.is_empty() {
        return points;
    }
    // JS: commands.forEach(command => { ... }) — in order.
    for command in &commands {
        // JS: const type = command.charAt(0); — the matcher guarantees
        // the first char ∈ {M, C, L} (ASCII — one byte), so
        // `command[1..]` is a char boundary by construction; the
        // `continue` arm is unreachable (total, no unwrap).
        let type_char = match command.chars().next() {
            Some(c) => c,
            None => continue,
        };
        // JS: const coordsStr = command.slice(1).trim();
        let coords_str = js_trim(&command[1..]);
        // JS: const coords = coordsStr.split(/[\s,]+/).map(Number);
        // The split mirror yields ≥1 token for ANY input (an empty
        // string splits into ONE empty token — R3) — coords[0] is
        // ALWAYS defined (the P6/P7 pins).
        let coords: Vec<f64> = split_js_separated(coords_str)
            .iter()
            .map(|token| js_number(token))
            .collect();
        // JS: switch (type) { case "M": ... case "C": ... case "L": ... }
        // (no default arm — unreachable for the matched letters).
        match type_char {
            // JS: points.push({ x: coords[0], y: coords[1], type: "M" });
            'M' => points.push(WavePoint::M {
                x: coords[0],
                // coords[1] can be UNDEFINED (length-1 coords — the
                // P7 "M " / "M 5" pins): undefined ≡ NaN in the mirror.
                y: coords.get(1).copied().unwrap_or(f64::NAN),
            }),
            // JS: case "C":
            //       if (coords.length >= 6 && coords.length % 6 === 0) {
            //         for (let i = 0; i < coords.length; i += 6) { push }
            //       }
            //       break;
            // (the guard form — the clippy collapsible_match collapse:
            // a non-guard C falls through to the no-op arm, exactly the
            // JS skip; `is_multiple_of` ≡ `% 6 == 0`.)
            'C' if coords.len() >= 6 && coords.len().is_multiple_of(6) => {
                // len % 6 == 0 → every chunk is EXACTLY 6 long — the
                // chunk indexing is proven in-bounds.
                for chunk in coords.chunks(6) {
                    points.push(WavePoint::C {
                        x1: chunk[0],
                        y1: chunk[1],
                        x2: chunk[2],
                        y2: chunk[3],
                        x: chunk[4],
                        y: chunk[5],
                    });
                }
            }
            // JS: points.push({ x: coords[0], y: coords[1], type: "L" });
            'L' => points.push(WavePoint::L {
                x: coords[0],
                // The P7 "L " pin: coords[1] undefined ≡ NaN.
                y: coords.get(1).copied().unwrap_or(f64::NAN),
            }),
            _ => {}
        }
    }
    // JS: return points;
    points
}

/// The `[MCL]\s*[\d\s.\-,]+` global-match mirror (Q2395 :103). `\s*`
/// is SUBSUMED by the class run: whitespace belongs to BOTH classes,
/// so the greedy `\s*` backtracks one space into `[\d\s.\-,]+` — the
/// net effect is `[MCL]` + the MAXIMAL run of class chars (run ≥ 1;
/// the R2/R6 pins). Scan: on a miss at a letter the engine advances
/// one char; on a match it resumes AFTER the match.
fn command_matches(s: &str) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out: Vec<String> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if matches!(chars[i], 'M' | 'C' | 'L') {
            let mut j = i + 1;
            while j < chars.len() && is_command_class_char(chars[j]) {
                j += 1;
            }
            if j > i + 1 {
                out.push(chars[i..j].iter().collect());
                i = j;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// One char of the `[MCL]\s*[\d\s.\-,]+` class: an ASCII digit (the
/// JS `\d`), JS whitespace, `.` `,` `-` (the verbatim class members).
fn is_command_class_char(c: char) -> bool {
    is_js_space(c) || c.is_ascii_digit() || matches!(c, '.' | ',' | '-')
}

/// The EXACT ECMAScript `\s` set (WhiteSpace ∪ LineTerminator ∪
/// ZWNBSP): \t \n \v \f \r space, U+00A0, U+1680, U+2000–U+200A,
/// U+2028, U+2029, U+202F, U+205F, U+3000, U+FEFF. NOTE: Rust's
/// `char::is_whitespace` DIVERGES on three members — it misses \v
/// (U+000B) and U+FEFF (not a Unicode White_Space) and ADDS U+0085
/// (NEL — a Unicode White_Space but NOT in the JS set); the mirror
/// uses the exact set (the R2 pin covers the whitespace-run case).
fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// `String.prototype.trim` on the JS `\s` set (both ends).
fn js_trim(s: &str) -> &str {
    let no_lead = s.trim_start_matches(|c: char| is_js_space(c));
    no_lead.trim_end_matches(|c: char| is_js_space(c))
}

/// The `split(/[\s,]+/)` mirror (Q2395 :110 — the R3 pins): maximal
/// separator runs are ONE boundary; a LEADING run yields an empty
/// FIRST token; a TRAILING run an empty LAST token; an EMPTY input
/// yields ONE empty token (the coords[0]-always-defined invariant).
fn split_js_separated(s: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut in_run = false;
    for c in s.chars() {
        if is_js_space(c) || c == ',' {
            if !in_run {
                parts.push(std::mem::take(&mut cur));
                in_run = true;
            }
        } else {
            cur.push(c);
            in_run = false;
        }
    }
    parts.push(cur);
    parts
}

/// The `Number(token)` mirror for the token grammar the parser can
/// produce (digits, `.`, `-` only — the R4/R5 pins): the empty token
/// is 0; the shape must be an optional single `-`, digits with AT MOST
/// one `.` and ≥1 digit — anything else ("-" / "." / "1.2.3" / "5-")
/// is NaN; a shape-valid magnitude that overflows f64 maps to
/// ±INFINITY (the JS Infinity — the parse Err branch).
fn js_number(token: &str) -> f64 {
    // JS: Number("") === 0.
    if token.is_empty() {
        return 0.0;
    }
    let (negative, body) = match token.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, token),
    };
    let mut seen_dot = false;
    let mut digits = 0;
    for c in body.chars() {
        if c == '.' {
            if seen_dot {
                return f64::NAN;
            }
            seen_dot = true;
        } else if c.is_ascii_digit() {
            digits += 1;
        } else {
            return f64::NAN;
        }
    }
    if digits == 0 {
        return f64::NAN;
    }
    // Shape-validated decimal: the parse succeeds for every in-range
    // value; an Err can only be the f64 overflow → ±Infinity (R5).
    match token.parse::<f64>() {
        Ok(value) => value,
        Err(_) => {
            if negative {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            }
        }
    }
}

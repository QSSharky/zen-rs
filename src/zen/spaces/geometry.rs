// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Geometry family of `ZenGradientGenerator.mjs` (B086 cluster Q2425,
//! Q2433, Q2434, Q2460): the pointer-position helpers of the theme-picker
//! gradient editor. All four are named units captured by the audit (two
//! nested function declarations at :1065/:1072 and a `const wrap = angle
//! => {...}` arrow at :1583 — named DEFINITIONS, not lambda call sites),
//! all NO DOM/FFI (queue columns dom=no ffi=no): the `{x, y}` position
//! objects resolve to `[f64; 2]` seams, the rounding goes through the
//! B084 `js_round` (JS `Math.round` semantics, shared crate-wide). JS
//! builtin semantics (`JSON.stringify` number/null rules, `Math.atan2`,
//! `%` sign semantics, the wrap loop's termination regime) pinned by local
//! host-language probes (Node v24, NOT original-code runs).

use super::color_compositing::js_round;

/// `getJSONPos` (`ZenGradientGenerator.mjs:822`, Q2425):
/// `JSON.stringify({ x: Math.round(x), y: Math.round(y) })`. The rounding
/// is the B084 `js_round` (ties toward +∞; a result in `[-0.5, 0)` is
/// NEGATIVE zero). JSON number rules (probe pins): rounded values are
/// integer-valued → plain digits (`73.5` → `74`, `59.2` → `59`); NEGATIVE
/// ZERO serialises as `0` (JSON.stringify(-0) = "0"); NaN and ±Infinity
/// serialise as `null`. Key order is the insertion order `x`, `y`; no
/// spaces. Domain limit: at `1e21` JS switches to exponential form
/// (`"1e+21"`) while Rust `Display` stays decimal — recorded, the
/// pointer-position domain never approaches it (screen coordinates).
pub fn get_jsonpos(x: f64, y: f64) -> String {
    let nx = js_round(x);
    let ny = js_round(y);
    format!("{{\"x\":{},\"y\":{}}}", json_number(nx), json_number(ny))
}

/// The JSON.stringify number rendering of an integer-valued rounded
/// coordinate: non-finite → `null`; both zeros → `0` (no sign); otherwise
/// Rust `Display` (integer digits, matching JSON.stringify for the
/// pointer-position domain; see `get_jsonpos` for the `1e21` limit).
fn json_number(x: f64) -> String {
    if !x.is_finite() {
        return "null".to_string();
    }
    if x == 0.0 {
        return "0".to_string();
    }
    format!("{}", x)
}

/// `getAngleFromPosition` (`ZenGradientGenerator.mjs:1065`, Q2433): the
/// nested helper `Math.atan2(deltaY, deltaX) * (180 / Math.PI)` then
/// `(angle + 360) % 360`. Rust `%` has the SAME sign semantics as JS `%`
/// (fmod, sign of the dividend), and `180 / Math.PI` is the same IEEE
/// division — the pipeline is bit-identical GIVEN the same atan2 bits.
/// `atan2` itself may diverge by ulps between V8 and glibc (B081 rule):
/// probe pins — (1,0)→0, (0,1)→90, (−1,0)→180, (0,−1)→270, (0,0)→0,
/// (−1,−1)→225, (1,1)→45, (2,1)→26.565051177077976, (4,−14)→285.94539590092285
/// (via centre (1,2)). NaN delta → NaN; (Inf, 0) → 0 (atan2(0, Inf) = 0);
/// a tiny angle is ABSORBED by +360 and `% 360` returns 0 (probe:
/// (1e308, 1) → 0). The `{x, y}` position objects resolve to `[x, y]`
/// seams.
pub fn get_angle_from_position(position: [f64; 2], center_position: [f64; 2]) -> f64 {
    let delta_x = position[0] - center_position[0];
    let delta_y = position[1] - center_position[1];
    let angle = delta_y.atan2(delta_x) * (180.0 / std::f64::consts::PI);
    (angle + 360.0) % 360.0
}

/// `getDistanceFromCenter` (`ZenGradientGenerator.mjs:1072`, Q2434): the
/// nested helper `Math.sqrt(deltaX * deltaX + deltaY * deltaY)` — plain
/// Euclidean distance; `sqrt` is IEEE-correctly-rounded in both hosts, so
/// the result is bit-identical (probe pins: (3,4)→5, (−3,−4)→5,
/// (4,−14)→14.560219778561036 via centre (1,2), (0.1,0.2)→0.223606797749979).
/// NaN delta → NaN; overflow inside the squares → Infinity (probe:
/// (1e200, 1) → Infinity).
pub fn get_distance_from_center(position: [f64; 2], center_position: [f64; 2]) -> f64 {
    let delta_x = position[0] - center_position[0];
    let delta_y = position[1] - center_position[1];
    (delta_x * delta_x + delta_y * delta_y).sqrt()
}

/// `wrap` (`ZenGradientGenerator.mjs:1583`, Q2460): the arrow helper
/// folding an angle difference into `(−π, π]` by REPEATED subtraction of
/// `2 * Math.PI` — the loop IS the semantics (probe pins: π→π and −π→−π
/// EXACT (strict comparisons keep the boundaries), 2π→0, 3π→π, 4π→0,
/// 10→−2.5663706143591725, −10→2.5663706143591725, 100→−0.5309649148734152,
/// 1000→0.9735361584480913, NaN→NaN — both comparisons false).
/// `2 * Math.PI` is the same double as Rust `2.0 * PI` (6.283185307179586)
/// and every step is an IEEE subtraction, so the iteration is
/// bit-identical to V8. TERMINATION REGIME (faithful, recorded): the loop
/// stalls when `ulp(|angle|) ≥ 2π`, i.e. `|angle| ≥ 2^55` — there
/// `angle ∓ 2π == angle` and BOTH hosts loop forever (probe: the JS
/// original hangs on 1e300); practically the iteration count `|angle| /
/// 2π` makes `|angle| ≳ 1e11` take minutes. The original calls wrap on
/// radian DIFFERENCES (small), never near the regime. ±Infinity: `Inf >
/// π` stays `Inf` after the subtraction — same infinite loop in both
/// hosts; NOT tested (a hanging test is not a test).
pub fn wrap(angle: f64) -> f64 {
    let mut angle = angle;
    let two_pi = 2.0 * std::f64::consts::PI;
    while angle > std::f64::consts::PI {
        angle -= two_pi;
    }
    while angle < -std::f64::consts::PI {
        angle += two_pi;
    }
    angle
}

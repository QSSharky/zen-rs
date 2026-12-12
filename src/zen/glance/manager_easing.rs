// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Easing helpers of the glance open/close animation
//! (`src/zen/glance/ZenGlanceManager.mjs`, queue Q0987 `easeOutCubic`,
//! Q0988 `springEase`).
//!
//! Original observation: both are in-file functions declared inside the same
//! animation-sequence method. `easeOutCubic` (`:856-858`):
//! `function easeOutCubic(t) { return 1 - Math.pow(1 - t, 6); }` — captures
//! nothing, modeled as a free function. RECORDED: the name says "Cubic" but
//! the observed exponent is `6` (a sixth-power ease, not a cube); the model
//! keeps the observed exponent — the name is not "fixed".
//!
//! `springEase` (`:861-863`): `function springEase(x) { return
//! openingSpring[Math.round(x * (openingSpring.length - 1))]; }` — captures
//! `openingSpring` (`:860`: `const openingSpring = this.#openingSpring().progress;`),
//! a `number[]` of evenly spaced spring samples (doc `:935`). The producer
//! `#openingSpring()` (`:919-928`, private method — IS a queue position
//! Q1189, corrected B033: the earlier "NOT a queue position" note predates
//! the current audit numbering; private `#`-methods ARE captured) reads
//! host state (`gZenUIManager.springProgress(...)`, `Services` side):
//! the samples are injected as `&[f64]`, never fabricated or recomputed.
//!
//! JS `Math.round` fidelity for `springEase` (recorded, verified in
//! reasoning): ECMA-262 `Math.round(x)` is `floor(x + 0.5)` for finite x
//! (with `Math.round(-0.5) = -0.0`, index-equivalent to `0`), `NaN` for NaN.
//! Rust's saturating `as usize` casts would map NaN and negatives to `0`
//! (wrong — JS array indexing yields `undefined` there), so an explicit NaN
//! guard and a negative-index guard model the JS side. `spring.len() - 1`
//! is computed in `f64` — an empty spring gives `-1.0` (JS `length - 1 = -1`)
//! without a `usize` underflow panic.
//!
//! Observed caller: `:868` (`eased = direction === "opening" ?
//! springEase(progress) : easeOutCubic(progress);` with
//! `progress = i / steps`) — a separate position; `direction`/`steps` are
//! host state, not fabricated.

/// Sixth-power ease-out (`easeOutCubic`, `ZenGlanceManager.mjs:856-858`).
///
/// `1 - Math.pow(1 - t, 6)` — the observed exponent is `6` despite the
/// "Cubic" name (recorded; the name is kept verbatim as the queue position).
/// `powi(6)` and libm `Math.pow(·, 6)` can differ in the last ulp for
/// non-exact bases (recorded; the observed caller passes `i / steps` ratios).
#[must_use]
pub fn ease_out_cubic(t: f64) -> f64 {
    1.0 - (1.0 - t).powi(6)
}

/// Spring-sample lookup (`springEase`, `ZenGlanceManager.mjs:861-863`).
///
/// `spring[Math.round(x * (spring.length - 1))]` — the sample array is the
/// injected host state (see module docs). Out-of-range or NaN results model
/// JS `undefined` as `None`: JS array indexing with a negative index, an
/// index `>= length`, or `NaN` yields `undefined`; Rust's saturating casts
/// would silently produce index `0` without the guards below.
#[must_use]
pub fn spring_ease(spring: &[f64], x: f64) -> Option<f64> {
    // `openingSpring.length - 1` in f64: an empty spring gives -1.0, as the
    // JS numeric subtraction does (no usize underflow).
    let last_index = (spring.len() as f64) - 1.0;
    let scaled = x * last_index;
    if scaled.is_nan() {
        // Math.round(NaN) = NaN; arr[NaN] = undefined. (Also reached via
        // Inf * 0 = NaN for a single-sample spring.)
        return None;
    }
    // Math.round for finite values: floor(x + 0.5) (half toward +Inf).
    let index = (scaled + 0.5).floor();
    if index < 0.0 {
        // Negative index (or -Inf): arr[negative] = undefined.
        return None;
    }
    // index >= len (and +Inf, which saturates in the cast) → None via get.
    spring.get(index as usize).copied()
}

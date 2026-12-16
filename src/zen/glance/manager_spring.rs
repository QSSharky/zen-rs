// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Spring-production and settle-softening family of the glance open
//! animation (`src/zen/glance/ZenGlanceManager.mjs`, queue Q1244-Q1249):
//! `openingVisualDuration` (`:907-912`), `openingSpring` (`:919-928`),
//! `softenSettle` (`:938-975`), `settling` (`:948-954`), `sampleAt`
//! (`:961-965`) and `calculateDistance` (`:984-988`).
//!
//! Host observations:
//! - `gZenUIManager.springVisualDuration` / `springProgress` are the
//!   ZenUIManager singleton calls. `springVisualDuration` is ALREADY
//!   ported (`src/zen/common/spring_ops.rs`, queue Q0791 DONE) and is
//!   reused directly; `springProgress` (queue Q0792, NOT_STARTED, s42)
//!   is the injected closure seam — its samples are host state, never
//!   fabricated. The singleton's `springProgress` is the SAME host
//!   function at both positions (`:235` inside `springVisualDuration`,
//!   `:920` direct) — one seam parameter serves both (probe P7a pins
//!   the call sequence `[[1000, 0.2], [ovd, 0.2]]`).
//! - `this.#GLANCE_ANIMATION_DURATION` is a `Services.prefs` field
//!   (`:43-45`, pref `zen.glance.animation-duration`) — host state: an
//!   `f64` parameter read by the caller (media-module convention).
//! - `GLANCE_OPEN_BOUNCE = 0.2` (`:10`) — VERBATIM module constant.
//! - `settling`/`sampleAt` are the `const` arrow functions inside
//!   `#softenSettle` (`:948`, `:961`) — the `manager_easing.rs`
//!   in-file-declaration precedent: ported as free functions;
//!   `settling` captures `arrival`/`blend` — modelled as parameters.
//! - Consumers: `.duration` at `:155`/`:775` and `.progress` at `:860`
//!   (both `SpringSample` members OBSERVED); the getter value at
//!   `:667`; `#calculateDistance` only at `:839` (the position objects
//!   are `{x, y, width, height}` literals — only `.x`/`.y` are read
//!   here, so the parameters decompose to scalars, the hash2/px-py
//!   convention).
//! - `calculateDistance` canonical name COLLIDES with the downloads
//!   module's METHOD (`src/zen/downloads/lib.rs:25`, `(i32, i32)`
//!   pairs) — canonical path, NO flat re-export (B089 invalidate
//!   precedent; the audit row records the collision, body-sim 0.42).
//!
//! Degenerate domains recorded, not chased: NaN spring values flow
//! through the JS-faithful arithmetic (`NaN >= 1` is false — the
//! `findIndex` mirror skips them; `value > 1` with NaN takes the else
//! branch); `Math.sqrt(Infinity)` = Infinity. No DOM, no FFI, no
//! command execution, no panic.

use crate::zen::common::spring_ops::{spring_visual_duration, SpringProgressSample};

/// The `GLANCE_OPEN_BOUNCE` module constant (`ZenGlanceManager.mjs:10`)
/// — VERBATIM `0.2` (bounce parameter of the spring family: 0 for no
/// overshoot, up to 1, per the `springProgress` JSDoc `:244`).
pub const GLANCE_OPEN_BOUNCE: f64 = 0.2;

/// The settle constants of `#softenSettle` (`:939-941`) — VERBATIM
/// literals (private: in-method originals).
const SETTLE_STRETCH: f64 = 2.2;
const SETTLE_OVERSHOOT: f64 = 0.5;
const SETTLE_BLEND: f64 = 0.35;

/// Full `springProgress` sample — the companion of the consumed-field
/// `SpringProgressSample` (`spring_ops.rs:19-32`, which records this
/// full shape for exactly this future position).
///
/// Observation: `#openingSpring` (`:919-928`) consumes BOTH members:
/// `spring.progress` (into `#softenSettle`, `:925`) and
/// `spring.duration` (pass-through, `:926`); the consumers read
/// `.duration` (`:155`, `:775`) and `.progress` (`:860`) by name.
#[derive(Debug, Clone, PartialEq)]
pub struct SpringSample {
    /// Evenly spaced spring samples, 0..1 at 120Hz spacing
    /// (JSDoc `:245-247`) — host state, injected.
    pub progress: Vec<f64>,
    /// Milliseconds the samples span — host state, injected.
    pub duration: f64,
}

/// Clean-room `openingVisualDuration` (the private getter,
/// `ZenGlanceManager.mjs:907-912`, Q1244). Delegates to the ALREADY
/// ported `spring_visual_duration` (Q0791 DONE) with the VERBATIM
/// `GLANCE_OPEN_BOUNCE`; the animation duration is the pref-driven
/// field parameter (host state). Probe P6: settleRatio 0.5 doubles the
/// duration; ratio 1 leaves it unchanged.
pub fn opening_visual_duration(
    glance_animation_duration: f64,
    spring_progress: impl FnOnce(f64, f64) -> SpringProgressSample,
) -> f64 {
    // JS: return gZenUIManager.springVisualDuration(
    //       this.#GLANCE_ANIMATION_DURATION,
    //       GLANCE_OPEN_BOUNCE
    //     );
    // The bounce is ALWAYS defined here (the verbatim constant) — the
    // `Option` of the Q0791 seam exists for its own position's default.
    spring_visual_duration(
        glance_animation_duration,
        Some(GLANCE_OPEN_BOUNCE),
        spring_progress,
    )
}

/// Clean-room `openingSpring` (the private method,
/// `ZenGlanceManager.mjs:919-928`, Q1245). The singleton seam is an
/// `impl Fn` — called TWICE per invocation (probe P7a: first
/// `(1000, 0.2)` inside `springVisualDuration` `:235`, then
/// `(openingVisualDuration, 0.2)` direct `:920`). The adapter closure
/// feeds the duration-only seam of the Q0791 port; `#softenSettle` is
/// wired directly (same module, B104 precedent).
pub fn opening_spring(
    glance_animation_duration: f64,
    spring_progress: impl Fn(f64, f64) -> SpringSample,
) -> SpringSample {
    // JS: const spring = gZenUIManager.springProgress(
    //       this.#openingVisualDuration,
    //       GLANCE_OPEN_BOUNCE
    //     );
    let opening_visual = opening_visual_duration(glance_animation_duration, |d, b| {
        // At THIS position only `.duration` is consumed (the
        // SpringProgressSample doc, spring_ops.rs:21-27).
        let sample = spring_progress(d, b);
        SpringProgressSample {
            duration: sample.duration,
        }
    });
    let spring = spring_progress(opening_visual, GLANCE_OPEN_BOUNCE);
    // JS: return {
    //       progress: this.#softenSettle(spring.progress),
    //       duration: spring.duration,
    //     };
    SpringSample {
        progress: soften_settle(spring.progress),
        duration: spring.duration,
    }
}

/// Clean-room `softenSettle` (the private method,
/// `ZenGlanceManager.mjs:938-975`, Q1246, MEDIUM s38). Replays a
/// spring so it rises as fast as before but takes longer over a
/// smaller overshoot near the target (JSDoc `:930-937`). The samples
/// are injected host state. Probe P4 (early returns) + P5 (exact
/// full-run arrays). The degenerate NaN-value domain: `NaN >= 1` is
/// false (the `findIndex` mirror skips NaN — P8d), `value > 1` with
/// NaN takes the else branch.
pub fn soften_settle(progress: Vec<f64>) -> Vec<f64> {
    // JS: const last = progress.length - 1;
    let last = (progress.len() as f64) - 1.0;
    // JS: const arrival = progress.findIndex(value => value >= 1);
    // findIndex returns -1 when absent — the `-1.0` mirror.
    let arrival = progress
        .iter()
        .position(|&value| value >= 1.0)
        .map(|index| index as f64)
        .unwrap_or(-1.0);
    // JS: if (arrival <= 0 || arrival >= last) { return progress; }
    if arrival <= 0.0 || arrival >= last {
        return progress;
    }
    // JS: const blend = Math.max(1, arrival * settleBlend);
    // arrival > 0 here (the guard) — the product is positive, so the
    // plain `max` cannot hit the JS ±0/NaN divergence domain.
    let blend = (arrival * SETTLE_BLEND).max(1.0);
    // JS: const positions = [0];
    //     while (positions.at(-1) < last) {
    //         const position = positions.at(-1);
    //         const rate = 1 + (1 / settleStretch - 1) * settling(position);
    //         positions.push(Math.min(last, position + rate));
    //     }
    // `head` mirrors `positions.at(-1)` (the vector is never empty —
    // it starts with one element; no `expect` needed). The rate is
    // bounded in [1 + (1/2.2 - 1), 1] = [0.4545…, 1] for the
    // smoothstep range — strictly increasing, so the loop terminates
    // at `last` (no NaN path: head/arrival/blend are finite here).
    let mut positions = vec![0.0];
    let mut head = 0.0;
    while head < last {
        // JS: const rate = 1 + (1 / settleStretch - 1) * settling(position);
        let rate = 1.0 + (1.0 / SETTLE_STRETCH - 1.0) * settling(head, arrival, blend);
        // JS: positions.push(Math.min(last, position + rate));
        let next = (head + rate).min(last);
        positions.push(next);
        head = next;
    }
    // JS: const softened = [];
    //     for (let i = 0; i <= last; i++) {
    //         const position = sampleAt(positions, (i / last) * (positions.length - 1));
    //         const value = sampleAt(progress, position);
    //         const overshoot = 1 + (settleOvershoot - 1) * settling(position);
    //         softened.push(value > 1 ? 1 + (value - 1) * overshoot : value);
    //     }
    // The guard leaves arrival in (0, last) with arrival an integer
    // index ≥ 1 — so last ≥ 2 and the `as usize` cast cannot underflow.
    let last_index = last as usize;
    let mut softened = Vec::with_capacity(progress.len());
    for i in 0..=last_index {
        let position = sample_at(
            &positions,
            (i as f64 / last) * ((positions.len() as f64) - 1.0),
        );
        let value = sample_at(&progress, position);
        let overshoot = 1.0 + (SETTLE_OVERSHOOT - 1.0) * settling(position, arrival, blend);
        // JS ternary: NaN > 1 is false → the else branch (NaN pushed).
        softened.push(if value > 1.0 {
            1.0 + (value - 1.0) * overshoot
        } else {
            value
        });
    }
    // JS: softened[last] = 1;
    softened[last_index] = 1.0;
    softened
}

/// Clean-room `settling` (the in-method `const` arrow function,
/// `ZenGlanceManager.mjs:948-954`, Q1247): the smoothstep
/// `t²(3−2t)` over the ramp `[arrival − blend, arrival + blend]`.
/// The captured `arrival`/`blend` become parameters (free-function
/// model). Probe P1: the ramp truth table.
///
/// The clamp mirrors `Math.min(1, Math.max(0, …))`: JS propagates NaN,
/// Rust's `f64` min/max do NOT (they return the non-NaN operand) — the
/// explicit guard below keeps the JS NaN semantics. In the real
/// domain the inputs are finite (the caller guarantees
/// `blend ≥ 1`, `arrival ≥ 1`, finite positions).
#[must_use]
pub fn settling(position: f64, arrival: f64, blend: f64) -> f64 {
    // JS: const t = Math.min(
    //       1,
    //       Math.max(0, (position - (arrival - blend)) / (2 * blend))
    //     );
    let raw = (position - (arrival - blend)) / (2.0 * blend);
    // The NaN guard BEFORE `clamp`: Rust's `clamp` PANICS on a NaN
    // value, while JS `Math.min/max` propagate it — the guard keeps
    // the JS semantics and the total (panic-free) path.
    let t = if raw.is_nan() {
        f64::NAN
    } else {
        raw.clamp(0.0, 1.0)
    };
    // JS: return t * t * (3 - 2 * t);
    t * t * (3.0 - 2.0 * t)
}

/// Clean-room `sampleAt` (the in-method `const` arrow function,
/// `ZenGlanceManager.mjs:961-965`, Q1248): linear interpolation with
/// the JS indexing semantics — an out-of-range or NaN index yields
/// `undefined`, which flows into the arithmetic as NaN (probe P2).
/// The real domain never leaves the range (the callers pass
/// `[0, len-1]`-bounded indices); the NaN mirror keeps the port
/// panic-free and JS-faithful.
#[must_use]
pub fn sample_at(values: &[f64], index: f64) -> f64 {
    // JS: const low = Math.floor(index);
    let low = index.floor();
    // JS: const high = Math.min(values.length - 1, low + 1);
    let high = ((values.len() as f64) - 1.0).min(low + 1.0);
    // JS: return values[low] + (values[high] - values[low]) * (index - low);
    let value_low = js_index(values, low);
    let value_high = js_index(values, high);
    value_low + (value_high - value_low) * (index - low)
}

/// JS array indexing: `values[i]` for an in-range integer `i`
/// (−0 behaves as 0); NaN / negative / out-of-range → `undefined`,
/// modelled as NaN (the arithmetic consumer turns it into the JS
/// `undefined`-arithmetic result). Helper of `sample_at` only.
#[must_use]
fn js_index(values: &[f64], index: f64) -> f64 {
    if index.is_nan() || index < 0.0 || index >= values.len() as f64 {
        f64::NAN
    } else {
        values[index as usize]
    }
}

/// Clean-room `calculateDistance` (`ZenGlanceManager.mjs:984-988`,
/// Q1249): the Euclidean distance between two positions. The position
/// objects carry `{x, y, width, height}` at the caller (`:810-835`) —
/// only `.x`/`.y` are read here, so the parameters decompose to
/// scalars (the hash2/px-py convention). Probe P3: the 3-4-5 witness,
/// zero, negatives, √2 tolerance, sign symmetry.
///
/// CANONICAL NAME COLLISION: `src/zen/downloads/lib.rs:25` carries the
/// METHOD `calculate_distance(&self, (i32, i32), (i32, i32))` — this
/// free function keeps the canonical path WITHOUT a flat re-export
/// (the B089 `invalidate` precedent). `Math.sqrt` is correctly rounded
/// per ECMA-262; Rust's `sqrt` matches bit-for-bit for the pinned
/// domain (tolerance pins for the transcendental √2).
#[must_use]
pub fn calculate_distance(start_x: f64, start_y: f64, end_x: f64, end_y: f64) -> f64 {
    // JS: const distanceX = end.x - start.x;
    let distance_x = end_x - start_x;
    // JS: const distanceY = end.y - start.y;
    let distance_y = end_y - start_y;
    // JS: return Math.sqrt(distanceX * distanceX + distanceY * distanceY);
    (distance_x * distance_x + distance_y * distance_y).sqrt()
}

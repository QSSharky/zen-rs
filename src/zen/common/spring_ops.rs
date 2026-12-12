// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room spring-motion units (B034).
//!
//! Observed host: `src/zen/common/modules/ZenUIManager.mjs` — the spring
//! family of the motion manager: `springVisualDuration` (`:234-237`,
//! queue Q0768) and its dependency `springProgress` (`:249`, queue Q0769;
//! body `:249-290`). The spring sample is host state: `springProgress` is
//! a separate queue position and is injected as the closure target, never
//! fabricated. Only the `duration` field of the sample is consumed at this
//! position; the full observed shape `{progress: number[], duration:
//! number}` is recorded from the `springProgress` JSDoc (`:239-248`) for
//! future positions. No DOM, no FFI, no command execution, no panic.

/// Carrier for one `springProgress` sample — only the consumed field.
///
/// Observation: `springVisualDuration` reads exactly one field of the
/// sample: `this.springProgress(1000, bounce).duration`
/// (`ZenUIManager.mjs:235`). The full observed shape is
/// `{progress: number[], duration: number}` (JSDoc `:239-248`: progress
/// values from 0 to 1 at a fixed 120Hz spacing, and the milliseconds they
/// span); the `progress` array is not read here and is not modeled —
/// recorded (future `springProgress` position owns it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpringProgressSample {
    /// Milliseconds the sampled spring spans (the only consumed field).
    pub duration: f64,
}

/// The visual duration for a spring that has to end on time
/// (`springVisualDuration`, `ZenUIManager.mjs:234-237`, Q0768).
///
/// Original observation:
/// ```js
/// springVisualDuration(duration, bounce = 0) {
///     const settleRatio = this.springProgress(1000, bounce).duration / 1000;
///     return duration / settleRatio;
/// }
/// ```
/// Doc `:226-233`: "The visual duration to give a spring so that it has
/// fully settled after `duration` milliseconds, for motion that has to
/// end on time." The default parameter `bounce = 0` is modeled as
/// `Option<f64>` with the `0.0` fallback (default-parameter precedent:
/// `send_notify` B006); the null-vs-undefined distinction of the original
/// is not drawn by the carrier model (recorded limitation). The literals
/// `1000` and `/ 1000` are pinned verbatim. `f64` division only: a zero
/// `settleRatio` yields `inf`/`NaN` per IEEE semantics exactly as the
/// original — no panic path. The spring sample is host state —
/// `springProgress` (Q0769) is injected as the closure target, never
/// fabricated. Observed consumer: the glance opening spring
/// (`ZenGlanceManager.mjs:908-911`). No DOM, no FFI, no panic.
pub fn spring_visual_duration(
    duration: f64,
    bounce: Option<f64>,
    spring_progress: impl FnOnce(f64, f64) -> SpringProgressSample,
) -> f64 {
    let bounce = bounce.unwrap_or(0.0);
    let settle_ratio = spring_progress(1000.0, bounce).duration / 1000.0;
    duration / settle_ratio
}

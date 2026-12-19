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

use std::collections::HashMap;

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

/// Clean-room port: The visual duration for a spring that has to end on time (`springVisualDuration`, `ZenUIManager.mjs:234-237`, Q0791)
/// details: archive/FUNCTIONS_modules_B034.md.
pub fn spring_visual_duration(
    duration: f64,
    bounce: Option<f64>,
    spring_progress: impl FnOnce(f64, f64) -> SpringProgressSample,
) -> f64 {
    let bounce = bounce.unwrap_or(0.0);
    let settle_ratio = spring_progress(1000.0, bounce).duration / 1000.0;
    duration / settle_ratio
}

/// The settle distance (VERBATIM literal — `ZenUIManager.mjs:10`:
/// `const SPRING_SETTLE_DISTANCE = 0.01;` — the `settled` local `:251`).
const SPRING_SETTLE_DISTANCE: f64 = 0.01;

/// Carrier for one `springProgress` sample — the FULL observed shape
/// (`{progress: number[], duration: number}`, JSDoc `ZenUIManager.mjs:239-248`
/// — B034 recorded it «for future positions»; the B307 position owns it).
/// The duration-only `SpringProgressSample` (the Q0791 seam carrier) stays
/// UNTOUCHED — the host wiring of this position into the Q0791 seam uses
/// the glance-adapter pattern (`manager_spring.rs:116-123` precedent).
#[derive(Debug, Clone, PartialEq)]
pub struct SpringProgressFull {
    /// Progress values from 0 to 1 (overshooting when underdamped) at a
    /// fixed 120Hz spacing; the LAST element is FORCED to exactly 1
    /// (`:288` — the quirk), so the series may overshoot above 1 before.
    pub progress: Vec<f64>,
    /// Milliseconds the sampled spring spans (`:289` — `seconds * 1000`).
    pub duration: f64,
}

/// Clean-room port: The unit-spring sampler (`springProgress`,
/// `src/zen/common/modules/ZenUIManager.mjs:249-290`, Q0792 — size 42,
/// SYNC, PURE math: no DOM, no FFI). The B034-reserved position: the
/// module doc (`:7-17`) recorded the full sample shape «for future
/// positions» — this port owns it (the carrier `SpringProgressFull`).
/// QUIRKS (probe b307_probe.js 31/31 — Node v24 host-language
/// reimplementation): (1) the damping clamp `Math.min(1, Math.max(0.05,
/// 1 - bounce))` (`:250`) — floor 0.05, ceiling 1; the IEEE sub-quirk:
/// `1 - 0.95` = 0.05000000000000004 (NOT exactly 0.05 — the floor does
/// NOT bite there; probe P7a — ULP-class B091 family); (2) the BRANCH
/// DISCONTINUITY at zeta = 1 (`:254`): the underdamped seconds formula
/// `-log(settled * sqrt(1 - zeta^2) / zeta) / (zeta * omega)` DIVERGES
/// to +∞ as zeta approaches 1 from below while the critical bisection
/// branch is deterministic — probe P8: bounce=0 → 1267.8ms vs
/// bounce=4e-10 → 2879.8ms (a >2× jump; faithful — NOT fixed); (3) the
/// critical branch bisection (`:259-268`): low=0, high=100, EXACTLY 60
/// iterations on `exp(-mid) * (1 + mid) > settled`; (4) the samples
/// floor `Math.max(12, Math.ceil(seconds * 120))` (`:271`) — 120Hz
/// spacing, minimum 12; (5) the FORCED last sample `progress[samples] = 1`
/// (`:288`) — the series ends at EXACTLY 1 regardless of the computed
/// decay value; (6) `progress[0]` = 0 EXACTLY in both branches (t=0:
/// decay=1, cos(0)=1, sin(0)=0 — IEEE-exact); (7) the overshoot is
/// UPWARD (>1) for underdamped zeta — the negative undershoot region
/// lies OUTSIDE the settle window (probe P2c/P3b); (8) NaN propagation:
/// bounce=NaN → zeta=NaN → the `< 1` test is FALSE → the CRITICAL branch
/// (bisection is zeta-free — seconds stays real), the decay is NaN → the
/// progress values are NaN, the LAST stays forced 1 (no panic path — the
/// NaN-samples index guard mirrors the JS non-index property assignment
/// as unobservable); (9) the branch formulas: underdamped
/// `1 - decay * (cos(omegaD * t) + (zeta * omega / omegaD) * sin(omegaD * t))`
/// with `omegaD = omega * sqrt(1 - zeta^2)` (`:277-283`); critical
/// `1 - decay * (1 + omega * t)` (`:285`). The `** 2` JS exponentiation
/// mirrors as `x * x` (the 1-ULP host-divergence class B091 — the test
/// pins the Rust values).
pub fn spring_progress(duration: f64, bounce: f64) -> SpringProgressFull {
    // JS: const dampingRatio = Math.min(1, Math.max(0.05, 1 - bounce)); (:250)
    // The clamp mirrors as two ordered comparisons (Math.max then Math.min);
    // NaN survives both (the JS Math.max/min NaN semantics match).
    let damping_ratio = 1.0 - bounce;
    let damping_ratio = if damping_ratio < SPRING_DAMPING_FLOOR {
        SPRING_DAMPING_FLOOR
    } else {
        damping_ratio
    };
    let damping_ratio = if damping_ratio > 1.0 {
        1.0
    } else {
        damping_ratio
    };
    // JS: const settled = SPRING_SETTLE_DISTANCE; (:251 — the :10 constant)
    let settled = SPRING_SETTLE_DISTANCE;
    // JS: const omega = (2 * Math.PI) / ((duration / 1000) * 1.2); (:252)
    let omega = (2.0 * std::f64::consts::PI) / ((duration / 1000.0) * 1.2);
    // JS: let seconds; if (dampingRatio < 1) {...} else {...} (:253-270)
    let seconds;
    if damping_ratio < 1.0 {
        // JS: seconds = -Math.log((settled * Math.sqrt(1 - dampingRatio ** 2))
        //     / dampingRatio) / (dampingRatio * omega); (:255-257 — the `** 2`
        //     mirrors as x*x; the 1-ULP class B091)
        seconds = -(settled * (1.0 - damping_ratio * damping_ratio).sqrt() / damping_ratio).ln()
            / (damping_ratio * omega);
    } else {
        // JS: let low = 0; let high = 100; (:259-260) — the f64 annotations
        //     pin the literal chain (E0689 class: a pure-literal float
        //     chain has no inherent methods to resolve `.exp()` against).
        let mut low: f64 = 0.0;
        let mut high: f64 = 100.0;
        // JS: for (let i = 0; i < 60; i++) {...} (:261-268 — EXACTLY 60
        //     bisection iterations on exp(-mid) * (1 + mid) > settled)
        for _ in 0..60 {
            // JS: const mid = (low + high) / 2; (:262)
            let mid: f64 = (low + high) / 2.0;
            // JS: if (Math.exp(-mid) * (1 + mid) > settled) { low = mid; }
            //     else { high = mid; } (:263-267)
            if (-mid).exp() * (1.0 + mid) > settled {
                low = mid;
            } else {
                high = mid;
            }
        }
        // JS: seconds = (low + high) / 2 / omega; (:269)
        seconds = (low + high) / 2.0 / omega;
    }
    // JS: const samples = Math.max(12, Math.ceil(seconds * 120)); (:271 —
    //     the 120Hz spacing + the 12 floor; NaN-samples survives Math.max
    //     in JS — the while-mirror below reproduces that exactly)
    let ceil_samples = (seconds * 120.0).ceil();
    let samples = if ceil_samples < 12.0 {
        12.0
    } else {
        ceil_samples
    };
    // JS: const progress = []; for (let i = 0; i <= samples; i++) {...}
    //     (:272-287 — the INCLUSIVE loop; the f64 counter mirrors the JS
    //     `i <= samples` EXACTLY: NaN-samples → ZERO iterations, inf →
    //     non-termination like the original)
    let mut i: f64 = 0.0;
    let mut progress: Vec<f64> = Vec::new();
    while i <= samples {
        // JS: const t = (i / samples) * seconds; (:274)
        let t = (i / samples) * seconds;
        // JS: const decay = Math.exp(-dampingRatio * omega * t); (:275)
        let decay = (-damping_ratio * omega * t).exp();
        if damping_ratio < 1.0 {
            // JS: const omegaD = omega * Math.sqrt(1 - dampingRatio ** 2); (:277)
            let omega_d = omega * (1.0 - damping_ratio * damping_ratio).sqrt();
            // JS: progress.push(1 - decay * (Math.cos(omegaD * t)
            //     + ((dampingRatio * omega) / omegaD) * Math.sin(omegaD * t)));
            //     (:278-283)
            progress.push(
                1.0 - decay
                    * ((omega_d * t).cos()
                        + ((damping_ratio * omega) / omega_d) * (omega_d * t).sin()),
            );
        } else {
            // JS: progress.push(1 - decay * (1 + omega * t)); (:285)
            progress.push(1.0 - decay * (1.0 + omega * t));
        }
        // JS: i++ (the f64 counter — exact for the integer range)
        i += 1.0;
    }
    // JS: progress[samples] = 1; (:288 — the FORCED last sample). The
    //     NaN/inf-samples case: JS assigns a NON-INDEX property
    //     (unobservable via length/numeric indices) — the Rust mirror
    //     skips the assignment (the guard; no panic path). usize has no
    //     std TryFrom<f64> (E0277) — the guard reproduces the fallibility:
    //     NaN and inf fail the test; the saturating cast then lands past
    //     the end (get_mut None) for huge finite values — unreachable in
    //     practice (the inclusive loop would not terminate first, exactly
    //     like the JS original). samples is ceil-output + max(12, ceil):
    //     always integer-valued when finite — the cast never truncates in
    //     the reachable domain (no float equality needed — clippy-safe).
    if samples >= 0.0 && samples.is_finite() {
        let idx = samples as usize;
        if let Some(slot) = progress.get_mut(idx) {
            *slot = 1.0;
        }
    }
    // JS: return { progress, duration: seconds * 1000 }; (:289)
    SpringProgressFull {
        progress,
        duration: seconds * 1000.0,
    }
}

/// The damping floor (VERBATIM literal — `ZenUIManager.mjs:250`:
/// `Math.max(0.05, ...)` — the `dampingRatio` clamp floor).
const SPRING_DAMPING_FLOOR: f64 = 0.05;

// B369: the NESTED-CALL pair (ONE module ZenUIManager): Q0789
// animate_spring (:201) CONTAINS the map arrow Q0790 (:213)
// lexically — the nested delegation. The springProgress leg is
// the DONE Q0792 port (spring_progress — INTERNAL delegation,
// the B367 precedent); elementAnimate (Q0788, size 54 async
// transform-merging) STAYS NOT_STARTED as a seam (the
// closure-injection precedent — the timer-seam shape above).
// Appended at the end of the file (zero line shift — the module
// pattern). Clean-room ports; no original code copied. Probe:
// /tmp/opencode/b369_probe.js (17/17).

/// Opaque carrier for the animated element handle.
///
/// Observation: `animateSpring(element, ...)` forwards `element`
/// verbatim to `elementAnimate`; the port never inspects it —
/// an opaque type marker only (the TimerHandle/ToastHideCallback
/// precedent — the forward is witnessed by the seam call, not
/// by value comparison; recorded limitation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnimatedElement;

/// The `elementAnimate` params object (VERBATIM shape
/// `ZenUIManager.mjs:218-222`: `{duration: settleDuration, delay,
/// fill, easing: "linear"}` — the easing literal is fixed by the
/// call site; the other three ride as the resolved values).
#[derive(Debug, Clone, PartialEq)]
pub struct SpringAnimateParams {
    /// JS :219 — duration: settleDuration (the springProgress
    /// duration leg — the ported spring_progress returns it).
    pub duration: f64,
    /// JS :220 — delay (the resolved default 0 — host-side).
    pub delay: f64,
    /// JS :220 — fill (the resolved default "none" — host-side).
    pub fill: String,
    /// JS :221 — easing: "linear" (VERBATIM — fixed by the call
    /// site; not a parameter).
    pub easing: &'static str,
}

/// Clean-room port: the progress-sample lerp callback
/// (`p => {...}`, `src/zen/common/modules/ZenUIManager.mjs:213-217`,
/// Q0790 — size 4, NESTED inside animate_spring — the nested
/// delegation): the value `from + (to - from) * p` (:214 —
/// VERBATIM) -> the clamp branch `Math.min(1, Math.max(0, value))`
/// (:215 — VERBATIM 0/1 — the f64 clamp function per the
/// clippy manual_clamp directive; the clamp function PROPAGATES
/// NaN exactly like the JS Math composition — the manual max/min
/// form WOULD have diverged: the Rust f64 max/min IGNORE NaN,
/// answering 0.0 where the JS answers NaN; recorded). The clamp
/// flag is the per-property `property === "opacity"` check at
/// the call site. Probe b369_probe.js 17/17 (pins M1-M7).
#[must_use]
pub fn map(p: f64, from: f64, to: f64, clamp: bool) -> f64 {
    // JS :214 — const value = from + (to - from) * p; — VERBATIM.
    let value = from + (to - from) * p;
    // JS :215 — return clamp ? Math.min(1, Math.max(0, value)) :
    // value; — the f64 clamp (0.0/1.0 VERBATIM; NaN-propagating
    // like the JS composition — the doc records the equivalence).
    if clamp {
        value.clamp(0.0, 1.0)
    } else {
        value
    }
}

/// Clean-room port: the spring animation sampler
/// (`animateSpring(element, keyframes, {duration, bounce = 0,
/// delay = 0, fill = "none"})`,
/// `src/zen/common/modules/ZenUIManager.mjs:201-222`, Q0789 —
/// size 20): the springProgress delegation (:207-210 — INTERNAL
/// delegation to the DONE spring_progress port, the B367
/// precedent — destructured progress + settle_duration) -> the
/// sampled map (:211) -> the entries loop (:212 — the
/// keyframes pairs are host-extracted; a JS object maps to the
/// HashMap — duplicate properties overwrite, the faithful
/// last-wins semantics) -> the per-property clamp check (:213 —
/// VERBATIM "opacity") -> the NESTED map delegation (:214-217 —
/// ported in this batch, INTERNAL, the B367 precedent) -> the
/// elementAnimate seam (:218-222 — Q0788 NOT_STARTED size 54
/// async; the VERBATIM params {duration: settle_duration, delay,
/// fill, easing: "linear"}). The () return mirrors the JS
/// promise riding host-side (the B366 settle precedent). The
/// JS defaults (bounce = 0, delay = 0, fill = "none" — VERBATIM)
/// are host-resolved at the seam. Probe b369_probe.js 17/17
/// (pins A1-A8, W1-W2).
pub fn animate_spring(
    element: AnimatedElement,
    keyframes: &[(String, (f64, f64))],
    duration: f64,
    bounce: f64,
    delay: f64,
    fill: &str,
    element_animate: impl FnOnce(AnimatedElement, HashMap<String, Vec<f64>>, SpringAnimateParams),
) {
    // JS :207-210 — const { progress, duration: settleDuration } =
    // this.springProgress(duration, bounce); — the INTERNAL
    // delegation to the DONE spring_progress port (Q0792).
    let SpringProgressFull {
        progress,
        duration: settle_duration,
    } = spring_progress(duration, bounce);
    // JS :211 — const sampled = {}; — the JS object maps to the
    // HashMap (last-wins on duplicate properties — faithful).
    let mut sampled: HashMap<String, Vec<f64>> = HashMap::new();
    // JS :212 — for (const [property, [from, to]] of
    // Object.entries(keyframes)) { — the pairs are host-extracted.
    for (property, (from, to)) in keyframes {
        // JS :213 — const clamp = property === "opacity"; —
        // VERBATIM "opacity".
        let clamp = property == "opacity";
        // JS :214-217 — sampled[property] = progress.map(p => {...});
        // — the NESTED map delegation (this batch — INTERNAL, the
        // B367 precedent).
        sampled.insert(
            property.clone(),
            progress
                .iter()
                .map(|p| map(*p, *from, *to, clamp))
                .collect(),
        );
    }
    // JS :218-222 — return this.elementAnimate(element, sampled,
    // {duration: settleDuration, delay, fill, easing: "linear"});
    // — the seam (Q0788 NOT_STARTED); the easing is VERBATIM
    // "linear" (:221); the JS promise rides host-side.
    element_animate(
        element,
        sampled,
        SpringAnimateParams {
            duration: settle_duration,
            delay,
            fill: fill.to_string(),
            easing: "linear",
        },
    );
}

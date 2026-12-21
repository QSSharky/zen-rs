// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Easing helper of `ZenDownloadAnimation.mjs` (queue Q0854 `easeInOutQuad`).
//!
//! Original observation: `easeInOutQuad` is an in-file function declared
//! inside `#createArcAnimationSequence` (`src/zen/downloads/ZenDownloadAnimation.mjs:292-294`):
//! `function easeInOutQuad(t) { return t < 0.5 ? 2 * t * t : -1 + (4 - 2 * t) * t; }`.
//! It captures nothing from the enclosing scope (`t` is its own parameter),
//! so it is modeled as a free function. Observed caller: `:299`
//! (`const eased = easeInOutQuad(progress);` with `progress = i / steps`) —
//! a separate queue position; the `steps`/`CONFIG` side is host state, not
//! fabricated here.
//!
//! Inference: the parameter is a progress ratio; the original applies no
//! range guard, and none is added (the model is total on `f64`). NaN takes
//! the second branch in both languages (`NaN < 0.5` is false) and propagates.

/// Quadratic ease-in-out easing (`easeInOutQuad`,
/// `ZenDownloadAnimation.mjs:292-294`).
///
/// `t < 0.5` → `2 * t * t`, else `-1 + (4 - 2 * t) * t` — the branch shape
/// and operator order mirror the ternary observation. The branches agree at
/// `t = 0.5` (both give `0.5`), so the boundary is continuous (observation,
/// pinned by tests).
#[must_use]
pub fn ease_in_out_quad(t: f64) -> f64 {
    if t < 0.5 {
        2.0 * t * t
    } else {
        -1.0 + (4.0 - 2.0 * t) * t
    }
}

/// Opaque carrier for the observed arc-animation `Element` parameter.
///
/// Observation: `#cleanArcAnimation(element)`
/// (`src/zen/downloads/ZenDownloadAnimation.mjs:356`) is called at `:270`
/// and `:276` with `arcAnimationElement` — a DOM element built for the arc
/// animation. The `Element` shape is NOT observed at these positions and is
/// not fabricated — an opaque type marker only (no fabricated DOM; the
/// `PopupElement` B009 precedent, `popup_tracking.rs:28`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArcAnimationElement;

/// Clean-room `cleanArcAnimation(element)`. Original `src/zen/downloads/ZenDownloadAnimation.mjs:356-358` (Q1015)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn clean_arc_animation(
    element: &ArcAnimationElement,
    remove: impl FnOnce(&ArcAnimationElement),
) {
    remove(element);
}

// ---------------------------------------------------------------------------
// B412 (2026-12-21): ZenDownloadAnimation box-family clean tail —
// #cleanBoxAnimationState / #cleanBoxAnimation
// (ZenDownloadAnimation.mjs:506-513 / :515-527; Q1019/Q1020). Clean-room;
// no original code copied. Дом — THIS файл (семейный дом: Q1014
// ease_in_out_quad + Q1015 clean_arc_animation DONE — arc-сторона clean
// соседа; box-пара зеркалит его element+seam форму). Class-контекст:
// nsZenDownloadAnimationElement (HTMLElement-подкласс, :76) —
// leading-`#` private-конвенция DROPPED (B171); класс-приватный field-
// трипл #boxAnimationElement/:77 + #boxAnimationTimeoutId/:78 +
// #isBoxAnimationRunning/:79 едет как BoxAnimationState-керри (caller-
// owned written-state конвенция). Сосед: cleanBoxAnimation вызывает
// cleanBoxAnimationState (:526) — same-batch side-effectful сосед →
// BARE dispatch-шов (B410 delete_folder→save_state / B411 request_save
// прецедент — имя параметра затеняет модульную fn). Probe:
// /tmp/opencode/b412_probe.js (23/23). console.error-шовы: сообщение
// VERBATIM с интерполяцией НА порту (tracker_ops O10 прецедент);
// пойманное значение едет как String (welcome_ops P5c контракт);
// ВТОРОЙ console-аргумент едет host-side (B333 rest-args прецедент).
// ---------------------------------------------------------------------------

/// The opaque element carrier (Q1020) — the DOM `Element` shape is NOT
/// observed at the port positions and is not fabricated: an opaque type
/// marker only (the `ArcAnimationElement` same-file precedent — Q1015;
/// the `PopupElement` B009 precedent; the Q1863 «the data rides as an
/// opaque handle» family).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoxAnimationElement;

/// The state carrier — the mirror of the nsZenDownloadAnimationElement
/// class-private field triple (`ZenDownloadAnimation.mjs:77-79`):
/// `#boxAnimationElement = null` / `#boxAnimationTimeoutId = null` /
/// `#isBoxAnimationRunning = false`. The Default mirrors the JS field
/// initializers VERBATIM (probe I2). The timeout id: the DOM setTimeout
/// returns a number (the Firefox DOM unsigned long) → `u64`; the nullish
/// id rides `None` (host contract). QUIRK (probe S5): the JS truthy gate
/// `if (this.#boxAnimationTimeoutId)` SKIPS the id 0 (falsy) — the Rust
/// `Option` gate FIRES on `Some(0)`; the divergence is host-contract-
/// only (the absent handle maps to None; a 0-id is pathological) —
/// recorded NOT fixed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct BoxAnimationState {
    /// `#boxAnimationElement` (:77) — the box animation element handle.
    pub element: Option<BoxAnimationElement>,
    /// `#boxAnimationTimeoutId` (:78) — the pending timeout id.
    pub timeout_id: Option<u64>,
    /// `#isBoxAnimationRunning` (:79) — the running flag.
    pub is_running: bool,
}

/// Clean-room port: `#cleanBoxAnimationState()`
/// (`src/zen/downloads/ZenDownloadAnimation.mjs:506-513`, Q1019 — size 8):
/// the state reset — `this.#boxAnimationElement = null` (:507) THEN the
/// gated timeout clear (:508-511: truthy gate → `clearTimeout` → null)
/// THEN `this.#isBoxAnimationRunning = false` (:512) — the ORDER is the
/// pin (probe S1/S8). The `clearTimeout` DOM-timer FFI rides the
/// `clear_timeout` seam (the B411 refresh disarm/arm functional-seam
/// precedent); the id rides `u64` (the DOM timeout handle). The state is
/// caller-owned (`&mut` — the written-state convention); the port is
/// STATELESS (repeat calls are idempotent — probe S4/S6). QUIRK (S5):
/// the JS truthy gate skips the timeout id 0 (falsy) — the Rust Option
/// gate fires on Some(0) (the carrier doc); host-contract-only, recorded
/// NOT fixed.
pub fn clean_box_animation_state(state: &mut BoxAnimationState, clear_timeout: impl FnOnce(u64)) {
    // JS :507 — this.#boxAnimationElement = null; — the element leg
    // (UNCONDITIONAL — probe S3/S8: fires even with a null timeout).
    state.element = None;
    // JS :508-511 — if (this.#boxAnimationTimeoutId) { clearTimeout(...);
    // this.#boxAnimationTimeoutId = null; } — the truthy gate (the S5
    // quirk above): None → 0 calls (probe S2); Some → the seam + null.
    if let Some(id) = state.timeout_id {
        clear_timeout(id);
        state.timeout_id = None;
    }
    // JS :512 — this.#isBoxAnimationRunning = false; — the flag leg.
    state.is_running = false;
}

/// Clean-room port: `#cleanBoxAnimation()`
/// (`src/zen/downloads/ZenDownloadAnimation.mjs:515-527`, Q1020 — size
/// 13): the guarded element removal + the sibling state reset. The
/// `:516` guard `if (this.#boxAnimationElement && this.#boxAnimationElement.isConnected)`
/// — the && short-circuit: the nullish element skips the whole inner leg
/// INCLUDING the is-connected seam (probe C4); the is-connected DOM read
/// rides the seam (host-side). The try-body (:517-524): `remove()` → the
/// catch leg `console.error(...)` — the message template VERBATIM with
/// the `${error}` interpolation AT the port (the tracker_ops O10
/// precedent): `"[nsZenDownloadAnimationElement] Error removing box
/// animation element: {err}"` (probe C3/C6); the caught value rides
/// `String` (the host stringifies the thrown value — the welcome_ops P5c
/// / downloads_lifecycle B320 seam contract). QUIRK (C10): the JS
/// `console.error` carries TWO args (message, error) — the Rust log seam
/// carries the constructed message only; the second arg (the same error
/// value — redundant with the interpolation) rides host-side (the B333
/// rest-args precedent). The `:526` sibling call
/// `this.#cleanBoxAnimationState()` — the same-batch side-effectful
/// sibling → the BARE dispatch seam (the parameter name shadows the
/// module fn — the delete_folder/request_save pattern); it fires
/// UNCONDITIONALLY (probe C1-C5/C7: after the guard+try legs — the order
/// pin: the log leg PRECEDES the sibling call). The port is STATELESS
/// (probe C11: a non-clearing sibling seam re-runs the legs).
pub fn clean_box_animation(
    state: &mut BoxAnimationState,
    is_connected: impl FnOnce(&BoxAnimationElement) -> bool,
    remove: impl FnOnce(&BoxAnimationElement) -> Result<(), String>,
    log_error: impl FnOnce(String),
    clean_box_animation_state: impl FnOnce(&mut BoxAnimationState),
) {
    // JS :516 — if (this.#boxAnimationElement && this.#boxAnimationElement.isConnected) {
    // — the && short-circuit (the nullish element → the seam NEVER
    // fires — probe C4/C8).
    if let Some(element) = &state.element {
        if is_connected(element) {
            // JS :517-518 — try { this.#boxAnimationElement.remove(); }
            match remove(element) {
                Ok(()) => {}
                // JS :519-524 — catch (error) { console.error(`[${nsZenDownloadAnimationElement.name}]
                // Error removing box animation element: ${error}`, error); }
                // — the message VERBATIM with the interpolation (O10);
                // the second console arg rides host-side (the C10 quirk).
                Err(err) => {
                    log_error(format!(
                        "[nsZenDownloadAnimationElement] Error removing box animation element: {err}"
                    ));
                }
            }
        }
    }
    // JS :526 — this.#cleanBoxAnimationState(); — the UNCONDITIONAL
    // sibling call (the BARE dispatch seam; the parameter shadows the
    // module fn — the delete_folder pattern).
    clean_box_animation_state(state);
}

/// Verbatim slider/step constants of `CONFIG.ANIMATION`
/// (`ZenDownloadAnimation.mjs:12` `ARC_STEPS: 60` and `:15`
/// `SCALE_END: 0.45` — the values VERBATIM per CONVENTIONS §3).
const ARC_STEPS: usize = 60;
const SCALE_END: f64 = 0.45;

/// Carrier of the arc-animation keyframe triple
/// (`sequence = { offset: [], opacity: [], transform: [] }` —
/// `ZenDownloadAnimation.mjs:281`).
#[derive(Debug, Clone, PartialEq)]
pub struct ArcAnimationSequence {
    pub offset: Vec<f64>,
    pub opacity: Vec<f64>,
    pub transform: Vec<String>,
}

/// Clean-room port: the arc-animation keyframe builder
/// (`createArcAnimationSequence` — a `#private` method of
/// `ZenDownloadAnimation.mjs:280-349`, Q1013 — size 70, SOLO batch
/// B415 — user decision 2026-12-21, the minimum-pair rule overridden
/// for this one survivor of the corrected triage): the `steps + 1`
/// keyframe walk over the eased progress with the piecewise opacity /
/// scale legs, the arc-offset `y` leg and the rotation lerp chain.
///
/// Observations: the inner `easeInOutQuad` function (`:292-294`) is the
/// ALREADY-PORTED canon (Q0854 — `ease_in_out_quad` above) — a
/// DIRECT-CALL per CONVENTIONS §2 (the multi-call house precedent —
/// utils.rs convert). `steps`/`endScale` ride the VERBATIM consts; the
/// `(2 * eased - 1) ** 2` leg mirrors the square via one multiply —
/// probe b415_q1013_probe.js P13: `**2` == square over ALL 61 eased
/// values (0 divergences), so the multiply is the faithful mirror.
/// The rotation chain carries `previousRotation` across iterations
/// (the 0.01 lerp toward `atan2` degrees — probe P7/P10).
///
/// Quirks RECORDED not fixed (probe witness): opacity EXCEEDS 1 before
/// the fade leg (`:321` at progress 58/60 -> 1.011111111111111 — P3);
/// the final opacity is the float dust `2.220446049250313e-16`, NOT
/// 0 (`1 - 0.9999999999999998` — P3/P8); the final scale is
/// `0.44999999999999996`, NOT `SCALE_END` (`1.8 - 1.0 * 1.35` — P4);
/// iteration 0 pushes rotation 0 unconditionally (P7/P15). The f64
/// `Display` rendering mirrors the JS number toString in the decimal
/// domain (witness strings pinned); the JS exponent threshold (<1e-6)
/// is UNREACHED by the transform tokens in the probed domain —
/// host-language note, NOT fixed. HOST-LANGUAGE DIVERGENCE (RECORDED,
/// not fixed): the Rust libm `atan2` differs from JS `Math.atan2` by
/// the last ulp inside the lerp chain (down-domain row 60: Rust
/// -5.451294156132764 vs witness -5.451294156132767; the up-domain
/// rows match bit-exact) — the tests pin the RUST value.
#[must_use]
pub fn create_arc_animation_sequence(
    distance_x: f64,
    distance_y: f64,
    arc_height: f64,
    should_arc_downward: bool,
) -> ArcAnimationSequence {
    // JS: const sequence = { offset: [], opacity: [], transform: [] };
    let mut sequence = ArcAnimationSequence {
        offset: Vec::new(),
        opacity: Vec::new(),
        transform: Vec::new(),
    };
    // JS: const arcDirection = shouldArcDownward ? 1 : -1;
    let arc_direction = if should_arc_downward { 1.0 } else { -1.0 };
    // JS: const steps = CONFIG.ANIMATION.ARC_STEPS; (:12 VERBATIM)
    // JS: const endScale = CONFIG.ANIMATION.SCALE_END; (:15 VERBATIM)
    // JS: let previousRotation = 0;
    let mut previous_rotation = 0.0_f64;
    // JS: for (let i = 0; i <= steps; i++) { — INCLUSIVE: steps + 1
    //     iterations (probe P1: 61 entries).
    for i in 0..=ARC_STEPS {
        // JS: const progress = i / steps;
        let progress = i as f64 / ARC_STEPS as f64;
        // JS: const eased = easeInOutQuad(progress); — DIRECT-CALL (Q0854).
        let eased = ease_in_out_quad(progress);
        // JS: let opacity; if (progress < 0.3) { opacity = 0.3 +
        //     (progress / 0.3) * 0.6; } else if (progress < 0.98) {
        //     opacity = 0.9 + ((progress - 0.3) / 0.6) * 0.1; } else {
        //     opacity = 1 - ((progress - 0.9) / 0.1) * 1; }
        let opacity = if progress < 0.3 {
            0.3 + (progress / 0.3) * 0.6
        } else if progress < 0.98 {
            0.9 + ((progress - 0.3) / 0.6) * 0.1
        } else {
            1.0 - ((progress - 0.9) / 0.1) * 1.0
        };
        // JS: let scale; if (progress < 0.5) { scale = 0.5 +
        //     (progress / 0.5) * 1.3; } else { scale = 1.8 -
        //     ((progress - 0.5) / 0.5) * (1.8 - endScale); }
        let scale = if progress < 0.5 {
            0.5 + (progress / 0.5) * 1.3
        } else {
            1.8 - ((progress - 0.5) / 0.5) * (1.8 - SCALE_END)
        };
        // JS: const x = distanceX * eased;
        let x = distance_x * eased;
        // JS: (2 * eased - 1) ** 2 — probe P13: the square mirror (0
        //     divergences over all 61 eased values).
        let arc_square = (2.0 * eased - 1.0) * (2.0 * eased - 1.0);
        // JS: const y = distanceY * eased + arcDirection * arcHeight *
        //     (1 - (2 * eased - 1) ** 2);
        let y = distance_y * eased + arc_direction * arc_height * (1.0 - arc_square);
        // JS: let rotation = previousRotation;
        let mut rotation = previous_rotation;
        // JS: if (i > 0) { ... the lerp chain toward atan2 degrees ... }
        if i > 0 {
            // JS: const prevEased = easeInOutQuad((i - 1) / steps);
            let prev_eased = ease_in_out_quad((i - 1) as f64 / ARC_STEPS as f64);
            // JS: const prevX = distanceX * prevEased;
            let prev_x = distance_x * prev_eased;
            // JS: const prevAdjustedProgress = prevEased * 2 - 1;
            let prev_adjusted_progress = prev_eased * 2.0 - 1.0;
            // JS: const prevVerticalOffset = arcDirection * arcHeight *
            //     (1 - prevAdjustedProgress * 2);
            let prev_vertical_offset =
                arc_direction * arc_height * (1.0 - prev_adjusted_progress * 2.0);
            // JS: const prevY = distanceY * prevEased + prevVerticalOffset;
            let prev_y = distance_y * prev_eased + prev_vertical_offset;
            // JS: const targetRotation = Math.atan2(y - prevY, x - prevX)
            //     * (180 / Math.PI);
            let target_rotation = (y - prev_y).atan2(x - prev_x) * (180.0 / std::f64::consts::PI);
            // JS: rotation += (targetRotation - previousRotation) * 0.01;
            rotation += (target_rotation - previous_rotation) * 0.01;
            // JS: previousRotation = rotation;
            previous_rotation = rotation;
        }
        // JS: sequence.offset.push(progress);
        sequence.offset.push(progress);
        // JS: sequence.opacity.push(opacity);
        sequence.opacity.push(opacity);
        // JS: sequence.transform.push(`translate(calc(${x}px - 50%),
        //     calc(${y}px - 50%)) rotate(${rotation}deg) scale(${scale})`)
        //     — the f64 Display shortest round-trip mirrors the JS
        //     number toString in the decimal domain (probe witness).
        sequence.transform.push(format!(
            "translate(calc({x}px - 50%), calc({y}px - 50%)) rotate({rotation}deg) scale({scale})"
        ));
    }
    sequence
}

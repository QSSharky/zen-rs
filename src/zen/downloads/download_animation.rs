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

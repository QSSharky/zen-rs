// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `nsZenToastManager` timer units (B034).
//!
//! Observed host: `src/zen/common/modules/ZenToasts.mjs` — the
//! `nsZenToastManager` class (`:10`) owns a private auto-hide timer map
//! (`:11-12`, `@type {Map<string, number>}` — "Auto-hide timer per message
//! id") and two private timer helpers: `#clearTimer` (`:101-107`, queue
//! Q0759) and `#scheduleHide` (`:109-112`, queue Q0760). The timer map is
//! manager host state — injected as the store carrier, never fabricated.
//! The timer ids (`setTimeout` results) and the hide closure are host
//! values: opaque type markers (the `Map<string, number>` JSDoc records
//! the observed id type; no id arithmetic is observed at this position).
//! `#clearTimer` is a separate queue position — injected as the closure
//! target, never fabricated (closure-injection precedent: `send_notify`
//! B006, `play_window_sweep_animation` B010). The `ZenUIManager` toast
//! delegations live in `toast_delegates.rs`; this file covers the toast
//! manager's own timer logic. No DOM, no FFI, no command execution, no
//! panic.

use std::collections::HashMap;

/// Opaque carrier for the auto-hide callback (`hide`) handed to
/// `setTimeout`.
///
/// Observation: `#scheduleHide(messageId, hide, timeout)`
/// (`ZenToasts.mjs:109-112`) forwards `hide` verbatim to `setTimeout`;
/// the observed `hide` closure is built target-side in `show()`
/// (`:40-46`: it deletes the timer entry, honors
/// `ui.popup.disable_autohide`, then calls `#hideToast`). Its body is
/// host state — not modeled here, not fabricated: an opaque type marker
/// only (same pattern as `ToastShowOptions` B009). The carrier is a unit
/// value — two hide callbacks are indistinguishable to the model; the
/// forward is verified by the call order and the other arguments, not by
/// value comparison (recorded limitation).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToastHideCallback;

/// Opaque carrier for a `setTimeout` timer id.
///
/// Observation: the `#timeouts` map is typed `{Map<string, number>}`
/// (`ZenToasts.mjs:11`) — the stored value is the numeric timer id
/// returned by `setTimeout(hide, timeout)` (`:111`). No id is inspected
/// at this position (only stored; it is later handed to `clearTimeout`
/// inside `#clearTimer`); an opaque type marker only — the numeric id
/// type is recorded from the JSDoc, not fabricated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerHandle;

/// Carrier for the manager's auto-hide timer map (`#timeouts`,
/// `ZenToasts.mjs:12`).
///
/// The map is manager host state: keyed by message id, valued by timer
/// id. The model keeps the observed key type (`string`) and stores the
/// opaque `TimerHandle`; no timer behavior is fabricated inside the
/// store. The `hide` closure deletes its own entry target-side
/// (`ZenToasts.mjs:41`) — that deletion is the callback's job, not the
/// scheduler's (recorded).
#[derive(Debug, Clone, Default)]
pub struct ToastTimeoutStore {
    /// One timer id per message id (`Map<string, number>`).
    pub timeouts: HashMap<String, TimerHandle>,
}

impl ToastTimeoutStore {
    /// An empty timer map (the manager's initial state, `ZenToasts.mjs:12`).
    pub fn new() -> Self {
        Self::default()
    }
}

/// Clean-room port: Schedule the auto-hide of a toast (`scheduleHide`, `ZenToasts.mjs:109-112`, Q0782)
/// details: archive/FUNCTIONS_modules_B034.md.
pub fn schedule_hide(
    store: &mut ToastTimeoutStore,
    message_id: &str,
    hide: ToastHideCallback,
    timeout_ms: f64,
    clear_timer: impl FnOnce(&str),
    set_timeout: impl FnOnce(ToastHideCallback, f64) -> TimerHandle,
) {
    clear_timer(message_id);
    let handle = set_timeout(hide, timeout_ms);
    store.timeouts.insert(message_id.to_string(), handle);
}

// B368: the connected toast tree (call-graph, ONE module
// ZenToasts): Q0779 hide (:72) CALLS Q0781 clearTimer (:73) and
// READS Q0776 toastContainer (:74); the Q0780 hideToast leg
// (:78) STAYS NOT_STARTED as a seam (the animation leg — the
// closure-injection precedent above: the schedule_hide clearTimer
// seam). Appended at the end of the file (zero line shift — the
// module pattern; the B366 precedent). Clean-room ports; no
// original code copied. Probe: /tmp/opencode/b368_probe.js
// (24/24).

/// Clean-room port: the lazy toast-container getter
/// (`get #toastContainer()`, `src/zen/common/modules/ZenToasts.mjs:15-19`,
/// Q0776 — size 6): the falsy check (:16) -> the
/// getElementById("zen-toast-container") fetch (:17 — VERBATIM
/// id) -> the caller-owned cache write-back (the B089 convention —
/// the `#container` field is host state; null === None) -> the
/// return (:18). QUIRK (recorded, not mirrored-away): the JS
/// falsy semantics — a null fetch result keeps the cache falsy,
/// so the NEXT call retries (probe G4); a zero-valued element id
/// would be falsy JS-side but is Some-side here (the host id
/// space — recorded). #[must_use] (pure getter). Probe
/// b368_probe.js 24/24 (pins G1-G7).
#[must_use]
pub fn toast_container(
    container: &mut Option<u64>,
    get_element_by_id: impl FnOnce(&str) -> Option<u64>,
) -> Option<u64> {
    // JS :16 — if (!this.#container) { — the falsy check (null ===
    // None; probe G2/G3).
    if container.is_none() {
        // JS :17 — this.#container = document.getElementById("zen-toast-container");
        // — VERBATIM id; the caller-owned cache write-back (the
        // B089 convention); a null result stays None — the next
        // call retries (the falsy semantics faithful — probe G4).
        *container = get_element_by_id("zen-toast-container");
    }
    // JS :18 — return this.#container;
    *container
}

/// Clean-room port: the auto-hide timer clear (`#clearTimer(messageId)`,
/// `src/zen/common/modules/ZenToasts.mjs:101-107`, Q0781 — size 7):
/// the map get (:102) -> the `if (timer)` guard (:103) -> the
/// clearTimeout(timer) seam (:104 — VERBATIM clearTimeout, the
/// host-side timer FFI) -> the map delete (:105). The store is the
/// caller-owned `ToastTimeoutStore` (the schedule_hide precedent —
/// same module, same map). The () return mirrors the schedule_hide
/// shape (observability: the store + the seam record). QUIRK
/// (recorded, not mirrored-away): `if (timer)` is a JS truthy
/// check — TimerHandle is an opaque marker (no falsy value); the
/// JS setTimeout ids are >= 1, so presence === truthy (probe T4
/// idempotence). Probe b368_probe.js 24/24 (pins T1-T7).
pub fn clear_timer(
    store: &mut ToastTimeoutStore,
    message_id: &str,
    clear_timeout: impl FnOnce(TimerHandle),
) {
    // JS :102 — const timer = this.#timeouts.get(messageId);
    let timer = store.timeouts.get(message_id).copied();
    // JS :103 — if (timer) { — the guard (probe T1/T7).
    if let Some(timer) = timer {
        // JS :104 — clearTimeout(timer); — the VERBATIM clearTimeout
        // (the host timer FFI rides as the seam).
        clear_timeout(timer);
        // JS :105 — this.#timeouts.delete(messageId);
        store.timeouts.remove(message_id);
    }
}

/// Clean-room port: the toast hide by message id (`hide(messageId)`,
/// `src/zen/common/modules/ZenToasts.mjs:72-80`, Q0779 — size 9):
/// the clearTimer delegation (:73 — the port mirrors the chain by
/// delegating INTERNALLY to the clear_timer port, the B367
/// precedent — the callee is ported in this batch; the &mut
/// auto-reborrows) -> the toast find (:74-76 — a DOM scan over
/// `#toastContainer.children` comparing `_messageId`; the
/// toast_found fact rides host-side, the B365 DOM-legs-to-flags
/// pattern; the :74 getter leg is host-extracted — the ported
/// getter exists for the direct consumers, hide does not observe
/// the cache: QUESTIONS) -> the `if (toast)` guard (:77) -> the
/// hideToast seam (:78 — Q0780 stays NOT_STARTED: the animation
/// leg; the closure-injection precedent — the schedule_hide
/// clearTimer seam). The () return mirrors the schedule_hide
/// shape. The ZenUIManager hideToasts delegation (toast_delegates.rs)
/// is a name-only neighbour (the B348 self-citation discipline).
/// Probe b368_probe.js 24/24 (pins H1-H7, W1-W3).
pub fn hide(
    store: &mut ToastTimeoutStore,
    message_id: &str,
    toast_found: bool,
    clear_timeout: impl FnOnce(TimerHandle),
    hide_toast: impl FnOnce(),
) {
    // JS :73 — this.#clearTimer(messageId); — the internal
    // delegation (the B367 precedent — mirrors the chain).
    clear_timer(store, message_id, clear_timeout);
    // JS :74-76 — const toast = [...this.#toastContainer.children].find(
    //     child => child._messageId === messageId
    //   ); — the DOM scan is host-side; the toast_found fact is the
    //   extract (the B365 pattern).
    // JS :77-79 — if (toast) { this.#hideToast(toast); } — the guard
    // + the seam (Q0780 NOT_STARTED — the animation leg).
    if toast_found {
        hide_toast();
    }
}

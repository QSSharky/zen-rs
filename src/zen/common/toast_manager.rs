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

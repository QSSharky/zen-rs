// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `ZenUIManager` toast delegation units (B009).
//!
//! Observed host: `src/zen/common/modules/ZenUIManager.mjs` — the private
//! field `#toasts = new nsZenToastManager();` (`:40`) backs two thin
//! delegation methods: `showToast` (`:312-314`) and `hideToast`
//! (`:322-324`). The toast manager (`src/zen/common/modules/ZenToasts.mjs`)
//! and its methods are separate queue positions, and the `nsZenToastManager`
//! instance is host state: it is not fabricated here. Each delegation is
//! modeled with its dispatch target injected as `impl FnOnce`
//! (closure-injection precedent: `send_notify` B006,
//! `on_inspector_button_pressed`/`on_close_pressed` B005,
//! `handle_select_component_select` B006, urlbar family B008/B009).
//! No DOM, no FFI, no command execution, no panic.

/// Opaque carrier for the observed `options` parameter of `showToast`.
///
/// Observation: `showToast(messageId, options = {})`
/// (`ZenUIManager.mjs:312-314`), doc `:306-311`: "Shows a toast message. See
/// nsZenToastManager.show for the options." `@param {object} [options]`;
/// the default `options = {}` and the shape (`@param {number}
/// [options.timeout]`, `ZenToasts.mjs:27`) are target-side observations.
/// The delegation forwards `options` without inspection; its members are
/// NOT observed at this position and are not fabricated — an opaque type
/// marker only (same pattern as `MozBrowser` B008).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToastShowOptions;

/// Opaque carrier for the observed Promise handle returned by `showToast`.
///
/// Observation: the delegation `return this.#toasts.show(messageId, options);`
/// (`ZenUIManager.mjs:313`) returns the target's result verbatim; the
/// target `async show(messageId, options = {})` (`ZenToasts.mjs:30`) is an
/// async function whose only observed `return` is bare (`:43`) — a
/// `Promise<void>` handle. No JS runtime semantics are fabricated: no
/// then/await machinery, no event loop (`promise` unit in
/// `src/zen/mods/marketplace.rs:77-108` precedent — "no then/await
/// machinery, no event loop"). The delegation position inspects nothing of
/// the handle — opaque type marker only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ToastShowPromise;

/// Clean-room `showToast(messageId, options = {})`.
///
/// Original `src/zen/common/modules/ZenUIManager.mjs:312-314`:
/// `showToast(messageId, options = {}) { return this.#toasts.show(messageId,
/// options); }` — pure delegation to `#toasts` (`:40`, `new
/// nsZenToastManager()`), forwarding both arguments and returning the
/// target's result verbatim. Doc `:306-311`: "Shows a toast message. See
/// nsZenToastManager.show for the options." The `options = {}` default is
/// target-side behavior (the controller's own `show` repeats the default,
/// `ZenToasts.mjs:30`) — not the delegation's business, recorded. The
/// `nsZenToastManager` instance is host state — not fabricated; the dispatch
/// target is injected as `impl FnOnce` (B005/B006/B008 precedent).
/// Observed contract: one call = exactly one target dispatch with the same
/// two arguments, and the returned handle is the target's result verbatim.
/// Queue note: canonical name `showToast` covers 1 original position
/// (Q0679). No DOM, no FFI, no panic.
pub fn show_toast(
    message_id: &str,
    options: &ToastShowOptions,
    show: impl FnOnce(&str, &ToastShowOptions) -> ToastShowPromise,
) -> ToastShowPromise {
    show(message_id, options)
}

/// Clean-room `hideToast(messageId)`.
///
/// Original `src/zen/common/modules/ZenUIManager.mjs:322-324`:
/// `hideToast(messageId) { this.#toasts.hide(messageId); }` — pure
/// delegation to `#toasts` (`:40`), forwarding the argument, no return
/// statement observed. Doc `:316-321`: "Takes a toast down before its
/// timeout, for when what it asked the user to do has been done."
/// `@param {string} messageId - Fluent id of the toast to hide.` The target
/// `hide(messageId)` (`ZenToasts.mjs:72`, synchronous, no return statement)
/// is a separate queue position. The `nsZenToastManager` instance is host
/// state — not fabricated; the dispatch target is injected as `impl FnOnce`
/// (B005/B006/B008 precedent). Observed contract: one call = exactly one
/// target dispatch with the same argument, no return value. Queue note:
/// canonical name `hideToast` covers 1 original position (Q0772). No DOM,
/// no FFI, no panic.
pub fn hide_toast(message_id: &str, hide: impl FnOnce(&str)) {
    hide(message_id);
}

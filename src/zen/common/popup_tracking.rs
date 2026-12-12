// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `ZenUIManager` popup-tracking delegation units (B009).
//!
//! Observed host: `src/zen/common/modules/ZenUIManager.mjs` — the private
//! field `#popupTrackingElements = new Set();` (`:45`) backs two thin
//! delegation methods: `addPopupTrackingAttribute` (`:427-429`) and
//! `removePopupTrackingAttribute` (`:431-433`). The `Set` is host state: it
//! is not fabricated here — each Set operation (`Set.prototype.add` /
//! `Set.prototype.delete`) is injected as `impl FnOnce` (closure-injection
//! precedent: `send_notify` B006, `get_active_boost_id` B007 Map-get, urlbar
//! family B008/B009). The tracked `Element` members are DOM: the parameter
//! is an opaque carrier (no fabricated DOM — objective rule). No DOM, no
//! FFI, no command execution, no panic.

/// Opaque carrier for the observed tracked `Element` parameter.
///
/// Observation: `@param {Element} element element to track`
/// (`ZenUIManager.mjs:425`); the delegations forward `element` to the Set
/// (`:428`, `:432`) without inspection. The DOM `Element` shape is NOT
/// observed at these positions and is not fabricated — an opaque type
/// marker only (no fabricated DOM; same pattern as `MozBrowser` B008).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PopupElement;

/// Clean-room `addPopupTrackingAttribute(element)`.
///
/// Original `src/zen/common/modules/ZenUIManager.mjs:427-429`:
/// `addPopupTrackingAttribute(element) { this.#popupTrackingElements.add(element); }`
/// — one `Set.prototype.add` dispatch on the `#popupTrackingElements` Set
/// (`:45`), no return statement observed. Doc `:422-426`: "Adds the
/// 'has-popup-menu' attribute to the element when popup is opened on it."
/// `@param {Element} element element to track`. The Set is host state — not
/// fabricated; the `add` operation is injected as `impl FnOnce` (B006/B007
/// precedent). Observed contract: one call = exactly one `add` dispatch with
/// the same element, no return value. The 'has-popup-menu' attribute write
/// itself is NOT in this method body (doc describes the Set's purpose) —
/// not fabricated here. Queue note: canonical name `addPopupTrackingAttribute`
/// covers 1 original position (Q0778). No DOM, no FFI, no panic.
pub fn add_popup_tracking_attribute(element: &PopupElement, add: impl FnOnce(&PopupElement)) {
    add(element);
}

/// Clean-room `removePopupTrackingAttribute(element)`.
///
/// Original `src/zen/common/modules/ZenUIManager.mjs:431-433`:
/// `removePopupTrackingAttribute(element) { this.#popupTrackingElements.delete(element); }`
/// — one `Set.prototype.delete` dispatch on the same Set (`:45`), no return
/// statement observed, no doc comment on the method itself. The Set is host
/// state — not fabricated; the `delete` operation is injected as `impl
/// FnOnce` (B006/B007 precedent). Observed contract: one call = exactly one
/// `delete` dispatch with the same element, no return value. Queue note:
/// canonical name `removePopupTrackingAttribute` covers 1 original position
/// (Q0685). No DOM, no FFI, no panic.
pub fn remove_popup_tracking_attribute(element: &PopupElement, remove: impl FnOnce(&PopupElement)) {
    remove(element);
}

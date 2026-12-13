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

/// Clean-room `addPopupTrackingAttribute(element)`. Original `src/zen/common/modules/ZenUIManager.mjs:427-429` (Q0778)
/// details: archive/FINDINGS_batches_B033.md.
pub fn add_popup_tracking_attribute(element: &PopupElement, add: impl FnOnce(&PopupElement)) {
    add(element);
}

/// Clean-room `removePopupTrackingAttribute(element)`. Original `src/zen/common/modules/ZenUIManager.mjs:431-433` (Q0685)
/// details: archive/FINDINGS_batches_B006-B015.md.
pub fn remove_popup_tracking_attribute(element: &PopupElement, remove: impl FnOnce(&PopupElement)) {
    remove(element);
}

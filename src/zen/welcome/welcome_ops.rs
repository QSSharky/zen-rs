// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Observed tri-state of the module-level `_adBlocker` (`ZenWelcome.mjs:41`).
/// All three states directly observed at the assignment sites; nothing
/// fabricated:
/// - `Undefined`: declared `let _adBlocker;` (`:41`), reset to `undefined`
///   (`:418`); the cached-getter guard tests `_adBlocker !== undefined`
///   (`:44`).
/// - `Null`: `_adBlocker = null` on the absent branch of the `:52` ternary
///   (`installed[0] || !found[0]?.sourceURI ? null : found[0]`) and on the
///   catch path (`:55`).
/// - `Addon`: `_adBlocker = found[0]` on the found branch (`:52`) — the
///   addon object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdBlockerState {
    /// Uninitialized (`:41`) or reset to `undefined` (`:418`).
    Undefined,
    /// `_adBlocker = null` (`:52` absent branch, `:55` catch).
    Null,
    /// `_adBlocker = found[0]` (`:52`) — the installed addon object.
    Addon,
}

/// Clean-room `skip()` of the block-ads welcome card (`src/zen/welcome/ZenWelcome.mjs:789-791`, Q3046)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn skip(ad_blocker: AdBlockerState) -> bool {
    matches!(ad_blocker, AdBlockerState::Null)
}

/// Clean-room `get textContainer()` (Q3147 —
/// `src/zen/welcome/ZenWelcome.mjs:246`): the sidebar-content
/// container getter — the ONE-expression delegation
/// `document.getElementById("zen-welcome-page-sidebar-content")`
/// — the VERBATIM id (the ambient DOM FFI is the seam; the id
/// lives IN the port — B115/B118/B119 literal precedent). The
/// thin-getter family: content_container (Q3148),
/// buttons_container (Q3149), back_button (Q3150) — the B124
/// overflows thin-getter + B128 workspace_uuid RAW-passthrough
/// precedents. QUIRK (probe P5b): the "sidebar" prefix VARIES
/// per getter — NOT uniform; each id is DISTINCT (P5d).
pub fn text_container(get_element_by_id: impl FnOnce(&str) -> u64) -> u64 {
    // JS: return document.getElementById("zen-welcome-page-sidebar-content");
    get_element_by_id("zen-welcome-page-sidebar-content")
}

/// Clean-room `get contentContainer()` (Q3148 —
/// `src/zen/welcome/ZenWelcome.mjs:250`): the content container
/// getter — `document.getElementById("zen-welcome-page-content")`
/// — the VERBATIM id. QUIRK (probe P5b): NO "sidebar" prefix
/// (unlike text_container/buttons_container — the ids are
/// near-identical but DISTINCT, P5d).
pub fn content_container(get_element_by_id: impl FnOnce(&str) -> u64) -> u64 {
    // JS: return document.getElementById("zen-welcome-page-content");
    get_element_by_id("zen-welcome-page-content")
}

/// Clean-room `get buttonsContainer()` (Q3149 —
/// `src/zen/welcome/ZenWelcome.mjs:254`): the sidebar-buttons
/// container getter —
/// `document.getElementById("zen-welcome-page-sidebar-buttons")`
/// — the VERBATIM id (the "sidebar" prefix PRESENT here, P5b).
pub fn buttons_container(get_element_by_id: impl FnOnce(&str) -> u64) -> u64 {
    // JS: return document.getElementById("zen-welcome-page-sidebar-buttons");
    get_element_by_id("zen-welcome-page-sidebar-buttons")
}

/// Clean-room `get backButton()` (Q3150 —
/// `src/zen/welcome/ZenWelcome.mjs:258`): the back-button
/// getter — `document.getElementById("zen-welcome-back")` — the
/// VERBATIM id (NO "page-" infix — the shortest id of the family,
/// P5b). Consumer: the init() click listener (:275 — the back()
/// flow, Q3153/Q3155 queued).
pub fn back_button(get_element_by_id: impl FnOnce(&str) -> u64) -> u64 {
    // JS: return document.getElementById("zen-welcome-back");
    get_element_by_id("zen-welcome-back")
}

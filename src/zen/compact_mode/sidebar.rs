// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Units of the compact-mode singleton
//! (`src/zen/compact-mode/ZenCompactMode.mjs`; queue Q0814 `sidebar`,
//! Q0813 `sidebarIsOnRight`, Q0832 `_updateSidebarIsOnRight`, Q0833
//! `toggleSidebar`).
//!
//! Original observation: `get sidebar() { return gNavToolbox; }`
//! (`:202-204`) — an identity forwarder of the bare chrome global
//! `gNavToolbox` (no import line binds it in the file). The same global is
//! forwarded by the vertical-tabs manager's `navigatorToolbox` getter
//! (`ZenVerticalTabsManager.mjs:51-53`, its own queue position — a distinct
//! name over the same carrier, defined in `zen::common`). The sibling
//! `get sidebarIsOnRight()` (`:192-200`, prefs-backed
//! `"zen.tabs.vertical.right-side"` with a `_sidebarIsOnRight` cache) is
//! modeled below (Q0813) over the injected cache cell; the second cache
//! write site `_updateSidebarIsOnRight` (`:596-600` — the pref observer
//! registered at `:96-99`) is modeled below as well (Q0832). The global's
//! value is host state, injected as the computed handle, never fabricated.
//!
//! Canonical-name note: the queue name `sidebar` also covers
//! `ZenSessionManager.sys.mjs:467` (`get #sidebar() { return
//! this.#sidebarObject.data; }`) and `:475` (`set #sidebar(data) {
//! this.#sidebarObject.data = data; }`) — different bodies, covered by
//! canonical-name match; equivalence unverified (recorded in FINDINGS,
//! B013 `currentBrowser`/Q0633 precedent).

use crate::zen::common::NavToolbox;

/// Sidebar (`sidebar`, `ZenCompactMode.mjs:202-204`, Q0814).
///
/// `get sidebar() { return gNavToolbox; }` — an identity forwarder of the
/// injected global value. No DOM, no `Services`, no unknown kind.
#[must_use]
pub fn sidebar(gnav_toolbox: NavToolbox) -> NavToolbox {
    gnav_toolbox
}

/// Cached sidebar side (`sidebarIsOnRight`,
/// `ZenCompactMode.mjs:192-200`, Q0813).
///
/// Original observation:
/// ```js
/// get sidebarIsOnRight() {
///     if (typeof this._sidebarIsOnRight !== "undefined") {
///         return this._sidebarIsOnRight;
///     }
///     this._sidebarIsOnRight = Services.prefs.getBoolPref(
///         "zen.tabs.vertical.right-side"
///     );
///     return this._sidebarIsOnRight;
/// },
/// ```
/// The receiver member `_sidebarIsOnRight` is the cache: `undefined` (the
/// field's initial state — no assignment site precedes the getter in the
/// file) takes the pref read; the assignment at `:196` makes the cache
/// write observable, so the carrier is the injected `&mut Option<bool>`
/// (`undefined` folds to `None` — B014 fold precedent). The observed write
/// sites (`:196` here, `:597` in `_updateSidebarIsOnRight`) assign only the
/// `getBoolPref` result, so a `null` in the cache (which `typeof` would
/// treat as a hit, not `undefined`) is unreachable through observed
/// producers — recorded, not dropped.
/// `Services` is a bare chrome global (no import line binds it in the
/// file); the `"zen.tabs.vertical.right-side"` read is injected as the
/// `FnOnce` target, never fabricated. The pref's non-bool value domain is
/// unobserved at this position — recorded as unknown; the carrier is `bool`
/// (B013 `theme_modifier` Q0805 precedent). The queue's `no_op_risk=medium`
/// rationale: both sides are distinct — a cache hit returns the cached
/// value without reading the pref; a miss reads, caches, and returns.
///
/// Observed consumers (truthiness reads, all in-file): `:477`, `:479`,
/// `:515`, `:523`, `:619`. No DOM, no receiver carrier beyond the cache.
pub fn sidebar_is_on_right(
    cache: &mut Option<bool>,
    get_right_side_pref: impl FnOnce() -> bool,
) -> bool {
    if let Some(cached) = *cache {
        return cached;
    }
    let value = get_right_side_pref();
    *cache = Some(value);
    value
}

/// `_updateSidebarIsOnRight` (`_updateSidebarIsOnRight`,
/// `ZenCompactMode.mjs:596-600`, Q0832).
///
/// Original observation:
/// ```js
/// _updateSidebarIsOnRight() {
///     this._sidebarIsOnRight = Services.prefs.getBoolPref(
///         "zen.tabs.vertical.right-side"
///     );
/// },
/// ```
/// The second cache write site: an unconditional read + write of the same
/// cache member `_sidebarIsOnRight` and the same pref key
/// `"zen.tabs.vertical.right-side"` as the `sidebarIsOnRight` getter (Q0813)
/// — the key literal is pinned. The observed registration site: `:96-99`
/// (`init()` — `const tabIsRightObserver =
/// this._updateSidebarIsOnRight.bind(this); Services.prefs.addObserver(
/// "zen.tabs.vertical.right-side", tabIsRightObserver);`) — a pref observer
/// callback; every notification re-reads and overwrites the cache (no
/// short-circuit, unlike the getter's hit side). `undefined` (the field's
/// initial state) folds to `None` — the same carrier as the getter's cache
/// cell (B014/B015 fold precedent). `Services` is a bare chrome global (no
/// import line binds it in the file); the pref read is injected as the
/// `FnOnce` target, never fabricated. The pref's non-bool value domain is
/// unobserved at this position — recorded as unknown (B013 `theme_modifier`
/// Q0805 precedent). The queue's `no_op_risk=medium`/`complexity=complex`
/// flags: the `Services.prefs` FFI dependency, resolved by injection (the
/// Q0705 `toggle_expand` precedent). No DOM, no receiver carrier beyond the
/// cache.
pub fn update_sidebar_is_on_right(
    cache: &mut Option<bool>,
    get_right_side_pref: impl FnOnce() -> bool,
) {
    *cache = Some(get_right_side_pref());
}

/// The `zen-user-show` attribute literal of the sidebar element.
///
/// Observed at `ZenCompactMode.mjs:603` (this unit's `toggleAttribute`),
/// `:188` (`removeAttribute`) and `:1021` (`hasAttribute`) — the latter two
/// are other positions — and styled at `sidebar.inc.css:160`. Pinned as a
/// constant so the unit's literal and its observation share one source.
pub const ZEN_USER_SHOW_ATTR: &str = "zen-user-show";

/// Toggle the sidebar's user-show attribute (`toggleSidebar`,
/// `ZenCompactMode.mjs:602-604`, Q0833).
///
/// Original observation:
/// ```js
/// toggleSidebar() {
///     this.sidebar.toggleAttribute("zen-user-show");
/// },
/// ```
/// The receiver member `sidebar` is the `get sidebar()` getter (`:202-204`,
/// Q0814 — modeled above): an identity forwarder of the bare chrome global
/// `gNavToolbox`, so the unit's receiver is the injected `NavToolbox`
/// carrier — the same carrier as the vertical-tabs manager's positions (its
/// doc records the shared global). The `toggleAttribute` method call — no
/// force argument, i.e. a true toggle of the attribute's presence — is
/// host-side DOM state: the method is injected as the `FnOnce` target taking
/// the receiver and the attribute name, never fabricated
/// (`rebuild_urlbar_menus` Q0725 precedent). The attribute literal is
/// pinned by `ZEN_USER_SHOW_ATTR`. Observed consumer: `zen-sets.js:42`
/// (`cmd_zenCompactModeShowSidebar: () =>
/// gZenCompactModeManager.toggleSidebar()`). No DOM, no FFI, no unknown
/// kind.
pub fn toggle_sidebar(toolbox: NavToolbox, toggle_attribute: impl FnOnce(NavToolbox, &str)) {
    toggle_attribute(toolbox, ZEN_USER_SHOW_ATTR);
}

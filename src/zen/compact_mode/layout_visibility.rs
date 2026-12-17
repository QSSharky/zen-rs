// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Layout-visibility control family of the compact-mode singleton
//! (`src/zen/compact-mode/ZenCompactMode.mjs`, queue Q0967/Q0968/
//! Q0969/Q0971/Q0974/Q0975).
//!
//! Original observation: the hide family (`hideSidebar` `:313-317`,
//! `hideToolbar` `:319-323`, `hideBoth` `:325-329`) writes the two
//! VERBATIM prefs (`zen.view.compact.hide-tabbar`,
//! `zen.view.compact.hide-toolbar`) through `Services.prefs.setBoolPref`
//! and finishes with `this._dispatchLayoutUpdate()`; the dispatcher
//! (`_dispatchLayoutUpdate` `:370-372`) fires
//! `window.dispatchEvent(new CustomEvent("ZenCompactMode:LayoutUpdate"))`;
//! the canHide gates (`canHideSidebar` `:413-418` — `||` chain;
//! `canHideToolbar` `:420-425` — `&&` chain + negation) read the prefs
//! and the `gZenVerticalTabsManager._hasSetSingleToolbar` host flag.
//! The `Services.prefs` / `window.dispatchEvent` /
//! `gZenVerticalTabsManager` resolutions are host-side seams; the
//! leading-`_` convention is DROPPED for the dispatcher (the module
//! precedent: `_updateSidebarIsOnRight` → `update_sidebar_is_on_right`,
//! `sidebar.rs:57` — DONE with the underscore stripped).

/// Hide the sidebar (`hideSidebar()`,
/// `src/zen/compact-mode/ZenCompactMode.mjs:313`, Q0967 — size 5):
/// `Services.prefs.setBoolPref("zen.view.compact.hide-tabbar", true);
/// Services.prefs.setBoolPref("zen.view.compact.hide-toolbar", false);
/// this._dispatchLayoutUpdate();` — the hide-tabbar leg FIRST (probe
/// P1 order witness: tabbar-true → toolbar-false → dispatch), then
/// the hide-toolbar leg set to `false` (the mirror of hideToolbar),
/// then the layout-update dispatch LAST. Both pref literals are
/// VERBATIM in the port.
pub fn hide_sidebar(
    mut set_bool_pref: impl FnMut(&str, bool),
    dispatch_layout_update: impl FnOnce(),
) {
    // JS: Services.prefs.setBoolPref("zen.view.compact.hide-tabbar", true);
    set_bool_pref("zen.view.compact.hide-tabbar", true);
    // JS: Services.prefs.setBoolPref("zen.view.compact.hide-toolbar", false);
    set_bool_pref("zen.view.compact.hide-toolbar", false);
    // JS: this._dispatchLayoutUpdate(); — LAST.
    dispatch_layout_update();
}

/// Hide the toolbar (`hideToolbar()`,
/// `src/zen/compact-mode/ZenCompactMode.mjs:319`, Q0968 — size 5):
/// `Services.prefs.setBoolPref("zen.view.compact.hide-toolbar", true);
/// Services.prefs.setBoolPref("zen.view.compact.hide-tabbar", false);
/// this._dispatchLayoutUpdate();` — the MIRROR of hide_sidebar: the
/// hide-toolbar leg FIRST (probe P2 order witness: toolbar-true →
/// tabbar-false → dispatch), then hide-tabbar set to `false`, then
/// the dispatch LAST. Both pref literals are VERBATIM.
pub fn hide_toolbar(
    mut set_bool_pref: impl FnMut(&str, bool),
    dispatch_layout_update: impl FnOnce(),
) {
    // JS: Services.prefs.setBoolPref("zen.view.compact.hide-toolbar", true);
    set_bool_pref("zen.view.compact.hide-toolbar", true);
    // JS: Services.prefs.setBoolPref("zen.view.compact.hide-tabbar", false);
    set_bool_pref("zen.view.compact.hide-tabbar", false);
    // JS: this._dispatchLayoutUpdate(); — LAST.
    dispatch_layout_update();
}

/// Hide both (`hideBoth()`, `src/zen/compact-mode/ZenCompactMode.mjs:
/// 325`, Q0969 — size 5): `Services.prefs.setBoolPref(
/// "zen.view.compact.hide-tabbar", true); Services.prefs.setBoolPref(
/// "zen.view.compact.hide-toolbar", true); this._dispatchLayoutUpdate();`
/// — BOTH prefs set to `true` (probe P3: tabbar-true → toolbar-true →
/// dispatch); the dispatch LAST. Both pref literals are VERBATIM.
pub fn hide_both(mut set_bool_pref: impl FnMut(&str, bool), dispatch_layout_update: impl FnOnce()) {
    // JS: Services.prefs.setBoolPref("zen.view.compact.hide-tabbar", true);
    set_bool_pref("zen.view.compact.hide-tabbar", true);
    // JS: Services.prefs.setBoolPref("zen.view.compact.hide-toolbar", true);
    set_bool_pref("zen.view.compact.hide-toolbar", true);
    // JS: this._dispatchLayoutUpdate(); — LAST.
    dispatch_layout_update();
}

/// Dispatch the layout update (`_dispatchLayoutUpdate()` — the
/// leading-`_` convention DROPPED (the module precedent:
/// `update_sidebar_is_on_right`) — `src/zen/compact-mode/
/// ZenCompactMode.mjs:370`, Q0971 — size 3): `window.dispatchEvent(
/// new CustomEvent("ZenCompactMode:LayoutUpdate"));` — the
/// `window.dispatchEvent` + `CustomEvent` construction are host-side
/// (the seam receives the VERBATIM event name — probe P4); the port
/// carries the literal `ZenCompactMode:LayoutUpdate` (colon + PascalCase
/// segments — VERBATIM).
pub fn dispatch_layout_update(dispatch_event: impl FnOnce(&str)) {
    // JS: window.dispatchEvent(new CustomEvent("ZenCompactMode:LayoutUpdate"));
    // — the event-name literal is VERBATIM (colon included).
    dispatch_event("ZenCompactMode:LayoutUpdate");
}

/// The can-hide-sidebar gate (`get canHideSidebar()`,
/// `src/zen/compact-mode/ZenCompactMode.mjs:413`, Q0974 — size 6):
/// `return Services.prefs.getBoolPref("zen.view.compact.hide-tabbar")
/// || gZenVerticalTabsManager._hasSetSingleToolbar;` — the `||` chain:
/// the hide-tabbar pref OR the `_hasSetSingleToolbar` host flag (probe
/// P5: pref-true wins; the flag is the fallback; both-false → false).
/// The pref literal is VERBATIM; the `_hasSetSingleToolbar` read is
/// host-side (the computed `bool` input).
pub fn can_hide_sidebar(
    get_bool_pref: impl FnOnce(&str) -> bool,
    has_set_single_toolbar: bool,
) -> bool {
    // JS: getBoolPref("zen.view.compact.hide-tabbar") || _hasSetSingleToolbar
    get_bool_pref("zen.view.compact.hide-tabbar") || has_set_single_toolbar
}

/// The can-hide-toolbar gate (`get canHideToolbar()`,
/// `src/zen/compact-mode/ZenCompactMode.mjs:420`, Q0975 — size 6):
/// `return Services.prefs.getBoolPref("zen.view.compact.hide-toolbar")
/// && !gZenVerticalTabsManager._hasSetSingleToolbar;` — the `&&` chain
/// with the NEGATION of the host flag (probe P6: pref-true +
/// flag-false → true; pref-true + flag-true → false; pref-false →
/// false). The pref literal is VERBATIM (distinct from the sidebar
/// gate's); the `!_hasSetSingleToolbar` negation is host-side input.
pub fn can_hide_toolbar(
    get_bool_pref: impl FnOnce(&str) -> bool,
    has_set_single_toolbar: bool,
) -> bool {
    // JS: getBoolPref("zen.view.compact.hide-toolbar") && !_hasSetSingleToolbar
    get_bool_pref("zen.view.compact.hide-toolbar") && !has_set_single_toolbar
}

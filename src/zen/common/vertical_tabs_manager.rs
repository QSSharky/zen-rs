// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Units of the vertical-tabs manager object
//! (`src/zen/common/modules/ZenVerticalTabsManager.mjs`; queue Q0706
//! `navigatorToolbox`, Q0705 `toggleExpand`).
//!
//! Original observation: the manager is an object literal (methods like
//! `toggleExpand` at `:45-49`, `initRightSideOrderContextMenu` at `:55`);
//! the `navigatorToolbox` getter (`:51-53`) is an identity forwarder of the
//! bare chrome global `gNavToolbox` — no import line binds it in the file
//! (the in-file consumer `:682` reads it as `const toolbox = gNavToolbox;`
//! for `_updateMaxWidth` — a separate position). The global's value is host
//! state, injected as the computed handle, never fabricated. The same
//! global is forwarded by the compact-mode `sidebar` getter
//! (`ZenCompactMode.mjs:202-204`, its own queue position — a distinct name
//! over the same carrier).

/// Opaque handle for the global `gNavToolbox` chrome element.
///
/// The `identity` tag stands for JS reference identity of the element; no
/// element member is read or modeled at these positions. Model-level
/// carrier: the tag is not an original member — recorded (B013 `GlanceNode`
/// precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavToolbox {
    /// Model-level identity tag for the element's reference identity (not
    /// an observed member; recorded).
    pub identity: u64,
}

/// Navigator toolbox (`navigatorToolbox`,
/// `ZenVerticalTabsManager.mjs:51-53`, Q0706).
///
/// `get navigatorToolbox() { return gNavToolbox; }` — an identity
/// forwarder of the injected global value. No DOM, no `Services`, no
/// unknown kind.
#[must_use]
pub fn navigator_toolbox(gnav_toolbox: NavToolbox) -> NavToolbox {
    gnav_toolbox
}

/// Sidebar-expansion toggle (`toggleExpand`,
/// `ZenVerticalTabsManager.mjs:45-49`, Q0705).
///
/// Original observation:
/// ```js
/// toggleExpand() {
///     const newVal = !Services.prefs.getBoolPref("zen.view.sidebar-expanded");
///     Services.prefs.setBoolPref("zen.view.sidebar-expanded", newVal);
///     Services.prefs.setBoolPref("zen.view.use-single-toolbar", false);
/// },
/// ```
/// `Services` is a bare chrome global here (no import line binds it in the
/// file — the same bare-global pattern as `gNavToolbox` above); its value is
/// host state on the `Services.prefs` side (FFI boundary). The read
/// (`getBoolPref`, no default argument) and the two writes are injected as
/// closure targets, never fabricated; the pref keys are the observed string
/// literals. The read's non-bool value domain (what a corrupted pref could
/// yield — `getBoolPref` without a default may throw) is unobserved at this
/// position — recorded as unknown; the carrier is `bool` and the throw side
/// is not modeled (B013 `theme_modifier` Q0805 precedent).
///
/// Observed consumer: `zen-sets.js:118`
/// (`cmd_zenToggleSidebar: () => gZenVerticalTabsManager.toggleExpand()`).
/// The queue's `no_op_risk=medium` rationale: the read-flip-write chain is
/// explicit — the inverted value goes to the first key, the second key
/// receives the strict literal `false`, in that order. The setter target is
/// `FnMut` (not `FnOnce`): the observed body calls the single
/// `Services.prefs.setBoolPref` method twice — the seam is a stateful
/// service, repeatable and mutable across calls.
/// No DOM, no receiver.
pub fn toggle_expand(get_expanded: impl FnOnce() -> bool, mut set_pref: impl FnMut(&str, bool)) {
    let new_val = !get_expanded();
    set_pref("zen.view.sidebar-expanded", new_val);
    set_pref("zen.view.use-single-toolbar", false);
}

/// Opaque handle for the global `gURLBar` chrome element.
///
/// The `identity` tag stands for JS reference identity of the element; no
/// element member is read or modeled at these positions. Model-level
/// carrier: the tag is not an observed member — recorded (B013 `GlanceNode`
/// / B014 `NavToolbox` precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct URLBar {
    /// Model-level identity tag for the element's reference identity (not
    /// an observed member; recorded).
    pub identity: u64,
}

/// Rebuild the URL bar menus (`rebuildURLBarMenus`,
/// `ZenVerticalTabsManager.mjs:668-670`, Q0725).
///
/// Original observation: `rebuildURLBarMenus() { gURLBar.updatePlaceholder(); }`
/// — the manager's bare chrome global `gURLBar` (no import line binds it in
/// the file; the in-file consumers `:334`/`:339`/`:343`/`:345` read it bare)
/// receives the `updatePlaceholder` method call. The global's value and the
/// method's body are host state: the receiver is injected as the carrier and
/// the method as the `FnOnce` target, never fabricated. The method name
/// lives host-side at the seam boundary — the unit's observable content is
/// the receiver forwarding. Observed consumer: `:661` (inside the toolbar
/// update try block, before the transition reset). No DOM read by the unit.
pub fn rebuild_urlbar_menus(urlbar: URLBar, update_placeholder: impl FnOnce(URLBar)) {
    update_placeholder(urlbar);
}

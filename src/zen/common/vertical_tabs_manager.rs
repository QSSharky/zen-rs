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

/// Clean-room port: Navigator toolbox (`navigatorToolbox`, `ZenVerticalTabsManager.mjs:51-53`, Q0831)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn navigator_toolbox(gnav_toolbox: NavToolbox) -> NavToolbox {
    gnav_toolbox
}

/// Clean-room port: Sidebar-expansion toggle (`toggleExpand`, `ZenVerticalTabsManager.mjs:45-49`, Q0830)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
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

/// Clean-room port: Rebuild the URL bar menus (`rebuildURLBarMenus`, `ZenVerticalTabsManager.mjs:668-670`, Q0850)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn rebuild_urlbar_menus(urlbar: URLBar, update_placeholder: impl FnOnce(URLBar)) {
    update_placeholder(urlbar);
}

// ---- B246: the vertical-tabs right-side toggle (Q0854 —
//      src/zen/common/modules/ZenVerticalTabsManager.mjs:702-705).

/// Clean-room port: the vertical-tabs right-side toggle
/// (`toggleTabsOnRight()`,
/// `src/zen/common/modules/ZenVerticalTabsManager.mjs:702-705`, Q0854 —
/// size 4; object-literal method → free-fn convention — the
/// toggle_expand/navigator_toolbox precedent in THIS file): JS :703-704 —
/// `const newVal = !Services.prefs.getBoolPref("zen.tabs.vertical.right-side");
/// Services.prefs.setBoolPref("zen.tabs.vertical.right-side", newVal);`. The
/// SEAM is the EXACT toggle_expand precedent shape (above — :44):
/// `get_right_side: impl FnOnce() -> bool` (the READ key is baked INTO the
/// host-side closure — 0-arg seam) + `set_pref: impl FnMut(&str, bool)` (the
/// WRITE key is a port-owned VERBATIM literal — the toggle_expand
/// «zen.view.sidebar-expanded» precedent). The dotted key (dots, NOT
/// underscores) is ALSO port-owned by the SISTER read port
/// are_tabs_on_right_side (Q0573, boosts/manager_ops.rs:809 — a different
/// family over the same key DATA; no collision — the canonical name
/// toggle_tabs_on_right is free; probe P1.3). Services.prefs — bare chrome
/// globals (FFI-side — the ui_migration module-header precedent). The port
/// coerces NOTHING (strict boolean write — probe P1.7; the Q0573
/// cross-reference). Probe b246_probe.js P1.1-P1.7 (7/7 first-run pure
/// ASCII).
pub fn toggle_tabs_on_right(
    get_right_side: impl FnOnce() -> bool,
    mut set_pref: impl FnMut(&str, bool),
) {
    // JS :703-704 — const newVal = !Services.prefs.getBoolPref(
    //     "zen.tabs.vertical.right-side");
    // Services.prefs.setBoolPref("zen.tabs.vertical.right-side", newVal);
    let new_val = !get_right_side();
    set_pref("zen.tabs.vertical.right-side", new_val);
}

// ---- B247: the vertical-tabs areas rebuild (Q0851 —
//      src/zen/common/modules/ZenVerticalTabsManager.mjs:672-676).

/// Clean-room port: the vertical-tabs areas rebuild (`rebuildAreas()`,
/// `src/zen/common/modules/ZenVerticalTabsManager.mjs:672-676`, Q0851 —
/// size 5; object-literal method → free-fn convention — the
/// rebuild_urlbar_menus forwarding precedent in THIS file :65): JS
/// :673-675 — `CustomizableUI.zenInternalCU._rebuildRegisteredAreas(
/// /* zenDontRebuildCollapsed */ true);`. The literal `true` OVERRIDES
/// the callee default `false` (CustomizableUI-sys-mjs.patch:139-140 —
/// `_rebuildRegisteredAreas(zenDontRebuildCollapsed = false)`) — the
/// literal AND the comment are port-owned VERBATIM. The SEAM is the
/// FFI target itself: `rebuild_registered_areas: impl FnOnce(bool)`
/// (1-arg shape — probe P1.3 arity witness). The carrier
/// CustomizableUI.zenInternalCU is a bare chrome global (FFI-side —
/// the host bakes it into the seam closure; the toggle_expand
/// host-closure precedent in THIS file). Consumers (:244/:557 —
/// internal `this.rebuildAreas()` calls) ride HOST-SIDE. The JS
/// method RETURNS NOTHING (undefined) — the port returns `()`
/// (probe P1.7). Probe b247_probe.js P1.1-P1.7 (7/7 first-run pure
/// ASCII).
pub fn rebuild_areas(rebuild_registered_areas: impl FnOnce(bool)) {
    // JS :673-675 — CustomizableUI.zenInternalCU._rebuildRegisteredAreas(
    //     /* zenDontRebuildCollapsed */ true
    // );
    // The literal overrides the callee default `false` — port-owned
    // VERBATIM (the comment mirror keeps the flag's name).
    rebuild_registered_areas(true);
}

// ---- B248: the vertical-tabs lazy-preference registration
//      (Q0844 — src/zen/common/modules/ZenVerticalTabsManager.mjs:256-291).

/// Clean-room port: the vertical-tabs lazy-preference registration
/// (`initializePreferences(updateEvent)`,
/// `src/zen/common/modules/ZenVerticalTabsManager.mjs:256-291`, Q0844 —
/// size 37; object-literal method → free-fn convention — the
/// rebuild_urlbar_menus forwarding precedent in THIS file :65): JS
/// :257-290 — FIVE `XPCOMUtils.defineLazyPreferenceGetter(this,
/// propName, prefKey, default, updateEvent)` calls. The FFI target
/// DISPATCHES on the default type (4 boolean getters + 1 numeric
/// getter — the 5th default is the number `300`); the port mirrors
/// that dispatch with TWO typed seams (the Q1210 setup_preferences
/// precedent in glance/manager_lifecycle.rs:443 — ONE bool seam
/// there, TWO here). The `updateEvent` param (:256) flows into ALL
/// FIVE calls as the 5th arg — the port forwards the SAME binding
/// (identity is static: one variable in five call sites; probe P1.6
/// witnesses the forwarding). The literals (prop names, pref keys,
/// defaults `true`/`false`/`false`/`false`/`300`) are port-owned
/// VERBATIM. The carrier `this` is a bare chrome global (FFI-side —
/// the host bakes it into the seam closures; the toggle_expand
/// host-closure precedent in THIS file). The JS method RETURNS
/// NOTHING (undefined) — the port returns `()` (probe P1.7). Probe
/// b248_probe.js P1.1-P1.7 (8th consecutive first-run pure ASCII).
pub fn initialize_preferences(
    update_event: &dyn Fn(),
    mut define_bool_preference_getter: impl FnMut(&str, &str, bool, &dyn Fn()),
    mut define_int_preference_getter: impl FnMut(&str, &str, i32, &dyn Fn()),
) {
    // JS :257-263 — _prefsVerticalTabs / zen.tabs.vertical / true.
    define_bool_preference_getter(
        "_prefsVerticalTabs",
        "zen.tabs.vertical",
        true,
        update_event,
    );
    // JS :264-270 — _prefsRightSide / zen.tabs.vertical.right-side /
    // false. CROSS-REF: the same key is WRITTEN by
    // toggle_tabs_on_right (Q0854, THIS file) — read vs write roles.
    define_bool_preference_getter(
        "_prefsRightSide",
        "zen.tabs.vertical.right-side",
        false,
        update_event,
    );
    // JS :271-277 — _prefsUseSingleToolbar / zen.view.use-single-toolbar
    // / false.
    define_bool_preference_getter(
        "_prefsUseSingleToolbar",
        "zen.view.use-single-toolbar",
        false,
        update_event,
    );
    // JS :278-284 — _prefsSidebarExpanded / zen.view.sidebar-expanded /
    // false.
    define_bool_preference_getter(
        "_prefsSidebarExpanded",
        "zen.view.sidebar-expanded",
        false,
        update_event,
    );
    // JS :285-290 — _prefsSidebarExpandedMaxWidth /
    // zen.view.sidebar-expanded.max-width / 300 (INT — the numeric
    // default; getIntPref reads the same key HOST-SIDE).
    define_int_preference_getter(
        "_prefsSidebarExpandedMaxWidth",
        "zen.view.sidebar-expanded.max-width",
        300,
        update_event,
    );
}

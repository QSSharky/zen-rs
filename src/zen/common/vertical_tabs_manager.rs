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

/// Clean-room port: Navigator toolbox (`navigatorToolbox`, `ZenVerticalTabsManager.mjs:51-53`, Q0706)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn navigator_toolbox(gnav_toolbox: NavToolbox) -> NavToolbox {
    gnav_toolbox
}

/// Clean-room port: Sidebar-expansion toggle (`toggleExpand`, `ZenVerticalTabsManager.mjs:45-49`, Q0705)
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

/// Clean-room port: Rebuild the URL bar menus (`rebuildURLBarMenus`, `ZenVerticalTabsManager.mjs:668-670`, Q0725)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn rebuild_urlbar_menus(urlbar: URLBar, update_placeholder: impl FnOnce(URLBar)) {
    update_placeholder(urlbar);
}

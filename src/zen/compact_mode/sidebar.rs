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

/// Clean-room port: Sidebar (`sidebar`, `ZenCompactMode.mjs:202-204`, Q0814). `get sidebar() { return gNavToolbox; }` — an identity forwarder of the
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn sidebar(gnav_toolbox: NavToolbox) -> NavToolbox {
    gnav_toolbox
}

/// Clean-room port: Cached sidebar side (`sidebarIsOnRight`, `ZenCompactMode.mjs:192-200`, Q0813)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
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

/// Clean-room port: `_updateSidebarIsOnRight` (`_updateSidebarIsOnRight`, `ZenCompactMode.mjs:596-600`, Q0832)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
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

/// Clean-room port: Toggle the sidebar's user-show attribute (`toggleSidebar`, `ZenCompactMode.mjs:602-604`, Q0833)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn toggle_sidebar(toolbox: NavToolbox, toggle_attribute: impl FnOnce(NavToolbox, &str)) {
    toggle_attribute(toolbox, ZEN_USER_SHOW_ATTR);
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

pub const TITLEBAR_BUTTONBOX_CONTAINER_SELECTOR: &str = ".titlebar-buttonbox-container";
pub const NAV_BAR_TITLEBAR_BUTTONBOX_CONTAINER_SELECTOR: &str =
    "#nav-bar .titlebar-buttonbox-container";
pub const ACTUAL_WINDOW_BUTTONS_OVERFLOWS: &str = "false";

/// Pure `window-buttons` container; no DOM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowButtons {
    pub id: String,
    pub overflows: bool,
}

impl WindowButtons {
    #[must_use]
    pub fn new(id: impl Into<String>, overflows: bool) -> Self {
        Self {
            id: id.into(),
            overflows,
        }
    }
}

/// Clean-room `get actualWindowButtons()`.
///
/// Original `ZenVerticalTabsManager.mjs`: cached `__actualWindowButtons`, `isWindowsStyledButtons`,
/// `document.querySelector`, `.titlebar-buttonbox-container` or `#nav-bar .titlebar-buttonbox-container`,
/// `setAttribute("overflows","false")`, then cached return. No DOM/cache mutation; no unknown kind.
/// Caller supplies cached and already-queried `querySelector` results. `None` no match.
#[must_use]
pub fn actual_window_buttons<'a>(
    cached: Option<&'a WindowButtons>,
    is_windows_styled_buttons: bool,
    titlebar_buttonbox_container: Option<&'a WindowButtons>,
    nav_bar_titlebar_buttonbox_container: Option<&'a WindowButtons>,
) -> Option<&'a WindowButtons> {
    if let Some(cached) = cached {
        return Some(cached);
    }
    if is_windows_styled_buttons {
        nav_bar_titlebar_buttonbox_container
    } else {
        titlebar_buttonbox_container
    }
}

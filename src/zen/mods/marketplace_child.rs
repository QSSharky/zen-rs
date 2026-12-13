// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// `document.getElementById("install-theme")` target.
pub const ACTION_BUTTON_ID: &str = "install-theme";

/// `document.getElementById("install-theme-uninstall")` target.
pub const ACTION_BUTTON_UNINSTALL_ID: &str = "install-theme-uninstall";

/// Pure subset of an action-button element; no Firefox DOM is fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActionButton {
    pub id: String,
}

impl ActionButton {
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self { id: id.into() }
    }
}

/// Clean-room `get actionButton()`: find `install-theme`, or `None` if absent. Original `ZenModsMarketplaceChild.sys.mjs` returns `document.getElementById("install-theme")`
/// details: FUNCTIONS.md (action_button).
#[must_use]
pub fn action_button(elements: &[ActionButton]) -> Option<&ActionButton> {
    elements
        .iter()
        .find(|element| element.id == ACTION_BUTTON_ID)
}

/// Clean-room `get actionButtonUninstall()`: find `install-theme-uninstall`, or `None` if absent. Original `ZenModsMarketplaceChild.sys.mjs` returns `document.getElementById("install-theme-uninstall")`
/// details: FUNCTIONS.md (action_button_uninstall).
#[must_use]
pub fn action_button_uninstall(elements: &[ActionButton]) -> Option<&ActionButton> {
    elements
        .iter()
        .find(|element| element.id == ACTION_BUTTON_UNINSTALL_ID)
}

/// Requested pure effects from original `async addButtons()`; no DOM/events are fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddButtonsOutcome {
    pub error_message_hidden: bool,
    pub action_button_shown: bool,
    pub action_button_uninstall_shown: bool,
    pub install_click_listener: bool,
    pub uninstall_click_listener: bool,
}

/// Clean-room `async addButtons()`. Original `ZenModsMarketplaceChild.sys.mjs`: if no `actionButton` or `actionButtonUninstall`, return
/// details: FUNCTIONS.md (add_buttons).
#[must_use]
pub fn add_buttons(
    action_button: Option<&ActionButton>,
    action_button_uninstall: Option<&ActionButton>,
    is_theme_installed: bool,
) -> Option<AddButtonsOutcome> {
    action_button?;
    action_button_uninstall?;
    Some(AddButtonsOutcome {
        error_message_hidden: true,
        action_button_shown: !is_theme_installed,
        action_button_uninstall_shown: is_theme_installed,
        install_click_listener: true,
        uninstall_click_listener: true,
    })
}

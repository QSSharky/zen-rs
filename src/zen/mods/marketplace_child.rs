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

/// Clean-room `get actionButton()`: find `install-theme`, or `None` if absent.
///
/// Original `ZenModsMarketplaceChild.sys.mjs` returns `document.getElementById("install-theme")`.
/// No DOM, no FFI, no command execution, no unknown kind, no unsafe, no panic, no bounds access.
#[must_use]
pub fn action_button(elements: &[ActionButton]) -> Option<&ActionButton> {
    elements
        .iter()
        .find(|element| element.id == ACTION_BUTTON_ID)
}

/// Clean-room `get actionButtonUninstall()`: find `install-theme-uninstall`, or `None` if absent.
///
/// Original `ZenModsMarketplaceChild.sys.mjs` returns `document.getElementById("install-theme-uninstall")`.
/// No DOM, no FFI, no command execution, no unknown kind, no unsafe, no panic, no bounds access.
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

/// Clean-room `async addButtons()`.
///
/// Original `ZenModsMarketplaceChild.sys.mjs`: if no `actionButton` or `actionButtonUninstall`, return;
/// `errorMessage.classList.add("hidden")`, theme id + `isThemeInstalled`, hidden classes, `addEventListener("click",...)`.
/// `actionButton`, `actionButtonUninstall`, `actionButton` + `actionButtonUninstall`; no `document`, no DOM mutation,
/// no `addEventListener`, no `gBrowser`, no `SessionStore`, no `isThemeInstalled` async call, no unknown kind.
/// `is_theme_installed` caller-supplied; `None` missing action button. no no-op.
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

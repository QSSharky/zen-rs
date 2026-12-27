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

// ================================================================
// B262 EXTENSION: the marketplace-child actor message/event quintet
// (Q2042 checkForModUpdates :30 / Q2043 initiateModsMarketplace :36 /
// Q2046 isThemeInstalled :53 / Q2050 handleModUninstallEvent :135 /
// Q2051 handleModInstallationEvent :144 — ZenModsMarketplaceChild.sys.mjs).
// The family convention (the boosts/child_ops.rs + marketplace_parent.rs
// precedent): the actor-message dispatch rides an `impl FnOnce` seam +
// a private channel-literal const + a payload carrier; the DOM side
// effects (preventDefault / button.disabled) are RECORDED as comments,
// NEVER fabricated; the getAttribute read rides the ThemeButton carrier.
// ================================================================

/// Observed actor-message channel literal (Q2042, `:33`).
const CHECK_FOR_UPDATES_MESSAGE: &str = "ZenModsMarketplace:CheckForUpdates";
/// Observed actor-message channel literal (Q2046, `:54`).
const IS_MOD_INSTALLED_MESSAGE: &str = "ZenModsMarketplace:IsModInstalled";
/// Observed actor-message channel literal (Q2050, `:141`).
const UNINSTALL_MOD_MESSAGE: &str = "ZenModsMarketplace:UninstallMod";
/// Observed actor-message channel literal (Q2051, `:158`).
const INSTALL_MOD_MESSAGE: &str = "ZenModsMarketplace:InstallMod";
/// Observed button attribute name (Q2050 `:139` / Q2051 `:152`).
const ZEN_THEME_ID_ATTR: &str = "zen-theme-id";
/// Observed `setTimeout` delay (Q2043, `:40`).
const INITIATE_TIMEOUT_DELAY_MS: u32 = 0;

/// Pure subset of the `event.target` button; the ONLY DOM read the child
/// does on it is `getAttribute("zen-theme-id")`. The attribute value is
/// the observable (None = the attribute is absent, getAttribute null).
/// No Firefox DOM is fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeButton {
    theme_id: Option<String>,
}

impl ThemeButton {
    #[must_use]
    pub fn new(theme_id: Option<String>) -> Self {
        Self { theme_id }
    }

    /// Mirrors `button.getAttribute(name)` for the observed zen-theme-id
    /// attribute; ANY other name (or an absent attribute) yields None
    /// (the JS getAttribute returns null for an absent attribute). PURE
    /// data read — no DOM fabricated.
    #[must_use]
    pub fn get_attribute(&self, name: &str) -> Option<&str> {
        if name == ZEN_THEME_ID_ATTR {
            self.theme_id.as_deref()
        } else {
            None
        }
    }
}

/// Observed payload object `{ themeId }` built by `isThemeInstalled`
/// (Q2046, `:54`). Only the one observed field is carried; no other
/// members are fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThemeIdPayload<'a> {
    /// Observed field `themeId` (the theme identifier string).
    pub theme_id: &'a str,
}

/// Observed payload object `{ modId }` built by `handleModUninstallEvent`
/// (Q2050, `:141`). `modId` is the `getAttribute("zen-theme-id")`
/// result — null (None) when the attribute is absent, "" when
/// present-but-empty. Only the one observed field is carried.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UninstallModPayload<'a> {
    /// Observed field `modId` (string or null).
    pub mod_id: Option<&'a str>,
}

/// Observed payload object `{ modId }` built by `handleModInstallationEvent`
/// (Q2051, `:158`). `modId` is the target-attribute read OR the bare
/// `themeId ?? modId ?? id` chain result — null (None) when neither leg
/// yields a value. Only the one observed field is carried.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallModPayload<'a> {
    /// Observed field `modId` (string or null).
    pub mod_id: Option<&'a str>,
}

/// Pure model of the `handleModInstallationEvent` `event` input (Q2051).
/// The JS branches on `event.target` presence: a button target reads its
/// zen-theme-id attribute; a bare event falls back `themeId ?? modId ??
/// id` (the documented backwards-compatibility leg). No DOM fabricated —
/// the two legs ride one enum (the `if (event.target)` branch mirrored).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InstallEventSource<'a> {
    /// `event.target` present — the button path (zen-theme-id read).
    Target(&'a ThemeButton),
    /// No `event.target` — the backwards-compatibility fallback fields
    /// (consulted only when target is None).
    Bare {
        theme_id: Option<&'a str>,
        mod_id: Option<&'a str>,
        id: Option<&'a str>,
    },
}

/// Requested pure effects from original `initiateModsMarketplace()`; no
/// DOM/timer are fabricated. A 0 ms `setTimeout` whose deferred body
/// schedules BOTH `addButtons()` and `injectMarketplaceAPI()`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InitiateModsMarketplaceOutcome {
    /// The observed `setTimeout` delay (`:40`) — `0`.
    pub timeout_delay_ms: u32,
    /// The deferred body schedules `this.addButtons()`.
    pub add_buttons_scheduled: bool,
    /// The deferred body schedules `this.injectMarketplaceAPI()`.
    pub inject_marketplace_api_scheduled: bool,
}

/// Clean-room `checkForModUpdates(event)` (Q2042, `:30-34`, size 5,
/// SYNC). Original `ZenModsMarketplaceChild.sys.mjs`: `event.preventDefault();
/// this.sendAsyncMessage("ZenModsMarketplace:CheckForUpdates");`. The
/// preventDefault is a DOM side effect (RECORDED, NOT fabricated); the
/// message carries NO payload. Seam: `send_async_message(&str)`.
pub fn check_for_mod_updates(send_async_message: impl FnOnce(&str)) {
    // JS: event.preventDefault(); — DOM side effect, recorded, NOT fabricated.
    send_async_message(CHECK_FOR_UPDATES_MESSAGE);
}

/// Clean-room `initiateModsMarketplace()` (Q2043, `:36-41`, size 6,
/// SYNC). Original `ZenModsMarketplaceChild.sys.mjs`: `this.contentWindow.setTimeout(() => {
/// this.addButtons(); this.injectMarketplaceAPI(); }, 0);`. The deferred
/// body schedules BOTH calls after a 0 ms timeout. No DOM/timer
/// fabricated — the effects ride the outcome carrier.
#[must_use]
pub fn initiate_mods_marketplace() -> InitiateModsMarketplaceOutcome {
    InitiateModsMarketplaceOutcome {
        timeout_delay_ms: INITIATE_TIMEOUT_DELAY_MS,
        add_buttons_scheduled: true,
        inject_marketplace_api_scheduled: true,
    }
}

/// Clean-room `async isThemeInstalled(themeId)` (Q2046, `:53-57`, size 5,
/// ASYNC — the `await` rides the seam). Original
/// `ZenModsMarketplaceChild.sys.mjs`: `return await this.sendQuery(
/// "ZenModsMarketplace:IsModInstalled", { themeId });`. The channel
/// literal + the single-field `{ themeId }` payload ride VERBATIM; the
/// resolved bool is the seam's answer (passed through unchanged). Seam:
/// `send_query(&str, ThemeIdPayload) -> bool`.
#[must_use]
pub fn is_theme_installed(
    theme_id: &str,
    send_query: impl FnOnce(&str, ThemeIdPayload) -> bool,
) -> bool {
    // JS: return await this.sendQuery("ZenModsMarketplace:IsModInstalled",
    //     { themeId });
    send_query(IS_MOD_INSTALLED_MESSAGE, ThemeIdPayload { theme_id })
}

/// Clean-room `async handleModUninstallEvent(event)` (Q2050, `:135-142`,
/// size 8, ASYNC — vestigial, no `await` inside). Original
/// `ZenModsMarketplaceChild.sys.mjs`: `const button = event.target;
/// button.disabled = true; const modId = button.getAttribute(
/// "zen-theme-id"); this.sendAsyncMessage("ZenModsMarketplace:UninstallMod",
/// { modId });`. The button.disabled write is a DOM side effect (RECORDED,
/// NOT fabricated); the modId is the zen-theme-id attribute read (null
/// when absent). Seam: `send_async_message(&str, UninstallModPayload)`.
pub fn handle_mod_uninstall_event(
    button: &ThemeButton,
    send_async_message: impl FnOnce(&str, UninstallModPayload),
) {
    // JS: const button = event.target; — the caller supplies the target.
    // JS: button.disabled = true; — DOM write, recorded, NOT fabricated.
    // JS: const modId = button.getAttribute("zen-theme-id");
    let mod_id = button.get_attribute(ZEN_THEME_ID_ATTR);
    send_async_message(UNINSTALL_MOD_MESSAGE, UninstallModPayload { mod_id });
}

/// Clean-room `async handleModInstallationEvent(event)` (Q2051,
/// `:144-159`, size 16, ASYNC — vestigial, no `await` inside). Original
/// `ZenModsMarketplaceChild.sys.mjs` branches on `event.target`: a button
/// target disables itself and reads `getAttribute("zen-theme-id")`; a
/// bare event falls back `themeId ?? modId ?? id` (nullish coalescing —
/// "" is NOT nullish, so an empty themeId WINS; null/undefined fall
/// through). The button.disabled write is a DOM side effect (RECORDED,
/// NOT fabricated). Seam: `send_async_message(&str, InstallModPayload)`.
pub fn handle_mod_installation_event(
    source: InstallEventSource<'_>,
    send_async_message: impl FnOnce(&str, InstallModPayload),
) {
    // JS: if (event.target) { ...button path... } else { modId =
    //     event.themeId ?? event.modId ?? event.id; }
    let mod_id = match source {
        InstallEventSource::Target(button) => {
            // JS: button.disabled = true; — DOM write, recorded, NOT fabricated.
            // JS: modId = button.getAttribute("zen-theme-id");
            button.get_attribute(ZEN_THEME_ID_ATTR)
        }
        InstallEventSource::Bare {
            theme_id,
            mod_id,
            id,
        } => {
            // JS: modId = event.themeId ?? event.modId ?? event.id;
            //     (nullish coalescing — the first non-null/undefined wins;
            //     "" is NOT nullish so it wins the chain)
            theme_id.or(mod_id).or(id)
        }
    };
    send_async_message(INSTALL_MOD_MESSAGE, InstallModPayload { mod_id });
}

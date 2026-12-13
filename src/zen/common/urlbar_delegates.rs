// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room `ZenUIManager` urlbar delegation units (B008, extended B009).
//!
//! Observed host: `src/zen/common/modules/ZenUIManager.mjs` — the private
//! field `#urlbar = new nsZenUrlbarController();` (`:41`) backs the thin
//! delegation methods (`:618-644`). The controller (`src/zen/urlbar/
//! ZenUrlbarController.mjs`) and its methods are separate queue positions,
//! and the `nsZenUrlbarController` instance is host state: it is not
//! fabricated here. Each delegation is modeled with its dispatch target
//! injected as `impl FnOnce` (closure-injection precedent: `send_notify`
//! B006, `on_inspector_button_pressed`/`on_close_pressed` B005,
//! `handle_select_component_select` B006). One delegation per queue
//! position: `revertUrlbar` (Q0693), `onUrlbarOpen` (Q0694),
//! `onUrlbarClose` (Q0695), `enableCommandsMode` (Q0696),
//! `getOpenUILinkWhere` (Q0697), `matchesCloseToken` (Q0691, B009).
//! No DOM, no FFI, no command execution, no panic.

/// Opaque carrier for the observed `MozBrowser` parameter type.
///
/// Observation: `getOpenUILinkWhere(url, browser, openUILinkWhere)` is
/// documented `@param {MozBrowser} browser - The browser the load was
/// requested in.` (`src/zen/urlbar/ZenUrlbarController.mjs:416`). The
/// delegation (`ZenUIManager.mjs:642-644`) forwards `browser` without
/// inspection; its members are NOT observed at this position and are not
/// fabricated — an opaque type marker only (type-guaranteed carrier
/// precedent: `DomainEntry` B007).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MozBrowser;

/// Opaque carrier for the observed `event` parameter of
/// `enableCommandsMode`.
///
/// Observation: `enableCommandsMode(event)` (`ZenUIManager.mjs:638-640`)
/// forwards `event` without inspection; the controller target calls
/// `event.preventDefault()` first (`ZenUrlbarController.mjs:352-353`, a
/// separate position). The member set is NOT observed at this position and
/// is not fabricated — an opaque type marker only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CommandsModeEvent;

/// Clean-room `revertUrlbar()`. Original `src/zen/common/modules/ZenUIManager.mjs:626-628` (Q0790)
/// details: archive/FINDINGS_batches_B033.md.
pub fn revert_urlbar(revert: impl FnOnce()) {
    revert();
}

/// Clean-room `onUrlbarOpen()`. Original `src/zen/common/modules/ZenUIManager.mjs:630-632` (Q0694)
/// details: archive/FINDINGS_batches_B006-B015.md.
pub fn on_urlbar_open(on_urlbar_open: impl FnOnce()) {
    on_urlbar_open();
}

/// Clean-room `onUrlbarClose()`. Original `src/zen/common/modules/ZenUIManager.mjs:634-636` (Q0792)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn on_urlbar_close(on_urlbar_close: impl FnOnce()) {
    on_urlbar_close();
}

/// Clean-room `enableCommandsMode(event)`. Original `src/zen/common/modules/ZenUIManager.mjs:638-640` (Q0793)
/// details: archive/FINDINGS_batches_B033.md.
pub fn enable_commands_mode(
    event: &CommandsModeEvent,
    enable_commands_mode: impl FnOnce(&CommandsModeEvent),
) {
    enable_commands_mode(event);
}

/// Clean-room `getOpenUILinkWhere(url, browser, openUILinkWhere)`. Original `src/zen/common/modules/ZenUIManager.mjs:642-644` (Q0794)
/// details: archive/FINDINGS_batches_B033.md.
pub fn get_open_uilink_where(
    url: &str,
    browser: &MozBrowser,
    open_uilink_where: &str,
    get_open_uilink_where: impl FnOnce(&str, &MozBrowser, &str) -> String,
) -> String {
    get_open_uilink_where(url, browser, open_uilink_where)
}

/// Opaque carrier for the observed `closeToken` parameter.
///
/// Observation: the controller documents `@param {object} closeToken - Token
/// previously passed to handleNewTab.`
/// (`src/zen/urlbar/ZenUrlbarController.mjs:171`). The delegation
/// (`ZenUIManager.mjs:618-620`) forwards it without inspection; its members
/// are NOT observed at this position and are not fabricated — an opaque type
/// marker only (same pattern as `MozBrowser`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloseToken;

/// Opaque carrier for the observed `event` parameter of `matchesCloseToken`.
///
/// Observation: the controller documents `@param {CustomEvent} event - A
/// ZenURLBarClosed event.` (`ZenUrlbarController.mjs:172`). The delegation
/// (`ZenUIManager.mjs:618-620`) forwards it without inspection; the host
/// `CustomEvent` runtime (and its members) is outside the modeled domain —
/// no fabricated DOM, opaque type marker only (same pattern as
/// `CommandsModeEvent`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UrlbarClosedEvent;

/// Clean-room `matchesCloseToken(closeToken, event)`. Original `src/zen/common/modules/ZenUIManager.mjs:618-620` (Q0691,Q2106)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn matches_close_token(
    close_token: &CloseToken,
    event: &UrlbarClosedEvent,
    matches_close_token: impl FnOnce(&CloseToken, &UrlbarClosedEvent) -> bool,
) -> bool {
    matches_close_token(close_token, event)
}

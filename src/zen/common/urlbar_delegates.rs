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

/// Clean-room `revertUrlbar()`.
///
/// Original `src/zen/common/modules/ZenUIManager.mjs:626-628`:
/// `revertUrlbar() { this.#urlbar.revert(); }` — a pure delegation to the
/// private `#urlbar` field (`:41`, `new nsZenUrlbarController()`); no doc
/// comment on the method itself. The controller's `revert()`
/// (`ZenUrlbarController.mjs:191`) is a separate queue position; the
/// instance is host state and is not fabricated — the dispatch is injected
/// as `impl FnOnce` (B005/B006 precedent). Observed contract: one
/// `revertUrlbar()` call performs exactly one target dispatch, no
/// arguments, no return value. Queue note: canonical name `revertUrlbar`
/// covers 1 original position (Q0790). No DOM, no FFI, no panic.
pub fn revert_urlbar(revert: impl FnOnce()) {
    revert();
}

/// Clean-room `onUrlbarOpen()`.
///
/// Original `src/zen/common/modules/ZenUIManager.mjs:630-632`:
/// `onUrlbarOpen() { this.#urlbar.onUrlbarOpen(); }` — pure delegation to
/// `#urlbar` (`:41`). Controller target `onUrlbarOpen()`
/// (`ZenUrlbarController.mjs:304`, observes `this.#openedOnTab = new
/// WeakRef(gBrowser.selectedTab)` + a `setTimeout` — separate position,
/// not modeled here) is a separate queue position. Observed contract: one
/// call = exactly one target dispatch, no arguments, no return value.
/// Queue note: canonical name `onUrlbarOpen` covers 1 original position
/// (Q0694). No DOM, no FFI, no panic.
pub fn on_urlbar_open(on_urlbar_open: impl FnOnce()) {
    on_urlbar_open();
}

/// Clean-room `onUrlbarClose()`.
///
/// Original `src/zen/common/modules/ZenUIManager.mjs:634-636`:
/// `onUrlbarClose() { this.#urlbar.onUrlbarClose(); }` — pure delegation
/// to `#urlbar` (`:41`). Controller target `onUrlbarClose()`
/// (`ZenUrlbarController.mjs:313`, reads `gURLBar.getAttribute("had-proxystate")`
/// — separate position, not modeled here) is a separate queue position.
/// Observed contract: one call = exactly one target dispatch, no arguments,
/// no return value. Queue note: canonical name `onUrlbarClose` covers
/// 1 original position (Q0792). No DOM, no FFI, no panic.
pub fn on_urlbar_close(on_urlbar_close: impl FnOnce()) {
    on_urlbar_close();
}

/// Clean-room `enableCommandsMode(event)`.
///
/// Original `src/zen/common/modules/ZenUIManager.mjs:638-640`:
/// `enableCommandsMode(event) { this.#urlbar.enableCommandsMode(event); }`
/// — pure delegation to `#urlbar` (`:41`), forwarding `event` unchanged.
/// Controller target `enableCommandsMode(event)`
/// (`ZenUrlbarController.mjs:352`, first statement `event.preventDefault()`
/// at `:353` — separate position, not modeled here). The `event` members
/// are not observed at this position: opaque carrier `CommandsModeEvent`
/// (no fabricated shape). Observed contract: one call = exactly one target
/// dispatch with the same event, no return value. Queue note: canonical
/// name `enableCommandsMode` covers 1 original position (Q0793). No DOM,
/// no FFI, no panic.
pub fn enable_commands_mode(
    event: &CommandsModeEvent,
    enable_commands_mode: impl FnOnce(&CommandsModeEvent),
) {
    enable_commands_mode(event);
}

/// Clean-room `getOpenUILinkWhere(url, browser, openUILinkWhere)`.
///
/// Original `src/zen/common/modules/ZenUIManager.mjs:642-644`:
/// `getOpenUILinkWhere(url, browser, openUILinkWhere) { return
/// this.#urlbar.getOpenUILinkWhere(url, browser, openUILinkWhere); }` —
/// pure delegation to `#urlbar` (`:41`), forwarding all three arguments
/// and returning the target's result unchanged. Controller target
/// `getOpenUILinkWhere` (`ZenUrlbarController.mjs:420-435`, doc `:411-419`):
/// `@param {string} url` (`:415`), `@param {MozBrowser} browser` (`:416`),
/// `@param {string} openUILinkWhere - Firefox's choice of where to open.`
/// (`:417`), `@returns {string} Where the link should open.` (`:418`);
/// the body returns `"tab"` under a pinned-tab condition or falls through
/// to `return openUILinkWhere;` (`:434`) — separate position, not modeled
/// here. `browser` members are not observed at this position: opaque
/// carrier `MozBrowser` (no fabricated shape). Observed contract: one call
/// = exactly one target dispatch with the same three arguments, and the
/// returned `String` is the target's result verbatim. Queue note:
/// canonical name `getOpenUILinkWhere` covers 1 original position (Q0794).
/// No DOM, no FFI, no panic.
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

/// Clean-room `matchesCloseToken(closeToken, event)`.
///
/// Original `src/zen/common/modules/ZenUIManager.mjs:618-620`:
/// `matchesCloseToken(closeToken, event) { return
/// this.#urlbar.matchesCloseToken(closeToken, event); }` — pure delegation
/// to `#urlbar` (`:41`), forwarding both arguments and returning the
/// target's result verbatim. Controller target `matchesCloseToken`
/// (`ZenUrlbarController.mjs:175`, doc `:170-173`: `@returns {boolean}`
/// `:173`) is a separate queue position (Q2106). The members of
/// `closeToken` (object) and `event` (CustomEvent) are not observed at the
/// delegation position: opaque carriers `CloseToken` / `UrlbarClosedEvent`
/// (no fabricated shape, no fabricated DOM). Observed contract: one call =
/// exactly one target dispatch with the same two arguments, and the
/// returned `bool` is the target's result verbatim. Queue note: canonical
/// name `matchesCloseToken` covers 2 original positions (Q0691 delegation,
/// Q2106 controller method — the controller position is name-matched via
/// this canonical name, equivalence unverified; its concrete body remains
/// future work). No DOM, no FFI, no panic.
pub fn matches_close_token(
    close_token: &CloseToken,
    event: &UrlbarClosedEvent,
    matches_close_token: impl FnOnce(&CloseToken, &UrlbarClosedEvent) -> bool,
) -> bool {
    matches_close_token(close_token, event)
}

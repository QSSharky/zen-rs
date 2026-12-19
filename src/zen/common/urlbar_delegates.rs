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

/// Clean-room `onUrlbarOpen()`. Original `src/zen/common/modules/ZenUIManager.mjs:630-632` (Q0814)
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

/// Clean-room `matchesCloseToken(closeToken, event)`. Original `src/zen/common/modules/ZenUIManager.mjs:618-620` (Q0811,Q2106)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn matches_close_token(
    close_token: &CloseToken,
    event: &UrlbarClosedEvent,
    matches_close_token: impl FnOnce(&CloseToken, &UrlbarClosedEvent) -> bool,
) -> bool {
    matches_close_token(close_token, event)
}

// --- Q0812: _isOwner (ZenUIManager.mjs:622) ---

/// Clean-room `_isOwner(closeSeq)`. Original
/// `src/zen/common/modules/ZenUIManager.mjs:622-624` (Q0812 — size 3):
/// the ownership-delegation of the `#urlbar` host state — `this.#urlbar
/// .isOwner(closeSeq)`. The leading-underscore private convention is
/// DROPPED by the port (the `_initImportExport` marketplace precedent);
/// `closeSeq` forwards VERBATIM (probe I1/I2 — no coercion, boundary
/// values included); the answer passes back VERBATIM (probe I2); ONE
/// hop per call, nothing cached (probe I3); the `#urlbar` host is
/// injected as the seam, never fabricated (probe I4). Probe
/// b171_probe.js I1–I4, P-I.
pub fn is_owner(close_seq: u32, is_owner: impl FnOnce(u32) -> bool) -> bool {
    // JS: return this.#urlbar.isOwner(closeSeq);
    is_owner(close_seq)
}

// --- Q0819: generateUuidv4 (ZenUIManager.mjs:653) ---

/// Clean-room `generateUuidv4()`. Original
/// `src/zen/common/modules/ZenUIManager.mjs:653-655` (Q0819 — size 3):
/// `Services.uuid.generateUUID().toString()` — a TWO-HOP host chain:
/// hop 1 `generateUUID()` yields the NSUUID handle (opaque `u64`
/// marker — the uuid string format is HOST behaviour, NOT modelled);
/// hop 2 `.toString()` renders it. The port pins the chain ORDER
/// (hop 1 before hop 2 — probe G1), the handle forwarding (toString
/// receives EXACTLY the hop-1 handle — probe G2), the VERBATIM answer
/// (the port NEVER fabricates a uuid string — probe G3) and the ZERO
/// input surface (probe G4). The two seams are injected separately so
/// the hop structure stays observable. Probe b171_probe.js G1–G4, P-G.
pub fn generate_uuidv4(
    generate_uuid: impl FnOnce() -> u64,
    uuid_to_string: impl FnOnce(u64) -> String,
) -> String {
    // JS: return Services.uuid.generateUUID().toString();
    uuid_to_string(generate_uuid())
}

// --- Q0823: update (ZenUIManager.mjs:694) ---

/// Clean-room `update(visible)`. Original
/// `src/zen/common/modules/ZenUIManager.mjs:694-696` (Q0823 — size 3):
/// the bookmark-collapse listener closure —
/// `document.documentElement.toggleAttribute("zen-has-bookmarks",
/// visible)`. The attribute literal «zen-has-bookmarks» is port-owned
/// VERBATIM (dashes NOT underscores; probe U1); `visible` forwards
/// VERBATIM both polarities (probe U2); ONE hop, NO return (JS
/// undefined → `()` — probe U3); the seam kind is pinned (probe U4).
/// NOTE — the canonical name COLLIDES with the about module's `update`
/// (a DIFFERENT unit — `about::update` reaches the zen level via the
/// about glob): this port is NOT re-exported at the common level (the
/// ambiguous-glob warning lesson, B167) — reached via the full module
/// path `common::urlbar_delegates::update`, exactly as the test binary
/// and the audit attribution use. Probe b171_probe.js U1–U4, P-U.
pub fn update(visible: bool, toggle_attribute: impl FnOnce(&str, bool)) {
    // JS: document.documentElement.toggleAttribute("zen-has-bookmarks", visible);
    toggle_attribute("zen-has-bookmarks", visible);
}

// --- Q0808: handleNewTab (ZenUIManager.mjs:576) ---

/// Opaque carrier for the observed rest-args parameter of
/// `handleNewTab`.
///
/// Observation: the delegation (`ZenUIManager.mjs:576-578`) is a
/// rest-args forwarder — `handleNewTab(...args) { return
/// this.#urlbar.handleNewTab(...args); }`. The dispatch target
/// (`ZenUrlbarController.mjs:85-91`) declares five parameters
/// (`werePassedURL`, `searchClipboard`, `where`,
/// `overridePreferance = false`, `closeToken = {}`) and returns
/// `{boolean}` — but the delegation forwards WITHOUT inspection,
/// reordering, or padding; the member set at this position is NOT
/// observed and is not fabricated — an opaque type marker only
/// (same pattern as `UrlbarClosedEvent`/`MozBrowser`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewTabArgs;

/// Clean-room `handleNewTab(...args)`. Original
/// `src/zen/common/modules/ZenUIManager.mjs:576-578` (Q0808 — size
/// 3): the rest-args delegation over the `#urlbar` host. The carrier
/// forwards VERBATIM (probe H1/H3 — the count never changes); the
/// boolean answer passes back VERBATIM both polarities (probe H2 —
/// the delegation never coerces); ONE hop per call, no caching
/// (probe H4); zero input inspection. Probe b172_probe.js H1–H4,
/// P-H.
pub fn handle_new_tab(args: &NewTabArgs, handle_new_tab: impl FnOnce(&NewTabArgs) -> bool) -> bool {
    // JS: return this.#urlbar.handleNewTab(...args);
    handle_new_tab(args)
}

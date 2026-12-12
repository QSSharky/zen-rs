// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Observed tri-state of the module-level `_adBlocker` (`ZenWelcome.mjs:41`).
/// All three states directly observed at the assignment sites; nothing
/// fabricated:
/// - `Undefined`: declared `let _adBlocker;` (`:41`), reset to `undefined`
///   (`:418`); the cached-getter guard tests `_adBlocker !== undefined`
///   (`:44`).
/// - `Null`: `_adBlocker = null` on the absent branch of the `:52` ternary
///   (`installed[0] || !found[0]?.sourceURI ? null : found[0]`) and on the
///   catch path (`:55`).
/// - `Addon`: `_adBlocker = found[0]` on the found branch (`:52`) — the
///   addon object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdBlockerState {
    /// Uninitialized (`:41`) or reset to `undefined` (`:418`).
    Undefined,
    /// `_adBlocker = null` (`:52` absent branch, `:55` catch).
    Null,
    /// `_adBlocker = found[0]` (`:52`) — the installed addon object.
    Addon,
}

/// Clean-room `skip()` of the block-ads welcome card
/// (`src/zen/welcome/ZenWelcome.mjs:789-791`, Q3046).
///
/// Original body: `return _adBlocker === null;` — STRICT equality: true
/// ONLY for the `Null` state; `Undefined` → false, `Addon` → false. The
/// enclosing card object also carries `id`/`title`/`descriptions`/`buttons`
/// and an `async render(content, pages)` (`:783-800`, other positions, not
/// modeled here); the observed comment at `:788` ("Nothing to offer once we
/// know the add-on can't be installed.") documents intent, not behavior.
///
/// Name uniqueness: verified single `skip()` definition across the original
/// `src` (queue position Q3046 only) — no canonical collision.
/// No DOM, no FFI, no panic.
pub fn skip(ad_blocker: AdBlockerState) -> bool {
    matches!(ad_blocker, AdBlockerState::Null)
}

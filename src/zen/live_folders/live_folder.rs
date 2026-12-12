// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use super::lib::ZenLiveFoldersManager;

/// The abstract stubs' throw side (`ZenLiveFolder.sys.mjs:22` and `:26`:
/// `throw new Error("Unimplemented")`), modeled as a `Result` error — the
/// units themselves never panic; the observed message is the constant,
/// pinned in tests. One carrier shared by both stub positions: they throw
/// the same error value (house pattern: the sessionstore `set data`
/// throw-side error type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiveFolderProviderError;

impl LiveFolderProviderError {
    /// The observed error message (`:22`/`:26`: `throw new Error(
    /// "Unimplemented")`).
    #[must_use]
    pub const fn message(&self) -> &'static str {
        "Unimplemented"
    }
}

/// `fetchItems()` (`fetchItems`, `ZenLiveFolder.sys.mjs:21-23`, Q1794).
///
/// Original observation:
/// ```js
/// fetchItems() {
///     throw new Error("Unimplemented");
/// }
/// ```
/// The abstract base stub of `nsZenLiveFolderProvider` (class `:12`): the
/// body is the throw and nothing else — no `this` read, no JSDoc at the
/// position. The concrete providers override it (recorded in FINDINGS, not
/// ported — the audit flips the sisters by canonical name, equivalence not
/// checked): `GithubLiveFolder.sys.mjs:33` (async fetch over the state
/// filters) and `RssLiveFolder.sys.mjs:29` (async fetch + XML parse). The
/// sole in-file consumer: `:75` inside the private fetch-live-folder
/// wrapper (`#fetchLiveFolder`, `:73-84`), whose empty `catch {}` (`:81`)
/// swallows the throw and the wrapper returns `null` (`:83`) — the
/// consumer-side fallback is not fabricated here. The constructor members
/// (`:15-18`) are not read at this position; the port takes no carrier.
/// The throw becomes `Err`; the unit never panics.
pub fn fetch_items() -> Result<(), LiveFolderProviderError> {
    Err(LiveFolderProviderError)
}

/// `getMetadata()` (`getMetadata`, `ZenLiveFolder.sys.mjs:25-27`, Q1795).
///
/// Original observation:
/// ```js
/// getMetadata() {
///     throw new Error("Unimplemented");
/// }
/// ```
/// The abstract base stub — the same body as `fetchItems` (`:22`): the
/// throw and nothing else, no `this` read, no JSDoc. Family ×3 (recorded):
/// the base instance stub (this position); the Rss static form
/// (`RssLiveFolder.sys.mjs:186` `static async getMetadata(url, window)`) —
/// the shape the manager calls at `ZenLiveFoldersManager.sys.mjs:267`
/// inside the `case "rss"` of the provider switch (`:260`); and the Rss
/// instance method (`:268-272`) delegating to the static with
/// `(this.state.url, this.manager.window)`. The base stub itself has no
/// direct `src/` consumer — the instance position's contract is exercised
/// through the subclasses (recorded, not fabricated). The static's
/// `(url, window)` signature belongs to Q1856, not this position. The
/// throw becomes `Err`; the unit never panics.
pub fn get_metadata() -> Result<(), LiveFolderProviderError> {
    Err(LiveFolderProviderError)
}

/// `get options()` (`options`, `ZenLiveFolder.sys.mjs:86-88`, Q1800).
///
/// Original observation:
/// ```js
/// get options() {
///     return [];
/// }
/// ```
/// The base provider's options getter: the constant empty array — the
/// property-getter shape (no arguments, no side effects, deterministic);
/// no JSDoc at the position. The element type is not modeled: the base
/// returns a constant empty, so no element is observable at this position;
/// the sisters' element shapes are recorded in FINDINGS
/// (`GithubLiveFolder.sys.mjs:318` repo option objects from the state
/// union minus the excludes; `RssLiveFolder.sys.mjs:166` the feed-url
/// option objects) — not ported (the audit flips the sisters by canonical
/// name, equivalence not checked). Consumer: the context-menu builder
/// spreads the getter into the popup items (`ZenLiveFoldersUI.sys.mjs:217`,
/// after the separator `:216`); the base's empty contributes zero entries
/// there. The JS `[]` literal allocates per call — the port returns a
/// fresh `Vec` per call (no shared state; pinned in tests). The
/// consumer-side fallbacks are not fabricated here.
pub fn options() -> Vec<()> {
    Vec::new()
}

/// Clean-room port of `requestSave()` (`requestSave`,
/// `ZenLiveFolder.sys.mjs:121-123`, Q1803).
///
/// Original observation:
/// ```js
/// requestSave() {
///     this.manager.saveState();
/// }
/// ```
/// A single delegation — the body reads exactly one member,
/// `this.manager`, and calls `saveState()` on it; no JSDoc at the
/// position. The field value is passed in as the projection of the
/// read (house pattern: the Q1762 getter port — the read field goes
/// in directly, no carrier type at the call; in Rust the carrier
/// member is `LiveFolder.manager`, an `Arc<ZenLiveFoldersManager>` —
/// recorded, the Arc deref happens at the unported call sites). The
/// callee is already ported at its own queue position (Q1831
/// `saveState`, DONE — the AS-IS mocked `save_state(&self)` in
/// `lib.rs`), so no seam is fabricated here (the Q1769 seam pattern
/// is for pending callees). The JS signature is `saveState(soon =
/// true)` (`:635`) with a default argument — the call site passes
/// nothing, the default applies; the Rust port takes no argument
/// (recorded, not changed here). Consumers: `:77` inside
/// `#fetchLiveFolder` (after a successful fetch, before
/// `manager.onLiveFolderFetch(this, items)`) and the manager
/// `ZenLiveFoldersManager.sys.mjs:445` (`liveFolder.requestSave()`
/// on the error path, followed by `return`). Family ×1 (measured:
/// one row in both queue tables).
pub fn request_save(manager: &ZenLiveFoldersManager) {
    manager.save_state();
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use super::lib::ZenMods;

/// Clean-room port of the `modsManager` getter
/// (`ZenModsMarketplaceParent`, `actors/ZenModsMarketplaceParent.sys.mjs:10-12`,
/// Q2052).
///
/// Original observation: `get modsManager() { return
/// this.browsingContext.topChromeWindow.gZenMods; }` — the marketplace
/// actor's accessor for the global mods manager. The body reads a
/// property chain on the receiver (`browsingContext` →
/// `topChromeWindow` → `gZenMods`): every hop is DOM/XPCOM territory
/// (window-actor plumbing), so the chain is injected as a single
/// zero-argument resolution seam — no DOM types are fabricated (the
/// same principle as `marketplace_child.rs`). The unit asserts the
/// delegation contract: the resolver runs exactly once and the
/// resolved instance passes through unchanged. Ownership note: the JS
/// getter returns a reference to the shared `gZenMods` instance; the
/// Rust seam transfers the resolved carrier instance by value (port
/// design — the host wiring supplies the shared instance). Measured
/// consumers (all in the same file, `receiveMessage` dispatch): `:18`
/// (`requestMod`), `:24`/`:36`/`:57` (`getMods`), `:27`/`:41`
/// (`updateMods`), `:40` (`removeMod`) and `:48`
/// (`checkForModsUpdates`) — host side at the seam.
#[must_use]
pub fn mods_manager(resolve_gzen_mods: impl FnOnce() -> ZenMods) -> ZenMods {
    resolve_gzen_mods()
}

/// Fixed actor-message name used by `updateChildProcesses` (observed
/// constant, `ZenModsMarketplaceParent.sys.mjs:66`).
const MOD_CHANGED_MESSAGE: &str = "ZenModsMarketplace:ModChanged";

/// Observed payload object `{ modId }` built by `updateChildProcesses`
/// (`ZenModsMarketplaceParent.sys.mjs:66`). Only the one observed field
/// is carried; no other members are fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModChangedPayload<'a> {
    /// Observed field `modId` (the mod identifier string).
    pub mod_id: &'a str,
}

/// Clean-room `async updateChildProcesses(modId)`.
///
/// Original observation (`ZenModsMarketplaceParent.sys.mjs:65-67`):
/// ```js
/// async updateChildProcesses(modId) {
///     this.sendAsyncMessage("ZenModsMarketplace:ModChanged", { modId });
/// }
/// ```
/// The actor method performs exactly one actor-message dispatch on the
/// fixed channel `"ZenModsMarketplace:ModChanged"` (29 chars) carrying
/// the single observed payload field `modId`. Port quirk (recorded, not
/// fixed): the JS method is declared `async`, but its body contains no
/// `await` — the returned promise resolves immediately, so the Rust
/// port is a synchronous seam (promise resolution is host-side). The
/// `sendAsyncMessage` call is a JSWindowActorParent method
/// (window-actor plumbing, host-side), injected as a single seam; the
/// channel is pinned as an observed constant. Measured consumers (same
/// file, `receiveMessage` dispatch): `:28` (InstallMod branch, awaited
/// after `updateMods`) and `:43` (UninstallMod branch, awaited after
/// `removeMod`/`updateMods`). No DOM, no FFI, no unsafe, no panic.
/// Queue note: canonical name `updateChildProcesses` covers 1 original
/// position (Q2054).
pub fn update_child_processes(
    mod_id: &str,
    send_async_message: impl FnOnce(&str, ModChangedPayload),
) {
    send_async_message(MOD_CHANGED_MESSAGE, ModChangedPayload { mod_id });
}

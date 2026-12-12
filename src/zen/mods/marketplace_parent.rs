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

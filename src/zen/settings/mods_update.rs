// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `_triggerBuildUpdateWithoutRebuild()` of the marketplace
/// manager (`src/browser/components/preferences/zen-settings.js:162-165`,
/// Q0007; enclosing object `var gZenMarketplaceManager` at `:11`).
///
/// Original body (two host dispatches, observed order):
/// `this._doNotRebuildModsList = true;` (`:163`) then
/// `gZenMods.triggerModsUpdate();` (`:164`). No return value, no guard.
///
/// The flag is host state: observed set `false` at init (`:92`), set `true`
/// here (`:163`), consumed at the mods-list build path (`:313-314`: when
/// true → reset to `false` and skip the rebuild). The `gZenMods` global is
/// a host service (not matched by the audit FFI regex; queue flags ffi=no).
/// Both dispatches are injected (B009/B026 closure-injection precedent);
/// the literal `true` and the dispatch order are pinned by tests.
///
/// Canonical-name note: `canonical_name` trims leading/trailing `_`
/// (`trim_matches('_')`), so the canonical form of
/// `_triggerBuildUpdateWithoutRebuild` is
/// `trigger_build_update_without_rebuild` — the Rust name matches directly.
///
/// Observed call sites: `disableMod` (`:176`), `enableMod` (`:182`), and
/// two in-place handlers (`:576`, `:668`). No DOM, no FFI, no panic.
pub fn trigger_build_update_without_rebuild(
    set_do_not_rebuild_mods_list: impl FnOnce(bool),
    trigger_mods_update: impl FnOnce(),
) {
    set_do_not_rebuild_mods_list(true);
    trigger_mods_update();
}

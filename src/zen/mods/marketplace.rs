// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use crate::zen::settings::trigger_build_update_without_rebuild;

/// Clean-room `observe()` of `gZenMarketplaceManager`. Original `src/browser/components/preferences/zen-settings.js:144-146` (Q0004,Q0411,Q0417,Q0447,Q0613,Q0660,Q0980,Q1264,Q1286,Q1479,Q1984)
/// details: archive/FINDINGS_early_per_function.md.
pub fn observe(build_mods_list: impl FnOnce()) {
    build_mods_list();
}

/// Clean-room `removeMod(modId)` of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:167-171`, Q0009)
/// details: FUNCTIONS.md (remove_mod).
pub fn remove_mod(
    mod_id: &str,
    zen_mods_remove: impl FnOnce(&str),
    trigger_mods_update: impl FnOnce(),
) {
    zen_mods_remove(mod_id);
    trigger_mods_update();
}

/// Clean-room `disableMod(modId)` of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:173-177`, Q0010)
/// details: FUNCTIONS.md (disable_mod).
pub fn disable_mod(
    mod_id: &str,
    zen_mods_disable: impl FnOnce(&str),
    set_do_not_rebuild_mods_list: impl FnOnce(bool),
    trigger_mods_update: impl FnOnce(),
) {
    zen_mods_disable(mod_id);
    trigger_build_update_without_rebuild(set_do_not_rebuild_mods_list, trigger_mods_update);
}

/// Clean-room `enableMod(modId)` of `gZenMarketplaceManager` (`src/browser/components/preferences/zen-settings.js:179-183`, Q0011)
/// details: FUNCTIONS.md (enable_mod).
pub fn enable_mod(
    mod_id: &str,
    zen_mods_enable: impl FnOnce(&str),
    set_do_not_rebuild_mods_list: impl FnOnce(bool),
    trigger_mods_update: impl FnOnce(),
) {
    zen_mods_enable(mod_id);
    trigger_build_update_without_rebuild(set_do_not_rebuild_mods_list, trigger_mods_update);
}

/// Clean-room `checkForUpdateClick` local closure of `init()` (`src/browser/components/preferences/zen-settings.js:47-53`, Q0002)
/// details: FUNCTIONS.md (check_for_update_click).
pub fn check_for_update_click<E: ?Sized>(
    target_is_check_updates: bool,
    event: &E,
    prevent_default: impl FnOnce(),
    check_for_theme_updates: impl FnOnce(&E),
) {
    if target_is_check_updates {
        prevent_default();
        check_for_theme_updates(event);
    }
}

/// File-import picker timeout, milliseconds.
///
/// Original `src/browser/components/preferences/zen-settings.js:219`:
/// `setTimeout(() => { ... }, 60000)` inside the `_importThemes()` promise
/// executor.
pub const IMPORT_TIMEOUT_MS: u64 = 60_000;

/// Event observed on the file-import picker promise; the three outcomes the
/// executor arms listeners/timer for (`zen-settings.js:206-226`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileImportEvent {
    /// The `change` listener fired on the file input (`:208-214`).
    FileSelected,
    /// The 60000 ms timeout callback ran (`:216-221`).
    TimeoutReached,
    /// The `cancel` listener fired on the file input (`:223-226`).
    Cancelled,
}

/// Resolution of the file-import promise for an observed event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileImportResolution {
    /// `resolve(file)` — the awaiting side proceeds with the chosen file
    /// (`:213`).
    ResolveFile,
    /// `resolve(null)` after the warn "Import timeout reached, aborting."
    /// (`:217-220`); the awaiting side aborts via `if (!file) { return; }`
    /// (`:231-233`).
    ResolveNullAbort,
    /// No resolution: the timeout is cleared and the promise stays pending —
    /// the awaiting side never wakes (recorded observation quirk of the
    /// original `:223-226`: the cancel listener calls `clearTimeout(timeout)`
    /// but never `resolve`).
    PendingForever,
}

/// Outcome of one observed event on the import promise: the resolution plus
/// whether a pending timeout was cleared on this path (`timeout_cleared`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileImportOutcome {
    pub resolution: FileImportResolution,
    pub timeout_cleared: bool,
}

/// Clean-room `Promise` construction inside `gZenMarketplaceManager._importThemes()`. Original `src/browser/components/preferences/zen-settings.js:206-221`
/// details: FUNCTIONS.md (promise).
#[must_use]
pub fn promise(event: FileImportEvent) -> FileImportOutcome {
    match event {
        FileImportEvent::FileSelected => FileImportOutcome {
            resolution: FileImportResolution::ResolveFile,
            timeout_cleared: true,
        },
        FileImportEvent::TimeoutReached => FileImportOutcome {
            resolution: FileImportResolution::ResolveNullAbort,
            timeout_cleared: false,
        },
        FileImportEvent::Cancelled => FileImportOutcome {
            resolution: FileImportResolution::PendingForever,
            timeout_cleared: true,
        },
    }
}

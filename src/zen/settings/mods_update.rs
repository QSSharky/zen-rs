// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `_triggerBuildUpdateWithoutRebuild()` of the marketplace manager (`src/browser/components/preferences/zen-settings.js:162-165` (Q0007)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn trigger_build_update_without_rebuild(
    set_do_not_rebuild_mods_list: impl FnOnce(bool),
    trigger_mods_update: impl FnOnce(),
) {
    set_do_not_rebuild_mods_list(true);
    trigger_mods_update();
}

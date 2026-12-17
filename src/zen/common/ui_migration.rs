// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Units of the UI-migration singleton
//! (`src/zen/common/sys/ZenUIMigration.sys.mjs`; queue Q0774 `clearVariables`).
//!
//! Original observation: the class `nsZenUIMigration` carries the observed
//! constants `PREF_NAME = "zen.ui.migration.version"` (`:18`) and
//! `MIGRATION_VERSION = 9` (`:19`). The `_migrationVersion` getter (`:37-39`,
//! queue Q0771) reads `Services.prefs.getIntPref(this.PREF_NAME, 0)` and the
//! setter (`:41-43`, queue Q0772) writes `Services.prefs.setIntPref(this.PREF_NAME, value)`
//! — the FFI side (`Services` is a bare chrome global, no import line binds
//! it in the file) is a separate position, not yet implemented. The `init`
//! method (queue Q0770, `[DONE]` via the pre-audit legacy scaffold in
//! `downloads/lib.rs`) calls `clearVariables` at `:31`. No unit here reads
//! the pref directly — the carrier models the pref value slot.

/// The observed migration ceiling (`ZenUIMigration.sys.mjs:19`).
pub const MIGRATION_VERSION: i32 = 9;

/// Clean-room port: Clear the migration variables (`clearVariables`, `ZenUIMigration.sys.mjs:53-55`, Q0774)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn clear_variables(migration_version: &mut i32) {
    *migration_version = MIGRATION_VERSION;
}

// --- Q0916: _migrationVersion GET (ZenUIMigration.sys.mjs:37) ---

/// The PORT-OWNED dotted pref key — SHARED with the Q0917 setter
/// direction (the M4 pin — BOTH accessor directions address the SAME
/// key; dots NOT underscores). PUBLIC so the setter module
/// (`ui_migration_set.rs`) imports the ONE literal source — the
/// sharing is structural, not duplicated.
pub const PREF_NAME: &str = "zen.ui.migration.version";

/// Clean-room port: the migration-version getter
/// (`get _migrationVersion()`, `src/zen/common/sys/ZenUIMigration.sys.mjs:37-39`,
/// Q0916 — size 3). ONE hop: `Services.prefs.getIntPref("zen.ui.migration.version", 0)`
/// — the dotted key + the default `0` are port-owned literals (probe
/// M1); the answer passes back VERBATIM including boundaries (probe
/// M2 — no coercion). The accessor pair shares the key with the
/// setter (probe M4); the round-trip through a common host slot
/// never diverges (probe M5). The leading-underscore private
/// convention is DROPPED by the port (the `_isOwner` B171 precedent).
/// NOTE — the SETTER direction lives in the `ui_migration_set`
/// module under the SAME canonical name `migration_version` (the
/// audit's name-match contract requires the canonical token; the
/// B169 colliding-name precedent — the two directions are distinct
/// MODULES, the parent level re-exports NEITHER). Probe
/// b173_probe.js M1–M5, P-M.
#[must_use]
pub fn migration_version(get_int_pref: impl FnOnce(&str, i32) -> i32) -> i32 {
    // JS: return Services.prefs.getIntPref(this.PREF_NAME, 0);
    get_int_pref(PREF_NAME, 0)
}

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

/// Clear the migration variables (`clearVariables`,
/// `ZenUIMigration.sys.mjs:53-55`, Q0774).
///
/// Original observation: `clearVariables() { this._migrationVersion = this.MIGRATION_VERSION; }`
/// — the assignment goes through the `_migrationVersion` setter (`:41-43`,
/// queue Q0772 — the `setIntPref` FFI side, a separate position); the carrier
/// models the pref value slot the setter writes. The written value is the
/// observed class constant [`MIGRATION_VERSION`], pinned. The write is
/// unconditional (no guard, no read-back). The int-pref value domain beyond
/// "int" is unobserved at this position — i32 model (NSPR int32; recorded as
/// unknown). Observed consumer: `init` (`:31`). No DOM, no receiver.
pub fn clear_variables(migration_version: &mut i32) {
    *migration_version = MIGRATION_VERSION;
}

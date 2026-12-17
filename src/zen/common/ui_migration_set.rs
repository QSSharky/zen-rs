// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room SET-direction unit of the `_migrationVersion` accessor
//! (B173). The getter direction lives in the sibling `ui_migration`
//! module (the established home of the ZenUIMigration.sys.mjs
//! ports). The TWO directions carry the SAME canonical name
//! `migration_version` in TWO modules — the audit's name-match
//! contract requires the canonical token as the port name, and one
//! module cannot host two same-named functions (the B169
//! get_element_by_id colliding-name precedent). The parent level
//! re-exports NEITHER direction — both are reached via the full
//! module path (the test binaries and the audit attribution use
//! exactly those paths).

use super::ui_migration::PREF_NAME;

// --- Q0917: _migrationVersion SET (ZenUIMigration.sys.mjs:41) ---

/// Clean-room port: the migration-version setter
/// (`set _migrationVersion(value)`, `src/zen/common/sys/ZenUIMigration.sys.mjs:41-43`,
/// Q0917 — size 3). ONE hop: `Services.prefs.setIntPref("zen.ui.migration.version", value)`
/// — the SAME shared dotted key (the PREF_NAME literal is IMPORTED
/// from the getter module — the sharing is structural, one literal
/// source; probe M4) with the value forwarded VERBATIM (probe M3 —
/// no coercion, no clamping); NO return (JS undefined → `()`). The
/// round-trip set→get through a common host slot never diverges
/// (probe M5). Probe b173_probe.js M3–M5, P-M.
pub fn migration_version(value: i32, set_int_pref: impl FnOnce(&str, i32)) {
    // JS: Services.prefs.setIntPref(this.PREF_NAME, value);
    set_int_pref(PREF_NAME, value);
}

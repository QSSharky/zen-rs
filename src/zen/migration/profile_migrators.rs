// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of the Dia profile migrator's static identity getters
//! from `src/zen/migration/ZenProfileMigrators.sys.mjs`
//! (`DiaProfileMigrator`, `:194`). All three static identity getters are
//! ported here: `key` (Q1998), `displayNameL10nID` (Q1999) and
//! `brandImage` (Q2000).

/// Clean-room port of the `key` static getter (`DiaProfileMigrator.key`, `ZenProfileMigrators.sys.mjs:195-197`, Q1998)
/// details: archive/FUNCTIONS_modules_B051.md.
#[must_use]
pub fn key() -> &'static str {
    "dia"
}

/// Clean-room port of the `displayNameL10nID` static getter (`DiaProfileMigrator.displayNameL10nID` (Q1998,Q1999)
/// details: archive/FUNCTIONS_modules_B051.md.
#[must_use]
pub fn display_name_l10n_id() -> &'static str {
    "migration-wizard-migrator-display-name-dia"
}

/// Clean-room port of the `brandImage` static getter (`DiaProfileMigrator.brandImage`, `ZenProfileMigrators.sys.mjs:203-205` (Q1998,Q2000)
/// details: archive/FUNCTIONS_modules_B051.md.
#[must_use]
pub fn brand_image() -> &'static str {
    "chrome://browser/content/zen-images/migration/dia.png"
}

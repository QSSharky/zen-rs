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

/// Clean-room port of the `key` static getter (`DiaProfileMigrator.key`,
/// `ZenProfileMigrators.sys.mjs:195-197`, Q1998).
///
/// Original observation: `static get key() { return "dia"; }` — the
/// registry key under which the Dia migrator registers itself. It is the
/// only `static get key` in the file: `ArcProfileMigrator` (`:96`)
/// defines none and inherits its key through the base chain. Consumers
/// (measured): `engine/browser/components/migration/MigrationUtils.sys.mjs`
/// `:399`-`:406` (`gMigrators.set(migratorClass.key, ...)` behind a
/// duplicate-key guard) and `:420`-`:427` for the file-migrator map.
///
/// A stateless static getter ports as a constant free function
/// (precedent: `library_progress`, `zen/library/zen_library.rs:132`).
#[must_use]
pub fn key() -> &'static str {
    "dia"
}

/// Clean-room port of the `displayNameL10nID` static getter
/// (`DiaProfileMigrator.displayNameL10nID`,
/// `ZenProfileMigrators.sys.mjs:199-201`, Q1999).
///
/// Original observation: `static get displayNameL10nID() { return
/// "migration-wizard-migrator-display-name-dia"; }` — the l10n id under
/// which the migration wizard localizes the Dia source's display name.
/// The base chain requires an override:
/// `engine/browser/components/migration/FileMigrators.sys.mjs:45-47`
/// throws `"FileMigrator.displayNameL10nID must be overridden."`; Dia
/// overrides it with this constant. Consumer (measured):
/// `src/zen/welcome/ZenWelcome.mjs:569-573` reads
/// `migrator.constructor.displayNameL10nID` and looks it up via
/// `l10n.formatValue(nameId)`, falling back to the raw id on failure.
///
/// A stateless static getter ports as a constant free function
/// (precedent: `key` above, Q1998).
#[must_use]
pub fn display_name_l10n_id() -> &'static str {
    "migration-wizard-migrator-display-name-dia"
}

/// Clean-room port of the `brandImage` static getter
/// (`DiaProfileMigrator.brandImage`, `ZenProfileMigrators.sys.mjs:203-205`,
/// Q2000).
///
/// Original observation: `static get brandImage() { return
/// "chrome://browser/content/zen-images/migration/dia.png"; }` — the
/// chrome URI of the brand image shown for the Dia source. The base
/// chain does not throw here but returns a default:
/// `engine/browser/components/migration/FileMigrators.sys.mjs:56-58`
/// returns `"chrome://global/skin/icons/defaultFavicon.svg"`; Dia
/// overrides it with this constant. Consumers (measured):
/// `src/zen/welcome/ZenWelcome.mjs:578` reads
/// `migrator.constructor.brandImage || kDefaultBrandImage` (the
/// fallback constant `:532` equals the base default) and
/// `engine/browser/components/migration/content/migration-wizard.mjs:544-547`
/// uses the value as CSS `content: url(...)` for the migrator icon.
///
/// A stateless static getter ports as a constant free function
/// (precedent: `key` above, Q1998).
#[must_use]
pub fn brand_image() -> &'static str {
    "chrome://browser/content/zen-images/migration/dia.png"
}

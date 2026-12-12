// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of the Dia profile migrator's static identity getters
//! from `src/zen/migration/ZenProfileMigrators.sys.mjs`
//! (`DiaProfileMigrator`, `:194`). Only the `key` getter (Q1998) is
//! ported here so far; the sibling getters `displayNameL10nID` (Q1999)
//! and `brandImage` (Q2000) remain pending in the queue.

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

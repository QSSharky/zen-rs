// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::migration::display_name_l10n_id;
use std::panic::{catch_unwind, AssertUnwindSafe};

#[test]
fn unit_returns_dia_l10n_id() {
    // The original body: `static get displayNameL10nID() { return
    // "migration-wizard-migrator-display-name-dia"; }` — the l10n id
    // under which the migration wizard localizes the Dia source's
    // display name, verbatim.
    assert_eq!(
        display_name_l10n_id(),
        "migration-wizard-migrator-display-name-dia"
    );
}

#[test]
fn unit_l10n_id_is_hyphenated_ascii() {
    // Observed shape: lowercase words joined by hyphens (the migration
    // wizard's l10n id namespace), ending with the source word "dia" —
    // no uppercase, no whitespace, no separators other than hyphens.
    let value = display_name_l10n_id();
    assert!(value.starts_with("migration-wizard-migrator-display-name-"));
    assert!(value.ends_with("-dia"));
    assert!(value.bytes().all(|b| b.is_ascii_lowercase() || b == b'-'));
}

#[test]
fn domain_no_parameters_single_point() {
    // The getter takes no receiver state and no arguments: the domain
    // is a single point. The oracle below is the literal observed
    // string, independent of the port body.
    let oracle = "migration-wizard-migrator-display-name-dia";
    for _ in 0..16 {
        assert_eq!(display_name_l10n_id(), oracle);
    }
}

#[test]
fn edge_constant_no_side_effects() {
    // Boundary: a constant getter has no state to boundary — no
    // mutation, no allocation beyond the static literal, and the
    // returned reference is stable across calls (same address).
    let a = display_name_l10n_id();
    let b = display_name_l10n_id();
    assert!(std::ptr::eq(a, b));
    assert_eq!(a.chars().count(), 42);
}

#[test]
fn purity_repeats_agree() {
    // No hidden state: repeated calls agree, and interleaving other
    // operations cannot change the result (nothing is stored).
    for _ in 0..3 {
        assert_eq!(
            display_name_l10n_id(),
            "migration-wizard-migrator-display-name-dia"
        );
        let _ = display_name_l10n_id().len();
        assert_eq!(
            display_name_l10n_id(),
            "migration-wizard-migrator-display-name-dia"
        );
    }
}

#[test]
fn family_wizard_l10n_lookup_oracle() {
    // Measured family: one definition position (:199, DiaProfileMigrator
    // — the only `static get displayNameL10nID` in the file; the base
    // chain throws instead: `FileMigrators.sys.mjs:45-47` "must be
    // overridden"). Consumer: `ZenWelcome.mjs:569-573` reads
    // `migrator.constructor.displayNameL10nID` and looks it up via
    // `l10n.formatValue(nameId) || nameId`. The oracle below models
    // that lookup independently: a resolved translation when the table
    // has an entry, the raw id otherwise — the id itself never throws.
    fn oracle_format_value(
        table: &[(&'static str, &'static str)],
        id: &'static str,
    ) -> &'static str {
        table
            .iter()
            .find(|(k, _)| *k == id)
            .map(|(_, v)| *v)
            .unwrap_or(id)
    }
    let table = [("migration-wizard-migrator-display-name-dia", "Dia")];
    assert_eq!(oracle_format_value(&table, display_name_l10n_id()), "Dia");
    assert_eq!(
        oracle_format_value(&[], display_name_l10n_id()),
        "migration-wizard-migrator-display-name-dia"
    );
}

#[test]
fn security_total_constant_never_unwinds() {
    // Totality: the getter has no input and no seam — it cannot panic
    // for any call; catch_unwind always succeeds (the original static
    // getter has no try/catch either; the consumer's try/catch wraps
    // the l10n lookup, not the getter).
    let result = catch_unwind(AssertUnwindSafe(|| display_name_l10n_id()));
    assert!(result.is_ok());
    assert_eq!(
        result.unwrap(),
        "migration-wizard-migrator-display-name-dia"
    );
}

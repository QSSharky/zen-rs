// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{tab_menu, TabMenuCommand, TabMenuEntry};

/// Independent reference model: the expected descriptor built through
/// a separate construction path (tuple-driven, distinct code path
/// from the unit).
fn reference_tab_menu() -> Vec<TabMenuEntry> {
    let fields = [("library-downloads-clear-all", TabMenuCommand)];
    fields
        .iter()
        .map(|(l10n_id, command)| TabMenuEntry {
            l10n_id: (*l10n_id).to_string(),
            command: *command,
        })
        .collect()
}

#[test]
fn unit_shape_single_entry() {
    // Observed contract (`ZenLibraryDownloadsSection.mjs:91-93`): the
    // array literal holds exactly one entry.
    assert_eq!(tab_menu().len(), 1);
}

#[test]
fn unit_l10n_id_pinned() {
    // The `l10nId` literal is pinned verbatim.
    assert_eq!(tab_menu()[0].l10n_id, "library-downloads-clear-all");
}

#[test]
fn unit_command_is_the_opaque_static_handle() {
    // The `command` key carries the module-local `clearDownloads`
    // binding as an opaque handle: equality only, no data rides along
    // (no identity fabricated at this position — recorded).
    assert_eq!(tab_menu()[0].command, TabMenuCommand);
}

#[test]
fn behavioral_equivalence_independent_reference() {
    // The unit equals the independently built descriptor.
    assert_eq!(tab_menu(), reference_tab_menu());
}

#[test]
fn purity_and_fresh_value_per_call() {
    // Repeated calls yield equal descriptors, and the value is fresh
    // per call: mutating one result cannot corrupt the next (the
    // literal allocates per call — no shared static state).
    let first = tab_menu();
    let second = tab_menu();
    assert_eq!(first, second);

    let mut mutated = tab_menu();
    mutated[0].l10n_id = String::from("mutated");
    mutated[0].command = TabMenuCommand;
    assert_eq!(tab_menu()[0].l10n_id, "library-downloads-clear-all");
}

#[test]
fn security_output_surface_is_inert_identifier() {
    // No input domain exists; the only surface is the output. The
    // pinned id is an inert l10n identifier; the command handle is
    // data-less (unit type).
    let entries = tab_menu();
    assert!(entries[0]
        .l10n_id
        .chars()
        .all(|c| c.is_ascii_lowercase() || c == '-'));
    assert!(!entries[0].l10n_id.contains('<'));
    assert!(!entries[0].l10n_id.contains(':'));
    assert_eq!(entries[0].command, TabMenuCommand);
}

#[test]
fn edge_command_field_carries_no_observable_data() {
    // The opaque handle is a unit type: two handles are always equal
    // (pins that no identity leaks through this position — the
    // module-local binding is static scope, recorded).
    let a = TabMenuCommand;
    let b = TabMenuCommand;
    assert_eq!(a, b);
    assert_eq!(a, tab_menu()[0].command);
}

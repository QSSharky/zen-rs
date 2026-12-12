// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{is_library_copy, LibraryCopyTarget, LIBRARY_COPY_ATTRIBUTE};

fn library_copy_target(has_attribute: Option<fn(&str) -> bool>) -> LibraryCopyTarget {
    LibraryCopyTarget { has_attribute }
}

/// Fake host attribute table: `hasAttribute` answers true only for the
/// pinned name — mirrors the writer `copy.setAttribute(
/// LIBRARY_COPY_ATTRIBUTE, "true")` (`ZenLibrarySpacesSection.mjs:532`).
fn host_has_library_copy_attribute(name: &str) -> bool {
    name == LIBRARY_COPY_ATTRIBUTE
}

/// Fake host without the attribute: the member answers false.
fn host_attribute_absent(name: &str) -> bool {
    let _ = name;
    false
}

/// Independent reference: an explicit nested match — a distinct mechanism
/// from the `Option` combinator chain.
fn reference_is_library_copy(target: Option<LibraryCopyTarget>) -> bool {
    match target {
        Some(carrier) => match carrier.has_attribute {
            Some(has_attribute) => has_attribute(LIBRARY_COPY_ATTRIBUTE),
            None => false,
        },
        None => false,
    }
}

#[test]
fn unit_library_copy_target_with_attribute() {
    // The probe answers true for a target carrying the pinned attribute
    // (`:75`); the writer side (`:532`) sets exactly that attribute.
    assert!(is_library_copy(Some(library_copy_target(Some(
        host_has_library_copy_attribute,
    )))));
}

#[test]
fn unit_library_copy_target_without_attribute() {
    // A target without the attribute answers false — the member call
    // happens, its answer is the fold's (`:75`).
    assert!(!is_library_copy(Some(library_copy_target(Some(
        host_attribute_absent,
    )))));
}

#[test]
fn edge_library_copy_nullish_target() {
    // The first `?.` hop: a nullish target short-circuits — the member
    // is never read (`event.target` nullish at the observed consumers
    // `ZenWindowSync.sys.mjs:401`, `ZenLibrarySpacesSection.mjs:98`).
    assert!(!is_library_copy(None));
}

#[test]
fn edge_library_copy_nullish_member() {
    // The second `?.` hop: the target exists but its `hasAttribute`
    // member is nullish — the call never happens, the fold answers
    // false. No null-vs-undefined distinction (recorded).
    assert!(!is_library_copy(Some(library_copy_target(None))));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let states = [
        (None, false),
        (Some(library_copy_target(None)), false),
        (
            Some(library_copy_target(Some(host_has_library_copy_attribute))),
            true,
        ),
        (
            Some(library_copy_target(Some(host_attribute_absent))),
            false,
        ),
    ];
    for (target, expected) in states {
        assert_eq!(is_library_copy(target), expected);
        assert_eq!(reference_is_library_copy(target), expected);
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    fn inert_table_has(name: &str) -> bool {
        matches!(
            name,
            "zen-library-copy" | "<script>alert(1)</script>" | "javascript:alert(1)" | "; rm -rf /"
        )
    }
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit's only string flow is the pinned name into
    // the injected method; the inert entries sit in the host's table as
    // plain data, equality-compared, never interpreted. The attribute
    // value `"true"` (`:532`) is the writer's business — a separate
    // position. No DOM, no FFI, no command execution, no panic.
    assert!(is_library_copy(Some(library_copy_target(Some(
        inert_table_has
    )))));
    assert!(!is_library_copy(None));
}

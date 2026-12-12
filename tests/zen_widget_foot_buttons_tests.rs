// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{foot_buttons, FootButtons, LibraryList};

fn library_list(parent: u64) -> LibraryList {
    LibraryList {
        parent_element: FootButtons(parent),
    }
}

/// Independent reference: a destructuring reconstruction — a distinct
/// mechanism from the direct member load.
fn reference_foot_buttons(list: LibraryList) -> FootButtons {
    let LibraryList { parent_element } = list;
    parent_element
}

#[test]
fn unit_foot_buttons_loads_parent() {
    // The pure member load (`:127-129`): the list's `parentElement`
    // comes back unchanged.
    assert_eq!(foot_buttons(library_list(9)), FootButtons(9));
}

#[test]
fn edge_foot_buttons_identity_extremes() {
    // Identity survives at the extremes — the handle is opaque, its
    // value neither clamped nor folded.
    assert_eq!(foot_buttons(library_list(0)), FootButtons(0));
    assert_eq!(foot_buttons(library_list(u64::MAX)), FootButtons(u64::MAX));
}

#[test]
fn edge_foot_buttons_two_lists_no_crossing() {
    // Per-list host state: distinct lists keep distinct parents — the
    // build path (`:241-249`) appends each list into the container.
    let first = library_list(31);
    let second = library_list(42);
    assert_eq!(foot_buttons(first), FootButtons(31));
    assert_eq!(foot_buttons(second), FootButtons(42));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for parent in [0, 1, u64::MAX] {
        let list = library_list(parent);
        assert_eq!(foot_buttons(list), reference_foot_buttons(list));
        assert_eq!(foot_buttons(list), FootButtons(parent));
    }
}

#[test]
fn edge_foot_buttons_repeated_read_stable() {
    // A pure load: repeated reads answer the same parent — no side
    // effect at the getter. The consumers dereference directly (`:170`,
    // `:183`, no guard) — the non-null contract is the construction's.
    let list = library_list(4);
    assert_eq!(foot_buttons(list), foot_buttons(list));
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the carrier is an opaque element handle (a u64
    // identity); inert strings are not representable, pinned by the type.
    // The consumers (`:170`, `:177`, `:183`, `:187` — the
    // `zen-library-stack-open` probe and the host iteration) are
    // separate positions. No DOM, no FFI, no command execution, no panic.
    assert_eq!(foot_buttons(library_list(6)), FootButtons(6));
    assert_ne!(foot_buttons(library_list(6)), FootButtons(7));
}

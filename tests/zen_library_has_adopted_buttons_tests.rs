// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{has_adopted_buttons, AdoptedButtons, ZenLibrary};

fn library_with_adoption(is_next: Option<u64>, sibling: Option<u64>, clone: u64) -> ZenLibrary {
    let mut library = ZenLibrary::new();
    library.original_buttons_next_sibling = Some(AdoptedButtons {
        is_next,
        sibling,
        clone,
    });
    library
}

fn reference_presence(library: &ZenLibrary) -> bool {
    // Independent reference: an explicit match — a distinct mechanism from `Option::is_some`.
    match library.original_buttons_next_sibling {
        Some(_) => true,
        None => false,
    }
}

#[test]
fn unit_false_when_none() {
    // `#originalButtonsNextSibling` init `null` (`ZenLibrary.mjs:64`).
    assert!(!has_adopted_buttons(&ZenLibrary::new()));
}

#[test]
fn unit_true_when_some() {
    assert!(has_adopted_buttons(&library_with_adoption(
        Some(1),
        Some(2),
        3
    )));
}

#[test]
fn edge_members_irrelevant() {
    // Presence is the whole observable (`!== null`), not member truthiness: all-null members
    // still read `true` — the record exists.
    assert!(has_adopted_buttons(&library_with_adoption(None, None, 0)));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let none = ZenLibrary::new();
    assert_eq!(has_adopted_buttons(&none), reference_presence(&none));
    let some = library_with_adoption(None, Some(9), u64::MAX);
    assert_eq!(has_adopted_buttons(&some), reference_presence(&some));
}

#[test]
fn edge_inert_handles_no_dereference() {
    // The handles are opaque identity stand-ins; extreme values change nothing (no dereference).
    assert!(has_adopted_buttons(&library_with_adoption(
        Some(u64::MAX),
        None,
        u64::MAX
    )));
    assert!(has_adopted_buttons(&library_with_adoption(
        Some(0),
        Some(0),
        0
    )));
}

#[test]
fn security_inert_payloads_no_interpretation() {
    // Sibling-field payloads sit in `id`/`active_tab`; the unit reads presence only. The DOM
    // calls of the adopt/restore consumers (`:420-429` — `before`/`after`/`classList.add`)
    // belong to their own (unqueued) positions — nothing here touches a node. No DOM/FFI.
    let mut library = library_with_adoption(Some(1), Some(2), 3);
    library.id = "<script>alert(1)</script>".to_string();
    library.active_tab = "; rm -rf /".to_string();
    assert!(has_adopted_buttons(&library));
    let mut plain = ZenLibrary::new();
    plain.id = "javascript:void(0)".to_string();
    assert!(!has_adopted_buttons(&plain));
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::{PinnedSetterDisposition, ZenFolderPinned};

fn reference_pinned_invariant(initial_is_zen_folder: bool, _attempted_value: bool) -> bool {
    // Independent test reference for the original invariant: ZenFolder "pinned" status
    // derives from its type (`isZenFolder`) and external assignment cannot change it
    // (original setter `set pinned(value) {}` with comment lines 211-217).
    initial_is_zen_folder
}

#[test]
fn unit_getter_returns_is_zen_folder() {
    let pinned_folder = ZenFolderPinned {
        is_zen_folder: true,
    };
    let plain_folder = ZenFolderPinned {
        is_zen_folder: false,
    };
    assert!(pinned_folder.pinned());
    assert!(!plain_folder.pinned());
}

#[test]
fn edge_setter_always_ignored_state_unchanged() {
    // Original setter intentionally ignores the value (observed no-op by design).
    let mut folder = ZenFolderPinned {
        is_zen_folder: true,
    };
    assert_eq!(folder.set_pinned(false), PinnedSetterDisposition::Ignored);
    assert_eq!(folder.set_pinned(true), PinnedSetterDisposition::Ignored);
    assert!(folder.pinned(), "state must stay derived from type");
    let plain = ZenFolderPinned {
        is_zen_folder: false,
    };
    assert_eq!(plain.set_pinned(true), PinnedSetterDisposition::Ignored);
    assert!(!plain.pinned());
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    for initial in [true, false] {
        for attempted in [true, false] {
            let folder = ZenFolderPinned {
                is_zen_folder: initial,
            };
            let _ = folder.set_pinned(attempted);
            assert_eq!(
                folder.pinned(),
                reference_pinned_invariant(initial, attempted)
            );
        }
    }
}

#[test]
fn security_no_string_surface_no_mutation_no_unknown_kind() {
    // bool-only domain: `<script>`, `javascript:`, `; rm -rf /`, `<script>alert(1)</script>`
    // are not representable as inputs (type-level guarantee); setter takes `&self`, so
    // mutation is impossible at the type level; no DOM/events/attributes; no panic.
    let folder = ZenFolderPinned {
        is_zen_folder: true,
    };
    assert_eq!(folder.set_pinned(true), PinnedSetterDisposition::Ignored);
    assert_eq!(folder.set_pinned(false), PinnedSetterDisposition::Ignored);
    assert!(folder.pinned());
}

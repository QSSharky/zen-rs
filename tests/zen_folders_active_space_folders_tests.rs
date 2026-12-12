// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::active_space_folders;

fn reference_active_space_folders<'a, T>(
    folders_enabled: bool,
    root_zen_folders: &'a [T],
) -> &'a [T] {
    // Independent test reference for `!foldersEnabled ? [] : querySelectorAll("zen-folder")`, no DOM.
    if !folders_enabled {
        &[]
    } else {
        root_zen_folders
    }
}

#[test]
fn unit_empty_when_folders_disabled() {
    let folders = vec![1, 2, 3];
    assert!(active_space_folders(false, &folders).is_empty());
}

#[test]
fn unit_preserves_order_and_contents_when_enabled() {
    let folders = vec!["parent", "child", "other"];
    assert_eq!(
        active_space_folders(true, &folders),
        ["parent", "child", "other"]
    );
}

#[test]
fn edge_empty_input_and_no_unknown_kind() {
    let empty: Vec<i32> = vec![];
    assert!(active_space_folders(true, &empty).is_empty());
    assert!(active_space_folders(false, &empty).is_empty());
}

#[test]
fn edge_no_bounds_no_overflow_no_panic() {
    let folders = [usize::MAX, 0, usize::MAX];
    assert_eq!(
        active_space_folders(true, &folders),
        [usize::MAX, 0, usize::MAX]
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let folders = vec!["a", "b", "c"];
    for enabled in [false, true] {
        assert_eq!(
            active_space_folders(enabled, &folders),
            reference_active_space_folders(enabled, &folders)
        );
    }
    let empty: Vec<&str> = vec![];
    assert_eq!(
        active_space_folders(true, &empty),
        reference_active_space_folders(true, &empty)
    );
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like entries are data only; no DOM/FFI/command execution.
    let folders = vec!["<script>alert(1)</script>", "; rm -rf /", "zen-folder"];
    assert_eq!(
        active_space_folders(true, &folders),
        ["<script>alert(1)</script>", "; rm -rf /", "zen-folder"]
    );
    assert!(active_space_folders(false, &folders).is_empty());
}

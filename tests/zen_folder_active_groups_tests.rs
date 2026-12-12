// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::folders::{active_groups, FolderGroup};

fn reference_active_groups(groups: &[FolderGroup], current_index: usize) -> Vec<usize> {
    // Independent test reference: original no-cycle algorithm on acyclic in-bounds input.
    let mut out = Vec::new();
    let mut current = Some(current_index);
    while let Some(index) = current {
        let group = &groups[index];
        if group.has_active {
            out.push(index);
        }
        current = group.parent;
    }
    out
}

#[test]
fn unit_self_first_then_active_ancestors() {
    let groups = vec![
        FolderGroup::new(true, None),
        FolderGroup::new(false, Some(0)),
        FolderGroup::new(true, Some(1)),
    ];
    assert_eq!(active_groups(&groups, 2), vec![2, 0]);
}

#[test]
fn unit_inactive_self_active_parent() {
    let groups = vec![
        FolderGroup::new(true, None),
        FolderGroup::new(false, Some(0)),
    ];
    assert_eq!(active_groups(&groups, 1), vec![0]);
    assert!(active_groups(&groups, 0).contains(&0));
}

#[test]
fn edge_none_inactive_all_empty() {
    assert!(active_groups(&[], 0).is_empty());
    assert!(active_groups(&[FolderGroup::new(false, None)], 0).is_empty());
    assert!(active_groups(&[FolderGroup::new(false, Some(0))], 0).is_empty());
}

#[test]
fn edge_out_of_bounds_parent_and_current_no_panic() {
    let groups = vec![
        FolderGroup::new(true, Some(99)),
        FolderGroup::new(true, Some(1)),
    ];
    assert_eq!(active_groups(&groups, 0), vec![0]);
    assert!(active_groups(&groups, 99).is_empty());
    assert!(active_groups(&groups, usize::MAX).is_empty());
}

#[test]
fn edge_cycle_safe_divergence_no_infinite_loop() {
    let groups = vec![
        FolderGroup::new(true, Some(1)),
        FolderGroup::new(true, Some(0)),
    ];
    assert_eq!(active_groups(&groups, 0), vec![0, 1]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference_on_acyclic_input() {
    let groups = vec![
        FolderGroup::new(true, None),
        FolderGroup::new(false, Some(0)),
        FolderGroup::new(true, Some(1)),
        FolderGroup::new(false, Some(2)),
    ];
    for current in 0..groups.len() {
        assert_eq!(
            active_groups(&groups, current),
            reference_active_groups(&groups, current)
        );
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // `FolderGroup` only `bool + Option<usize>`; no DOM/strings/commands/unknown; no unsafe/bounds/overflow.
    let groups = vec![
        FolderGroup::new(true, Some(usize::MAX)),
        FolderGroup::new(true, Some(0)),
    ];
    assert_eq!(active_groups(&groups, 1), vec![1, 0]);
    assert_eq!(active_groups(&groups, usize::MAX), Vec::<usize>::new());
}

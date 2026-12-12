// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{active_index, WorkspaceButton};

fn button(id: Option<&str>) -> WorkspaceButton {
    WorkspaceButton::new(id.map(str::to_string))
}

fn reference_active_index(buttons: &[WorkspaceButton], selected: Option<usize>) -> Option<&str> {
    // Independent test reference for original `i==selected` + `zen-workspace-id`, safe no-DOM version.
    let selected = selected?;
    buttons.get(selected)?.zen_workspace_id.as_deref()
}

#[test]
fn unit_returns_workspace_id_at_selected_index() {
    let buttons = vec![button(Some("a")), button(Some("b")), button(Some("c"))];
    assert_eq!(active_index(&buttons, Some(1)), Some("b"));
}

#[test]
fn unit_none_when_no_selected_or_no_match() {
    let buttons = vec![button(Some("a"))];
    assert_eq!(active_index(&buttons, None), None);
    assert_eq!(active_index(&buttons, Some(1)), None);
    assert_eq!(active_index(&[], Some(0)), None);
    assert_eq!(active_index(&[], None), None);
}

#[test]
fn edge_missing_zen_workspace_id_returns_none_but_safe() {
    let buttons = vec![button(Some("a")), button(None), button(Some("c"))];
    assert_eq!(active_index(&buttons, Some(1)), None);
    assert_eq!(active_index(&buttons, Some(2)), Some("c"));
}

#[test]
fn edge_empty_id_is_preserved_not_dropped() {
    let buttons = vec![button(Some(""))];
    assert_eq!(active_index(&buttons, Some(0)), Some(""));
}

#[test]
fn edge_usize_max_no_bounds_no_overflow() {
    let buttons = vec![button(Some("a"))];
    assert_eq!(active_index(&buttons, Some(usize::MAX)), None);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let buttons = vec![
        button(Some("a")),
        button(None),
        button(Some("c")),
        button(Some("")),
    ];
    for selected in [
        None,
        Some(0),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
        Some(usize::MAX),
    ] {
        assert_eq!(
            active_index(&buttons, selected),
            reference_active_index(&buttons, selected)
        );
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like ids are returned as data; no DOM/FFI/command execution.
    let buttons = vec![
        button(Some("<script>alert(1)</script>")),
        button(Some("; rm -rf /")),
    ];
    assert_eq!(
        active_index(&buttons, Some(0)),
        Some("<script>alert(1)</script>")
    );
    assert_eq!(active_index(&buttons, Some(1)), Some("; rm -rf /"));
}

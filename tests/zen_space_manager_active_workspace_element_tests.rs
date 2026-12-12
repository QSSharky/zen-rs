// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{active_workspace_element, WorkspaceElement};

fn reference_active_workspace_element<'a>(
    active_workspace: Option<&str>,
    workspace_elements: &'a [WorkspaceElement],
) -> Option<&'a WorkspaceElement> {
    // Independent test reference for `workspaceElement(activeWorkspace)` + `document.getElementById`, no DOM.
    let workspace_id = active_workspace?;
    workspace_elements
        .iter()
        .find(|element| element.id == workspace_id)
}

#[test]
fn unit_finds_element_by_active_workspace_id() {
    let elements = vec![
        WorkspaceElement::new("a"),
        WorkspaceElement::new("workspace-1"),
    ];
    assert_eq!(
        active_workspace_element(Some("workspace-1"), &elements).map(|e| e.id.as_str()),
        Some("workspace-1")
    );
}

#[test]
fn unit_none_when_no_active_workspace_or_no_match() {
    let elements = vec![WorkspaceElement::new("a")];
    assert_eq!(active_workspace_element(None, &elements), None);
    assert_eq!(active_workspace_element(Some("missing"), &elements), None);
    assert_eq!(active_workspace_element(Some("a"), &[]), None);
}

#[test]
fn edge_empty_id_exact_match_no_unknown_kind() {
    let elements = vec![WorkspaceElement::new(""), WorkspaceElement::new("a")];
    assert_eq!(
        active_workspace_element(Some(""), &elements).map(|e| e.id.as_str()),
        Some("")
    );
    assert_eq!(
        active_workspace_element(Some("a"), &elements).map(|e| e.id.as_str()),
        Some("a")
    );
}

#[test]
fn edge_no_bounds_no_overflow_no_panic() {
    let elements = vec![WorkspaceElement::new("a")];
    assert_eq!(
        active_workspace_element(Some("a"), &elements[..]),
        active_workspace_element(Some("a"), &elements)
    );
    assert_eq!(active_workspace_element(Some(""), &elements[..0]), None);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let elements = vec![
        WorkspaceElement::new("a"),
        WorkspaceElement::new("workspace-1"),
        WorkspaceElement::new(""),
    ];
    for active in [
        None,
        Some(""),
        Some("a"),
        Some("workspace-1"),
        Some("missing"),
    ] {
        assert_eq!(
            active_workspace_element(active, &elements),
            reference_active_workspace_element(active, &elements)
        );
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like ids are lookup keys only; no DOM/FFI/command execution.
    let elements = vec![
        WorkspaceElement::new("<script>alert(1)</script>"),
        WorkspaceElement::new("; rm -rf /"),
    ];
    assert_eq!(
        active_workspace_element(Some("<script>alert(1)</script>"), &elements)
            .map(|e| e.id.as_str()),
        Some("<script>alert(1)</script>")
    );
    assert_eq!(
        active_workspace_element(Some("; rm -rf /"), &elements).map(|e| e.id.as_str()),
        Some("; rm -rf /")
    );
}

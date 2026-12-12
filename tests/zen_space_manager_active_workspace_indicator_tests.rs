// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{
    active_workspace_indicator, WorkspaceElement, WorkspaceIndicator,
};

fn reference_active_workspace_indicator(
    active_workspace_element: Option<&WorkspaceElement>,
) -> Option<&WorkspaceIndicator> {
    // Independent test reference for `activeWorkspaceElement?.indicator`.
    active_workspace_element.and_then(|element| element.indicator.as_ref())
}

#[test]
fn unit_none_when_no_active_workspace_element_or_indicator() {
    assert_eq!(active_workspace_indicator(None), None);
    let element = WorkspaceElement::new("workspace-1");
    assert_eq!(active_workspace_indicator(Some(&element)), None);
}

#[test]
fn unit_returns_indicator() {
    let element =
        WorkspaceElement::with_indicator("workspace-1", WorkspaceIndicator::new("indicator-1"));
    assert_eq!(
        active_workspace_indicator(Some(&element)).map(|i| i.id.as_str()),
        Some("indicator-1")
    );
}

#[test]
fn edge_empty_indicator_id_preserved() {
    let element = WorkspaceElement::with_indicator("workspace-1", WorkspaceIndicator::new(""));
    assert_eq!(
        active_workspace_indicator(Some(&element)).map(|i| i.id.as_str()),
        Some("")
    );
}

#[test]
fn edge_no_unknown_kind_no_panic() {
    let element =
        WorkspaceElement::with_indicator("<script>", WorkspaceIndicator::new("; rm -rf /"));
    assert_eq!(
        active_workspace_indicator(Some(&element)).map(|i| i.id.as_str()),
        Some("; rm -rf /")
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let no_indicator = WorkspaceElement::new("a");
    let with_indicator = WorkspaceElement::with_indicator("a", WorkspaceIndicator::new("i"));
    for element in [None, Some(&no_indicator), Some(&with_indicator)] {
        assert_eq!(
            active_workspace_indicator(element),
            reference_active_workspace_indicator(element)
        );
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like ids are data; no DOM/querySelector/attributes/FFI/command.
    let element = WorkspaceElement::with_indicator(
        "<script>alert(1)</script>",
        WorkspaceIndicator::new("javascript:alert(1)"),
    );
    assert_eq!(
        active_workspace_indicator(Some(&element)).map(|i| i.id.as_str()),
        Some("javascript:alert(1)")
    );
}

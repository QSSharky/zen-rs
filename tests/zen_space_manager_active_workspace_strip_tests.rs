// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{active_workspace_strip, Scrollbox, WorkspaceElement};

fn reference_active_workspace_strip<'a>(
    has_initialized_tabs_strip: bool,
    active_workspace_element: Option<&'a WorkspaceElement>,
    fallback_arrow_scrollbox: &'a Scrollbox,
) -> Option<&'a Scrollbox> {
    // Independent test reference for `_hasInitializedTabsStrip`, `arrowScrollbox`, `tabsContainer`.
    if !has_initialized_tabs_strip {
        Some(fallback_arrow_scrollbox)
    } else {
        active_workspace_element.and_then(|element| element.tabs_container.as_ref())
    }
}

#[test]
fn unit_not_initialized_returns_fallback_arrow_scrollbox() {
    let fallback = Scrollbox::new("arrow");
    assert_eq!(
        active_workspace_strip(false, None, &fallback).map(|s| s.id.as_str()),
        Some("arrow")
    );
}

#[test]
fn unit_initialized_returns_tabs_container() {
    let fallback = Scrollbox::new("arrow");
    let element = WorkspaceElement::with_tabs_container("workspace-1", Scrollbox::new("tabs"));
    assert_eq!(
        active_workspace_strip(true, Some(&element), &fallback).map(|s| s.id.as_str()),
        Some("tabs")
    );
}

#[test]
fn edge_initialized_none_or_missing_tabs_container_returns_none_not_fallback() {
    let fallback = Scrollbox::new("arrow");
    assert_eq!(active_workspace_strip(true, None, &fallback), None);
    let element = WorkspaceElement::new("workspace-1");
    assert_eq!(
        active_workspace_strip(true, Some(&element), &fallback),
        None
    );
}

#[test]
fn edge_not_initialized_ignores_active_workspace() {
    let fallback = Scrollbox::new("arrow");
    let element = WorkspaceElement::with_tabs_container("workspace-1", Scrollbox::new("tabs"));
    assert_eq!(
        active_workspace_strip(false, Some(&element), &fallback).map(|s| s.id.as_str()),
        Some("arrow")
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let fallback = Scrollbox::new("arrow");
    let no_tabs = WorkspaceElement::new("a");
    let with_tabs = WorkspaceElement::with_tabs_container("a", Scrollbox::new("tabs"));
    for initialized in [false, true] {
        for element in [None, Some(&no_tabs), Some(&with_tabs)] {
            assert_eq!(
                active_workspace_strip(initialized, element, &fallback),
                reference_active_workspace_strip(initialized, element, &fallback)
            );
        }
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like ids are data; no DOM/`gBrowser`/FFI/command execution.
    let fallback = Scrollbox::new("<script>alert(1)</script>");
    let element = WorkspaceElement::with_tabs_container("a", Scrollbox::new("; rm -rf /"));
    assert_eq!(
        active_workspace_strip(false, Some(&element), &fallback).map(|s| s.id.as_str()),
        Some("<script>alert(1)</script>")
    );
    assert_eq!(
        active_workspace_strip(true, Some(&element), &fallback).map(|s| s.id.as_str()),
        Some("; rm -rf /")
    );
}

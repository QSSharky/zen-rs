// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{active_scrollbox, ActiveWorkspaceElement, Scrollbox};

fn reference_active_scrollbox<'a>(
    active_workspace_element: Option<&'a ActiveWorkspaceElement>,
    fallback_arrow_scrollbox: &'a Scrollbox,
) -> &'a Scrollbox {
    // Independent test reference for `activeWorkspaceElement?.scrollbox ?? arrowScrollbox`.
    active_workspace_element
        .and_then(|element| element.scrollbox.as_ref())
        .unwrap_or(fallback_arrow_scrollbox)
}

#[test]
fn unit_prefers_active_workspace_scrollbox() {
    let fallback = Scrollbox::new("arrow");
    let own = Scrollbox::new("workspace");
    let element = ActiveWorkspaceElement::new(Some(own));
    assert_eq!(active_scrollbox(Some(&element), &fallback).id, "workspace");
}

#[test]
fn unit_fallback_when_no_active_workspace_or_no_scrollbox() {
    let fallback = Scrollbox::new("arrow");
    assert_eq!(active_scrollbox(None, &fallback).id, "arrow");
    let element = ActiveWorkspaceElement::new(None);
    assert_eq!(active_scrollbox(Some(&element), &fallback).id, "arrow");
}

#[test]
fn edge_nullish_only_not_unknown_no_panic() {
    let fallback = Scrollbox::new("");
    let element = ActiveWorkspaceElement::new(None);
    assert_eq!(active_scrollbox(Some(&element), &fallback).id, "");
    assert_eq!(active_scrollbox(None, &fallback).id, "");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let fallback = Scrollbox::new("arrow");
    let own = Scrollbox::new("own");
    let cases = [
        None,
        Some(ActiveWorkspaceElement::new(None)),
        Some(ActiveWorkspaceElement::new(Some(own))),
    ];
    for case in &cases {
        assert_eq!(
            active_scrollbox(case.as_ref(), &fallback),
            reference_active_scrollbox(case.as_ref(), &fallback)
        );
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like ids are returned as data; no DOM/FFI/command execution.
    let fallback = Scrollbox::new("<script>alert(1)</script>");
    let own = Scrollbox::new("; rm -rf /");
    let element = ActiveWorkspaceElement::new(Some(own));
    assert_eq!(active_scrollbox(Some(&element), &fallback).id, "; rm -rf /");
    assert_eq!(
        active_scrollbox(None, &fallback).id,
        "<script>alert(1)</script>"
    );
}

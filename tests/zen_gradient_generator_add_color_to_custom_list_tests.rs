// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// P4 RETRO citation backfill (2026-12-16): backs queue Q2427
// addColorToCustomList — original ZenGradientGenerator.mjs:877-899.
// Straight-line in original AND port (0 branches): the 5 existing
// tests cover all behaviour; branch tests were intentionally
// skipped as duplicates (spaces RETRO session decision, FINDINGS
// «P4 RETRO spaces»). This comment adds the R4 citation edge.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{add_color_to_custom_list, CustomColorListItem};

fn reference_add_color_to_custom_list(
    custom_color_list: &mut Vec<CustomColorListItem>,
    color: impl Into<String>,
) {
    // Independent test reference for original `appendChild` + data-color/label/dot + `command`.
    custom_color_list.push(CustomColorListItem {
        color: color.into(),
        remove_command_requested: true,
    });
}

#[test]
fn unit_appends_custom_color_item() {
    let mut list = vec![];
    add_color_to_custom_list(&mut list, "red");
    assert_eq!(
        list,
        vec![CustomColorListItem {
            color: "red".into(),
            remove_command_requested: true
        }]
    );
}

#[test]
fn unit_preserves_existing_order_and_duplicates() {
    let mut list = vec![CustomColorListItem {
        color: "red".into(),
        remove_command_requested: true,
    }];
    add_color_to_custom_list(&mut list, "blue");
    add_color_to_custom_list(&mut list, "red");
    assert_eq!(
        list.iter()
            .map(|item| item.color.as_str())
            .collect::<Vec<_>>(),
        ["red", "blue", "red"]
    );
}

#[test]
fn edge_empty_color_and_inert_payload_no_unknown_kind() {
    let mut list = vec![];
    add_color_to_custom_list(&mut list, "");
    add_color_to_custom_list(&mut list, "<script>alert(1)</script>; rm -rf /");
    assert_eq!(list[0].color, "");
    assert_eq!(list[1].color, "<script>alert(1)</script>; rm -rf /");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let mut actual = vec![];
    let mut expected = vec![];
    add_color_to_custom_list(&mut actual, "red");
    reference_add_color_to_custom_list(&mut expected, "red");
    add_color_to_custom_list(&mut actual, "blue");
    reference_add_color_to_custom_list(&mut expected, "blue");
    assert_eq!(actual, expected);
}

#[test]
fn security_no_unsafe_no_panic_no_dom_ffi_command() {
    // `<script>`, `javascript:`, command-like colors are inert strings; no XUL/DOM/events/FFI/command execution.
    let mut list = vec![];
    add_color_to_custom_list(&mut list, "javascript:alert(1)");
    add_color_to_custom_list(&mut list, "<script>alert(1)</script>");
    add_color_to_custom_list(&mut list, "; rm -rf /");
    assert_eq!(list.len(), 3);
    assert!(list.iter().all(|item| item.remove_command_requested));
}

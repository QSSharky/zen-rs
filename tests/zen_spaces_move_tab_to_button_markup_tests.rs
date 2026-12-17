// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `static get moveTabToButtonMarkup()`
// — `src/zen/spaces/ZenSpace.mjs:112` (Q2523): the VERBATIM markup
// template. Pins from probe b121_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::move_tab_to_button_markup;

fn reference_markup() -> String {
    // Independent test reference for the template literal
    // (ZenSpace.mjs:113-117): assembled from parts (leading
    // newline, 6-space indent, 21-space continuation indents,
    // trailing newline + 4 spaces) instead of one raw literal.
    let mut s = String::new();
    s.push('\n');
    s.push_str("      <toolbarbutton class=\"toolbarbutton-1 chromeclass-toolbar-additional zen-workspaces-actions\"");
    s.push('\n');
    s.push_str(&format!(
        "{}tooltip=\"dynamic-shortcut-tooltip\"",
        " ".repeat(21)
    ));
    s.push('\n');
    s.push_str(&format!(
        "{}data-l10n-id=\"zen-move-tab-to-workspace-button\" />",
        " ".repeat(21)
    ));
    s.push('\n');
    s.push_str("    ");
    s
}

#[test]
fn unit_leading_newline() {
    // P1a: the template starts with a newline (the backtick
    // immediately followed by the line break).
    assert!(move_tab_to_button_markup().starts_with('\n'));
}

#[test]
fn unit_indent_structure() {
    // P1b/P1c/P1d: the toolbarbutton line indents 6 spaces; the
    // tooltip and data-l10n-id lines indent 21 spaces (aligned
    // under the class attribute).
    let lines: Vec<&str> = move_tab_to_button_markup().split('\n').collect();
    assert!(lines[1].starts_with("      <toolbarbutton"));
    assert!(lines[2].starts_with(&format!("{}tooltip", " ".repeat(21))));
    assert!(lines[3].starts_with(&format!("{}data-l10n-id", " ".repeat(21))));
}

#[test]
fn unit_trailing_newline_4_spaces() {
    // P1e: the template ends with a newline + 4 spaces (the
    // closing backtick's indentation).
    assert!(move_tab_to_button_markup().ends_with("\n    "));
}

#[test]
fn unit_class_list_verbatim() {
    // P1f: the class list — VERBATIM three-token sequence.
    assert!(move_tab_to_button_markup().contains(
        "class=\"toolbarbutton-1 chromeclass-toolbar-additional zen-workspaces-actions\""
    ));
}

#[test]
fn unit_self_closing_and_tooltip_and_l10n() {
    // P1h + the remaining VERBATIM attributes: self-closing "/>",
    // the dynamic tooltip, the l10n id.
    let markup = move_tab_to_button_markup();
    assert!(markup.trim_end().ends_with("/>"));
    assert!(markup.contains("tooltip=\"dynamic-shortcut-tooltip\""));
    assert!(markup.contains("data-l10n-id=\"zen-move-tab-to-workspace-button\""));
}

#[test]
fn unit_exact_length() {
    // P1g: the byte-exact length (232) — the full-template witness.
    assert_eq!(move_tab_to_button_markup().len(), 232);
}

#[test]
fn unit_reference_matches_byte_for_byte() {
    // The port equals the independently assembled reference.
    assert_eq!(move_tab_to_button_markup(), reference_markup());
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — the constant template (static getter).
    let expected = reference_markup();
    for _ in 0..1000 {
        assert_eq!(move_tab_to_button_markup(), expected);
    }
}

#[test]
fn security_no_surface() {
    // The domain is EMPTY (a pure constant): no injection surface
    // whatsoever; the template cannot be altered from outside.
    let first = move_tab_to_button_markup();
    let second = move_tab_to_button_markup();
    assert_eq!(first, second);
    assert!(first.contains("zen-workspaces-actions"));
}

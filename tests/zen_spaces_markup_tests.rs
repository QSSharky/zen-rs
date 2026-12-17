// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `static get markup()` —
// `src/zen/spaces/ZenSpace.mjs:65` (Q2522): the VERBATIM
// workspace markup template (the port owns it BYTE-FOR-BYTE;
// precedent Q2523). Pins from probe b134_probe.js P1/P3/P4/P5/P6
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenSpace.mjs:65 — the queue row Q2522
// (exact line, no ranges).
use rewritten_rust::zen::spaces::markup;

/// Independent test reference (ZenSpace.mjs:67-108): assembled
/// from (indent, content) PARTS instead of one raw literal —
/// the structural independence per the Q2523 convention.
fn reference_markup() -> String {
    let parts: Vec<(usize, &str)> = vec![
        (8, "<vbox class=\"zen-workspace-tabs-section zen-current-workspace-indicator zen-squircle-before zen-drop-target\" flex=\"1\" context=\"zenWorkspaceMoreActions\">"),
        (10, "<stack class=\"zen-current-workspace-indicator-stack\">"),
        (12, "<image class=\"zen-current-workspace-indicator-chevron\" />"),
        (12, "<hbox class=\"zen-current-workspace-indicator-icon\" />"),
        (10, "</stack>"),
        (10, "<label class=\"zen-current-workspace-indicator-name no-squircles\" />"),
        (10, "<toolbarbutton class=\"toolbarbutton-1 chromeclass-toolbar-additional zen-workspaces-actions\" context=\"zenWorkspaceMoreActions\" />"),
        (8, "</vbox>"),
        (8, "<arrowscrollbox orient=\"vertical\" class=\"workspace-arrowscrollbox\">"),
        (10, "<vbox class=\"zen-workspace-tabs-section zen-workspace-pinned-tabs-section\" hide-separator=\"true\">"),
        (12, "<html:div class=\"zen-tab-group-start space-fake-collapsible-start\" style=\"order: -9999;\" />"),
        (12, "<hbox class=\"pinned-tabs-container-separator\">"),
        (14, "<toolbarseparator flex=\"1\" />"),
        (14, "<toolbarbutton command=\"cmd_zenCloseUnpinnedTabs\""),
        (29, "tooltip=\"dynamic-shortcut-tooltip\""),
        (29, "data-l10n-id=\"zen-workspaces-close-all-unpinned-tabs-title\""),
        (29, "class=\"zen-workspace-close-unpinned-tabs-button\" />"),
        (12, "</hbox>"),
        (10, "</vbox>"),
        (10, "<vbox class=\"zen-workspace-tabs-section zen-workspace-normal-tabs-section\">"),
        (12, "<!-- Let it as an ID to mantain compatibility with firefox's tabbrowser -->"),
        (12, "<hbox id=\"tabbrowser-arrowscrollbox-periphery\">"),
        (14, "<toolbartabstop/>"),
        (14, "<toolbarbutton id=\"tabs-newtab-button\""),
        (29, "class=\"toolbarbutton-1\""),
        (29, "command=\"cmd_newNavigatorTab\""),
        (29, "tooltip=\"dynamic-shortcut-tooltip\""),
        (29, "data-l10n-id=\"tabs-toolbar-new-tab\">"),
        (16, "<box class=\"zen-newtab-sublabel-anchor\">"),
        (18, "<label class=\"zen-tab-sublabel\" crop=\"end\" role=\"presentation\"/>"),
        (16, "</box>"),
        (14, "</toolbarbutton>"),
        (14, "<spacer class=\"closing-tabs-spacer\" style=\"width: 0;\"/>"),
        (12, "</hbox>"),
        (10, "</vbox>"),
        (8, "</arrowscrollbox>"),
        (8, "<vbox class=\"zen-workspace-empty-space\" flex=\"1\" />"),
        (8, "<hbox class=\"zen-workspace-scroll-to-tab no-squircles\" hidden=\"true\" role=\"button\""),
        (14, "data-l10n-id=\"zen-scroll-to-selected-tab\">"),
        (10, "<image class=\"zen-workspace-scroll-to-tab-icon\" />"),
        (10, "<image class=\"zen-workspace-scroll-to-tab-arrow\" />"),
        (8, "</hbox>"),
    ];
    let mut s = String::new();
    s.push('\n');
    for (indent, content) in parts {
        s.push_str(&" ".repeat(indent));
        s.push_str(content);
        s.push('\n');
    }
    // The trailing indent before the closing backtick (ZenSpace.mjs:109).
    s.push_str("      ");
    s
}

#[test]
fn unit_reference_equivalence_byte_exact() {
    // The port == the parts-assembled reference, BYTE-FOR-BYTE
    // (the strongest verbatim pin — probe P1a/P1b).
    assert_eq!(markup(), reference_markup().as_str());
}

#[test]
fn unit_length_and_shape() {
    // P1a/P1c: length 2584; 44 split-lines (1 empty + 42
    // content + 1 trailing-indent).
    let t = markup();
    assert_eq!(t.len(), 2584);
    assert_eq!(t.split('\n').count(), 44);
}

#[test]
fn unit_leading_trailing() {
    // P1d: starts with a newline (the backtick at line end);
    // ends with newline + 6 spaces (the closing backtick's
    // indentation — ZenSpace.mjs:109).
    let t = markup();
    assert!(t.starts_with('\n'));
    assert!(t.ends_with("\n      "));
    assert_eq!(t.chars().last().expect("last char"), ' ');
}

#[test]
fn unit_indent_histogram() {
    // P1e: the indent histogram 8:7, 10:10, 12:8, 14:7, 16:2,
    // 18:1, 29:7 (base 8; nesting +2; the attribute-continuation
    // lines align at 29 under the toolbarbutton class).
    let t = markup();
    let mut hist: Vec<(usize, usize)> = Vec::new();
    for line in t.split('\n').skip(1).take(42) {
        let n = line.len() - line.trim_start().len();
        if let Some(entry) = hist.iter_mut().find(|(k, _)| *k == n) {
            entry.1 += 1;
        } else {
            hist.push((n, 1));
        }
    }
    hist.sort();
    assert_eq!(
        hist,
        vec![
            (8, 7),
            (10, 10),
            (12, 8),
            (14, 7),
            (16, 2),
            (18, 1),
            (29, 7)
        ]
    );
}

#[test]
fn unit_typo_and_apostrophe_kept() {
    // P1f/P1g: the "mantain" TYPO and the "firefox's"
    // apostrophe are VERBATIM — data, NOT fixed (quirks stay).
    let t = markup();
    assert!(t.contains("mantain"));
    assert!(t.contains("firefox's tabbrowser"));
}

#[test]
fn unit_key_literals_verbatim() {
    // P1: the VERBATIM structure markers — section classes, the
    // tabbrowser-compat id, the commands, the styles.
    let t = markup();
    for lit in [
        "zen-workspace-tabs-section",
        "zen-current-workspace-indicator",
        "zen-squircle-before",
        "zen-drop-target",
        "zenWorkspaceMoreActions",
        "space-fake-collapsible-start",
        "order: -9999;",
        "cmd_zenCloseUnpinnedTabs",
        "cmd_newNavigatorTab",
        "tabs-newtab-button",
        "tabbrowser-arrowscrollbox-periphery",
        "zen-newtab-sublabel-anchor",
        "closing-tabs-spacer",
        "width: 0;",
        "zen-workspace-empty-space",
        "zen-scroll-to-selected-tab",
        "hidden=\"true\"",
        "role=\"button\"",
        "crop=\"end\"",
    ] {
        assert!(t.contains(lit), "missing: {lit}");
    }
}

#[test]
fn unit_structure_first_last_content() {
    // P1j: first content line — the root <vbox; last content
    // line — </hbox> (the scroll-to-tab close); the trailing
    // indent is exactly 6 spaces.
    let t = markup();
    let lines: Vec<&str> = t.split('\n').collect();
    assert!(lines[1].starts_with("        <vbox "));
    assert_eq!(lines[lines.len() - 2].trim(), "</hbox>");
    assert_eq!(lines[lines.len() - 1].len(), 6);
}

#[test]
fn behavioral_equivalence_input_independent() {
    // The getter is a PURE constant — the reference equals the
    // port for every dummy input (input-independence matrix).
    let reference = reference_markup();
    for i in 0..8 {
        assert_eq!(markup(), reference.as_str(), "i={i}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P4: 1000 calls — the identical string each time.
    for i in 0..1000 {
        assert_eq!(markup(), reference_markup().as_str(), "i={i}");
    }
}

#[test]
fn security_static_data_no_interpretation() {
    // P5: the template is STATIC DATA — no hash/backtick inside
    // (the raw-string safety invariant); the inner HTML comment
    // travels as data (P1i — the "mantain" comment is content).
    let t = markup();
    assert!(!t.contains('#'));
    assert!(!t.contains('`'));
    assert!(t.contains("<!-- Let it as an ID"));
}

#[test]
fn family_link_q2523_q2545_q2540() {
    // P6a: the Q2523 precedent (move_tab_to_button_markup — the
    // same & 'static str pure-constant family). Cross-family:
    // the indicator-name class appears BOTH here (the markup
    // data) and in the B133 on_indicator_rename_finished
    // selector (the runtime consumer — Q2540), and the
    // scroll-to-tab classes feed the B132 setup port (Q2545).
    assert!(markup().contains("zen-current-workspace-indicator-name"));
    assert!(markup().contains("zen-workspace-scroll-to-tab"));
    assert!(markup().contains("zen-workspace-pinned-tabs-section"));
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#renderShowButton(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:698`
// (Q1580 — size 14): the toolbarbutton tree + the platform-conditional
// icon + the recorded @click binding. Citation:
// ZenLibraryDownloadsSection.mjs:698 — the queue row Q1580 (own line,
// exact, no range). Pins from probe b343_probe.js RB1-RB6 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::render_show_button;
use rewritten_rust::zen::library::sections::downloads::ButtonRender;
use rewritten_rust::zen::library::sections::downloads::ClickBinding;
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::downloads::SHOW_IN_FOLDER_ICON_MACOS;
use rewritten_rust::zen::library::sections::downloads::SHOW_IN_FOLDER_ICON_OTHER;

/// The IN-TEST reference — an independent re-derivation (the icon
/// choice as a separate leg; a different algorithm shape from the
/// port's inline conditional).
fn ref_icon(is_macos: bool) -> &'static str {
    if is_macos {
        "chrome://browser/skin/zen-icons/search-glass.svg"
    } else {
        "chrome://browser/skin/zen-icons/folder.svg"
    }
}

fn attr(node: &RenderNode, name: &str) -> Option<String> {
    match node {
        RenderNode::Element { attrs, .. } => attrs
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.clone()),
        RenderNode::Text(_) => None,
    }
}

fn children(node: &RenderNode) -> &[RenderNode] {
    match node {
        RenderNode::Element { children, .. } => children,
        RenderNode::Text(_) => &[],
    }
}

#[test]
fn unit_main_behavior_macos() {
    // RB1: the macOS branch — search-glass.svg (VERBATIM).
    let render = render_show_button(42, true);
    let img = &children(&render.node)[0];
    assert_eq!(
        attr(img, "src"),
        Some("chrome://browser/skin/zen-icons/search-glass.svg".to_string())
    );
}

#[test]
fn unit_main_behavior_other() {
    // RB2: the other-platform branch — folder.svg (VERBATIM).
    let render = render_show_button(42, false);
    let img = &children(&render.node)[0];
    assert_eq!(
        attr(img, "src"),
        Some("chrome://browser/skin/zen-icons/folder.svg".to_string())
    );
}

#[test]
fn edge_platform_branch() {
    // RB3: the two icons DIFFER (the platform branch matters — the
    // conditional is not degenerate).
    let macos = render_show_button(1, true);
    let other = render_show_button(1, false);
    let macos_img = &children(&macos.node)[0];
    let other_img = &children(&other.node)[0];
    assert_ne!(attr(macos_img, "src"), attr(other_img, "src"));
}

#[test]
fn edge_constant_pin() {
    // RB2/RB4: the port-side constants (B227/B308 VERBATIM precedent —
    // the original :46-49 platform conditional literals).
    assert_eq!(
        SHOW_IN_FOLDER_ICON_MACOS,
        "chrome://browser/skin/zen-icons/search-glass.svg"
    );
    assert_eq!(
        SHOW_IN_FOLDER_ICON_OTHER,
        "chrome://browser/skin/zen-icons/folder.svg"
    );
    // The constants DIFFER (the conditional carries information).
    assert_ne!(SHOW_IN_FOLDER_ICON_MACOS, SHOW_IN_FOLDER_ICON_OTHER);
}

#[test]
fn edge_tree_and_binding() {
    // RB4/RB5: the tree literals + the recorded @click legs
    // (stopPropagation TRUE — leg 1; the show_in_folder hook target —
    // leg 2; the real port Q1561 — the host wires it; B238 opaque).
    let render = render_show_button(7, false);
    match &render.node {
        RenderNode::Element { tag, .. } => assert_eq!(*tag, "toolbarbutton"),
        _ => panic!(),
    }
    assert_eq!(
        attr(&render.node, "class"),
        Some("toolbarbutton-1".to_string())
    );
    assert_eq!(
        attr(&render.node, "data-l10n-id"),
        Some("library-downloads-show-button".to_string())
    );
    let img = &children(&render.node)[0];
    assert_eq!(attr(img, "class"), Some("toolbarbutton-icon".to_string()));
    assert_eq!(attr(img, "alt"), Some(String::new()));
    assert_eq!(
        render.click,
        ClickBinding {
            stop_propagation: true,
            hook_target: 7,
        }
    );
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the platform domain.
    for is_macos in [true, false] {
        let render = render_show_button(9, is_macos);
        let img = &children(&render.node)[0];
        assert_eq!(attr(img, "src"), Some(ref_icon(is_macos).to_string()));
    }
}

#[test]
fn purity_1000_calls() {
    // RB6: x1000 — deterministic per platform.
    for i in 0..1000 {
        let is_macos = i % 2 == 0;
        let a: ButtonRender = render_show_button(i, is_macos);
        let b = render_show_button(i, is_macos);
        assert_eq!(a, b);
        assert_eq!(a.click.hook_target, i);
    }
}

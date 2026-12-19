// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#renderSubtitle(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:634`
// (Q1577 — size 21): the statusNode branch + the url leg. Citation:
// ZenLibraryDownloadsSection.mjs:634 — the queue row Q1577 (own line,
// exact, no range). Pins from probe b343_probe.js RS1-RS6 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::render_subtitle;
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use std::cell::RefCell;

/// The IN-TEST reference — an independent re-derivation (tuple-shape
/// nodes; a different algorithm shape from the port's enum descriptor).
fn ref_subtitle(opens: bool, status_text: &str, format_url: &str) -> RefNode {
    let status = if opens {
        RefNode::El(
            "span",
            vec![
                ("class", "zen-library-download-status"),
                ("data-l10n-id", "library-downloads-open-when-done"),
            ],
            vec![],
        )
    } else {
        RefNode::El(
            "span",
            vec![("class", "zen-library-download-status")],
            vec![RefNode::Tx(status_text.to_string())],
        )
    };
    RefNode::El(
        "span",
        vec![("class", "zen-library-row-subtitle")],
        vec![
            status,
            RefNode::El(
                "span",
                vec![("class", "zen-library-download-url")],
                vec![RefNode::Tx(format_url.to_string())],
            ),
        ],
    )
}

enum RefNode {
    El(
        &'static str,
        Vec<(&'static str, &'static str)>,
        Vec<RefNode>,
    ),
    Tx(String),
}

/// Runs the port with the three recorded-call seams; returns the node +
/// the leg sequence (the B232 recorded-call convention).
fn run_subtitle(
    download: u64,
    source_url: &str,
    opens: bool,
    status: &str,
    formatted: &str,
) -> (RenderNode, Vec<String>) {
    let legs: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let node = render_subtitle(
        download,
        source_url,
        |d| {
            legs.borrow_mut().push(format!("owd:{d}"));
            opens
        },
        |d| {
            legs.borrow_mut().push(format!("st:{d}"));
            status.to_string()
        },
        |u| {
            legs.borrow_mut().push(format!("fu:{u}"));
            formatted.to_string()
        },
    );
    (node, legs.into_inner())
}

/// The attr lookup helper (None for a text node or a missing name).
fn attr(node: &RenderNode, name: &str) -> Option<String> {
    match node {
        RenderNode::Element { attrs, .. } => attrs
            .iter()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| v.clone()),
        RenderNode::Text(_) => None,
    }
}

/// The children helper (empty for a text node).
fn children(node: &RenderNode) -> &[RenderNode] {
    match node {
        RenderNode::Element { children, .. } => children,
        RenderNode::Text(_) => &[],
    }
}

#[test]
fn unit_main_behavior() {
    // RS1: the opensWhenDone TRUE branch — the l10n span, NO text child.
    let (node, _) = run_subtitle(42, "URL", true, "ST", "FU");
    let kids = children(&node);
    assert_eq!(kids.len(), 2);
    assert_eq!(
        attr(&kids[0], "data-l10n-id"),
        Some("library-downloads-open-when-done".to_string())
    );
    assert!(children(&kids[0]).is_empty());
}

#[test]
fn unit_false_branch() {
    // RS2: the FALSE branch — the text span carrying statusText VERBATIM.
    let (node, _) = run_subtitle(42, "URL", false, "статус", "FU");
    let kids = children(&node);
    assert_eq!(kids.len(), 2);
    let status_kids = children(&kids[0]);
    assert_eq!(status_kids.len(), 1);
    match &status_kids[0] {
        RenderNode::Text(t) => assert_eq!(t, "статус"),
        _ => panic!("status text expected"),
    }
}

#[test]
fn edge_root_structure() {
    // RS3: the root — subtitle class + TWO children (status, url order).
    let (node, _) = run_subtitle(1, "U", true, "S", "F");
    assert_eq!(
        attr(&node, "class"),
        Some("zen-library-row-subtitle".to_string())
    );
    assert_eq!(children(&node).len(), 2);
}

#[test]
fn edge_url_leg() {
    // RS4/RS5: the url span — formatUrl rides VERBATIM (both branches).
    for opens in [true, false] {
        let (node, _) = run_subtitle(7, "https://x", opens, "S", "ФУРЛ");
        let url_kid = &children(&node)[1];
        assert_eq!(
            attr(url_kid, "class"),
            Some("zen-library-download-url".to_string())
        );
        let text_kids = children(url_kid);
        assert_eq!(text_kids.len(), 1);
        match &text_kids[0] {
            RenderNode::Text(t) => assert_eq!(t, "ФУРЛ"),
            _ => panic!("url text expected"),
        }
    }
}

#[test]
fn edge_leg_order() {
    // The recorded-call legs IN ORDER (B232 convention):
    // TRUE → [opens_when_done, format_url] (2 legs; status_text SKIPPED).
    let (_, legs_true) = run_subtitle(42, "URL", true, "ST", "FU");
    assert_eq!(legs_true, vec!["owd:42".to_string(), "fu:URL".to_string()]);
    // FALSE → [opens_when_done, status_text, format_url] (3 legs).
    let (_, legs_false) = run_subtitle(42, "URL", false, "ST", "FU");
    assert_eq!(
        legs_false,
        vec![
            "owd:42".to_string(),
            "st:42".to_string(),
            "fu:URL".to_string()
        ]
    );
}

#[test]
fn edge_literals_pin() {
    // The VERBATIM literals (B227 precedent — byte-pins): the status
    // class (both branches) + the l10n id (TRUE branch only).
    let (node_true, _) = run_subtitle(1, "U", true, "S", "F");
    let (node_false, _) = run_subtitle(1, "U", false, "S", "F");
    let status_true = &children(&node_true)[0];
    let status_false = &children(&node_false)[0];
    assert_eq!(
        attr(status_true, "class"),
        Some("zen-library-download-status".to_string())
    );
    assert_eq!(
        attr(status_false, "class"),
        Some("zen-library-download-status".to_string())
    );
    // The l10n id rides ONLY in the TRUE branch.
    assert_eq!(
        attr(status_true, "data-l10n-id"),
        Some("library-downloads-open-when-done".to_string())
    );
    assert_eq!(attr(status_false, "data-l10n-id"), None);
    // The attr INSERTION order (class FIRST, data-l10n-id SECOND).
    match status_true {
        RenderNode::Element { attrs, .. } => {
            assert_eq!(attrs[0].0, "class");
            assert_eq!(attrs[1].0, "data-l10n-id");
        }
        _ => panic!(),
    }
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the branch domain (deep
    // structural comparison).
    fn cmp(port: &RenderNode, reference: &RefNode) {
        match (port, reference) {
            (
                RenderNode::Element {
                    tag,
                    attrs,
                    children,
                },
                RefNode::El(r_tag, r_attrs, r_children),
            ) => {
                assert_eq!(*tag, *r_tag);
                assert_eq!(attrs.len(), r_attrs.len());
                for ((pn, pv), (rn, rv)) in attrs.iter().zip(r_attrs.iter()) {
                    assert_eq!(pn, rn);
                    assert_eq!(pv, *rv);
                }
                assert_eq!(children.len(), r_children.len());
                for (pc, rc) in children.iter().zip(r_children.iter()) {
                    cmp(pc, rc);
                }
            }
            (RenderNode::Text(t), RefNode::Tx(rt)) => assert_eq!(t, rt),
            _ => panic!("shape mismatch"),
        }
    }
    for opens in [true, false] {
        let (node, _) = run_subtitle(9, "https://ref", opens, "REF-ST", "REF-FU");
        cmp(&node, &ref_subtitle(opens, "REF-ST", "REF-FU"));
    }
}

#[test]
fn purity_1000_calls() {
    // RS6: x1000 — deterministic structure per branch.
    for i in 0..1000 {
        let opens = i % 2 == 0;
        let (node, legs) = run_subtitle(1, "U", opens, "S", "F");
        assert!(matches!(node, RenderNode::Element { .. }));
        assert_eq!(legs.len(), if opens { 2 } else { 3 });
    }
}

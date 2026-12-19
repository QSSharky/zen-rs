// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `static render(library)` —
// `src/zen/library/sections/ZenLibraryMediaSection.mjs:94`
// (Q1629 — size 9, STATIC). Citation: ZenLibraryMediaSection.mjs:94
// — the queue row Q1629 (own line, exact). The queue observation
// flagged a canonical-name collision ("unique winner is another
// original") — resolved at design time: the sections-level globs do
// NOT collide for `render` (the sections' `boosts` sibling carries no
// module-level `render`); the collision is CRATE-level (zen::boosts
// zap_bar_ops::render — the pre-existing sole provider) and is
// pinned by the B176-precedent explicit shadow in zen/mod.rs. This
// binary imports the FULL module path (the B175 affinity plan). Pins
// from probe b347_probe.js R1–R7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::media::{render, MediaSectionRender};
use rewritten_rust::zen::library::ZenLibrary;

fn run_render(library: &ZenLibrary) -> MediaSectionRender {
    render(library)
}

fn library_with_id(id: &str) -> ZenLibrary {
    let mut library = ZenLibrary::new();
    library.id = id.to_string();
    library
}

/// The expected descriptor tree (the B343/B346 convention — the
/// whole node compared as a literal; RenderNode: PartialEq).
fn expected_node() -> RenderNode {
    RenderNode::Element {
        tag: "zen-library-media-section",
        attrs: vec![
            ("class", "zen-library-section".to_string()),
            ("data-section", "media".to_string()),
        ],
        children: vec![],
    }
}

#[test]
fn unit_tag_verbatim() {
    // R1: the tag VERBATIM (the B227 precedent).
    let out = run_render(&library_with_id("lib-1"));
    assert_eq!(out.node, expected_node());
}

#[test]
fn unit_attrs_template_order() {
    // R2: the attrs in TEMPLATE order — class FIRST, data-section
    // SECOND (the insertion order the mirror keeps).
    let out = run_render(&library_with_id("lib-1"));
    if let RenderNode::Element { attrs, .. } = &out.node {
        assert_eq!(
            attrs,
            &vec![
                ("class", "zen-library-section".to_string()),
                ("data-section", "media".to_string()),
            ]
        );
    } else {
        assert!(false, "the template root must be an Element");
    }
}

#[test]
fn unit_children_void() {
    // R3: children EMPTY (the element is void in the template).
    let out = run_render(&library_with_id("lib-1"));
    if let RenderNode::Element { children, .. } = &out.node {
        assert!(children.is_empty());
    } else {
        assert!(false, "the template root must be an Element");
    }
}

#[test]
fn unit_library_id_recorded() {
    // R4: the library_id RECORDED — the `.library=${library}`
    // PROPERTY binding (:99 — the lit-html property syntax, NOT an
    // attribute) rides as the recorded identity (the B238
    // opaque-identity precedent: the port carries the id, the host
    // wires the object).
    let out = run_render(&library_with_id("lib-42"));
    assert_eq!(out.library_id, "lib-42");
}

#[test]
fn unit_binding_not_an_attr() {
    // R5: EXACTLY two attrs — the `.library` binding NEVER rides as
    // an attr (no "library"/".library" attr appears).
    let out = run_render(&library_with_id("x"));
    if let RenderNode::Element { attrs, .. } = &out.node {
        assert_eq!(attrs.len(), 2);
        assert!(
            !attrs.iter().any(|(name, _)| name.contains("library")),
            "the .library binding must NOT ride as an attr"
        );
    } else {
        assert!(false, "the template root must be an Element");
    }
}

#[test]
fn unit_literals_verbatim() {
    // R6: the literals VERBATIM (the B227 precedent) — class +
    // data-section values.
    let out = run_render(&library_with_id("x"));
    if let RenderNode::Element { attrs, .. } = &out.node {
        let values: Vec<&str> = attrs.iter().map(|(_, v)| v.as_str()).collect();
        assert_eq!(values, vec!["zen-library-section", "media"]);
    } else {
        assert!(false, "the template root must be an Element");
    }
}

#[test]
fn unit_id_flows_from_param() {
    // The port READS the id from the parameter (not a constant):
    // two libraries answer two recorded ids.
    assert_eq!(run_render(&library_with_id("a")).library_id, "a");
    assert_eq!(run_render(&library_with_id("b")).library_id, "b");
}

#[test]
fn purity_1000_deterministic() {
    // R7: x1000 — deterministic per library id.
    for i in 0..1000 {
        let lib = library_with_id(&format!("lib{i}"));
        assert_eq!(
            run_render(&lib),
            run_render(&lib),
            "nondeterministic at i={i}"
        );
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `renderItems()` —
// `src/zen/library/sections/ZenLibraryMediaSection.mjs:436`
// (Q1652 — size 20, SYNC, PUBLIC — the medium band; per-branch
// pins below). Citation: ZenLibraryMediaSection.mjs:436 — the
// queue row Q1652 (own line, exact; the observation flagged
// "canonical-name-collision; best body-sim=0.25 < 0.60" —
// resolved: the collision is the render_items NAME SET (search
// base stub Q1660 + history override Q1626 — B346); the sections-
// level binding stays the search base stub (the existing explicit
// shadow — UNCHANGED); this binary imports the media override via
// its FULL module path). The opt-in leg rides the renderOptIn
// seam (Q1654 — NOT ported; the B346 render_empty leg precedent).
// Pins from probe b347_probe.js IT1–IT8 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::media::render_items;
use std::cell::Cell;

fn run_render_items(
    enabled: bool,
    loading: bool,
    shown_len: usize,
    render_opt_in: impl FnOnce() -> RenderNode,
) -> RenderNode {
    render_items(enabled, loading, shown_len, render_opt_in)
}

/// The opt-in seam marker (the Q1654 stand-in — the host wires the
/// real skeleton+opt-in-card template).
fn opt_in_marker() -> RenderNode {
    RenderNode::Element {
        tag: "div",
        attrs: vec![("data-l10n-id", "OPT-IN-MARKER".to_string())],
        children: vec![],
    }
}

/// The attrs of an Element node (the branch discriminators).
fn attrs_of(node: &RenderNode) -> Vec<(&'static str, String)> {
    match node {
        RenderNode::Element { attrs, .. } => attrs.clone(),
        _ => vec![],
    }
}

#[test]
fn unit_opt_in_seam_when_disabled() {
    // IT1/IT6: disabled — the opt-in leg fires FIRST (the branch
    // priority: !enabled beats loading) and rides the seam marker.
    let calls = Cell::new(0usize);
    let out = run_render_items(false, true, 5, || {
        calls.set(calls.get() + 1);
        opt_in_marker()
    });
    assert_eq!(out, opt_in_marker());
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_loading_div_attrs() {
    // IT2: enabled + loading — the loading div with BOTH attrs in
    // TEMPLATE order (class «zen-library-empty» + data-l10n-id
    // «library-media-loading» — the literals VERBATIM).
    let out = run_render_items(true, true, 0, opt_in_marker);
    assert_eq!(
        attrs_of(&out),
        vec![
            ("class", "zen-library-empty".to_string()),
            ("data-l10n-id", "library-media-loading".to_string()),
        ]
    );
}

#[test]
fn unit_empty_div_attrs() {
    // IT3: enabled + !loading + shown EMPTY — the empty div with
    // the SAME class + «library-media-empty».
    let out = run_render_items(true, false, 0, opt_in_marker);
    assert_eq!(
        attrs_of(&out),
        vec![
            ("class", "zen-library-empty".to_string()),
            ("data-l10n-id", "library-media-empty".to_string()),
        ]
    );
}

#[test]
fn unit_grid_div_attrs() {
    // IT4: enabled + !loading + shown NON-empty — the grid div
    // (class «zen-library-media-grid» ONLY — the #fillGrid fill is
    // host-side; the template is void).
    let out = run_render_items(true, false, 1, opt_in_marker);
    assert_eq!(
        attrs_of(&out),
        vec![("class", "zen-library-media-grid".to_string())]
    );
}

#[test]
fn branch_loading_beats_empty() {
    // IT5: the branch PRIORITY — loading beats the shown-length
    // leg (shown=0 + loading → the LOADING l10n, not empty).
    let out = run_render_items(true, true, 0, opt_in_marker);
    let l10n = attrs_of(&out)
        .into_iter()
        .find(|(name, _)| *name == "data-l10n-id")
        .map(|(_, v)| v);
    assert_eq!(l10n, Some("library-media-loading".to_string()));
}

#[test]
fn branch_opt_in_beats_loading() {
    // IT6: disabled beats loading (the opt-in leg is FIRST — the
    // seam marker answers even with loading=true).
    let out = run_render_items(false, true, 0, opt_in_marker);
    assert_eq!(out, opt_in_marker());
}

#[test]
fn unit_all_branches_void_children() {
    // IT7: all divs are VOID — children [] in every branch (the
    // opt-in seam marker included — the marker shape is the test's
    // own choice; the three port branches carry no children).
    for (en, ld, len) in [
        (false, false, 0),
        (true, true, 0),
        (true, false, 0),
        (true, false, 9),
    ] {
        let out = run_render_items(en, ld, len, opt_in_marker);
        if let RenderNode::Element { children, .. } = &out {
            assert!(children.is_empty(), "branch ({en},{ld},{len}) must be void");
        } else {
            assert!(false, "branch ({en},{ld},{len}) must be an Element");
        }
    }
}

#[test]
fn unit_seam_not_consumed_on_other_branches() {
    // The FnOnce shape: on the enabled branches the seam is NEVER
    // CALLED (count 0) — the port does not pre-evaluate the opt-in
    // template (the lazy leg).
    let calls = Cell::new(0usize);
    let out = run_render_items(true, false, 3, || {
        calls.set(calls.get() + 1);
        opt_in_marker()
    });
    assert_eq!(calls.get(), 0);
    assert_eq!(
        attrs_of(&out),
        vec![("class", "zen-library-media-grid".to_string())]
    );
}

#[test]
fn purity_1000_deterministic() {
    // IT8: x1000 — deterministic per branch class.
    for i in 0..1000 {
        let en = i % 4 != 0;
        let ld = i % 4 == 1;
        let len = i % 2;
        assert_eq!(
            run_render_items(en, ld, len, opt_in_marker),
            run_render_items(en, ld, len, opt_in_marker),
            "nondeterministic at i={i}"
        );
    }
}

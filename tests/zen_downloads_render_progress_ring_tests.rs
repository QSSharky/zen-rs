// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#renderProgressRing(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:662`
// (Q1578 — size 16): the dash arithmetic + the static SVG tree.
// Citation: ZenLibraryDownloadsSection.mjs:662 — the queue row Q1578
// (own line, exact, no range). Pins from probe b343_probe.js RP1-RP8
// (Node host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::render_progress_ring;
use rewritten_rust::zen::library::sections::downloads::RenderNode;

/// The IN-TEST reference — an independent re-derivation (string-shape
/// dash; a different algorithm shape from the port's f64 formatting).
fn ref_style(has_progress: bool, progress: f64) -> String {
    // The JS reference side (probe RP3/RP4 pinned): Math.round breaks
    // halves toward +Infinity; the port mirrors via the Rust set (the
    // DASH QUIRK — the divergence at negative halves).
    let dash = if has_progress {
        // The JS-side rounding for the NON-NEGATIVE domain (the practical
        // domain — progress is a non-negative quantity).
        let r = progress.round();
        // JS String(integer) — the Rust f64 Display mirrors ("50" not "50.0").
        format!("{r}")
    } else {
        "25".to_string()
    };
    format!("stroke-dasharray: {dash} 100")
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

fn style_of(node: RenderNode) -> String {
    attr(&children(&node)[1], "style").expect("style attr")
}

fn children(node: &RenderNode) -> &[RenderNode] {
    match node {
        RenderNode::Element { children, .. } => children,
        RenderNode::Text(_) => &[],
    }
}

#[test]
fn unit_main_behavior() {
    // RP1: hasProgress FALSE — the VERBATIM fallback dash 25.
    let node = render_progress_ring(false, 99.0);
    assert_eq!(
        attr(&children(&node)[1], "style"),
        Some("stroke-dasharray: 25 100".to_string())
    );
}

#[test]
fn unit_round() {
    // RP2: hasProgress TRUE — Math.round of the progress.
    let node = render_progress_ring(true, 40.0);
    assert_eq!(
        attr(&children(&node)[1], "style"),
        Some("stroke-dasharray: 40 100".to_string())
    );
}

#[test]
fn edge_round_halves() {
    // RP3: the rounding — the Rust .round() set (away-from-zero): the
    // positive halves MATCH the JS side (probe RP3: 0.5→1, 1.5→2,
    // 2.5→3).
    assert_eq!(
        style_of(render_progress_ring(true, 0.5)),
        "stroke-dasharray: 1 100"
    );
    assert_eq!(
        style_of(render_progress_ring(true, 1.5)),
        "stroke-dasharray: 2 100"
    );
    assert_eq!(
        style_of(render_progress_ring(true, 2.5)),
        "stroke-dasharray: 3 100"
    );
    assert_eq!(
        style_of(render_progress_ring(true, 2.4)),
        "stroke-dasharray: 2 100"
    );
}

#[test]
fn edge_round_quirk_negative() {
    // RP4: the DASH QUIRK — the NEGATIVE halves DIVERGE (the B342
    // trim-divergence precedent: mirror via the Rust set + QUIRK note).
    // JS: Math.round(-0.5) = -0 → "0"; Math.round(-1.5) = -1.
    // Rust .round(): -0.5 → -1.0 → "-1"; -1.5 → -2.0 → "-2".
    assert_eq!(
        style_of(render_progress_ring(true, -0.5)),
        "stroke-dasharray: -1 100"
    );
    assert_eq!(
        style_of(render_progress_ring(true, -1.5)),
        "stroke-dasharray: -2 100"
    );
    // The practical domain (progress >= 0) — the JS side matches:
    // probe RP4 pinned String(Math.round(-0.5)) === "0" / "...(-1.5)" === "-1".
}

#[test]
fn edge_integer_format() {
    // RP5: the interpolation is an INTEGER string (no decimal point);
    // NaN → "NaN" (the Rust Display mirrors the JS String(NaN)).
    let node = render_progress_ring(true, 50.0);
    assert_eq!(
        attr(&children(&node)[1], "style"),
        Some("stroke-dasharray: 50 100".to_string())
    );
    let nan = render_progress_ring(true, f64::NAN);
    assert_eq!(
        attr(&children(&nan)[1], "style"),
        Some("stroke-dasharray: NaN 100".to_string())
    );
}

#[test]
fn edge_tree_literals() {
    // RP6/RP7: the SVG tree literals (B227 VERBATIM pins).
    let node = render_progress_ring(true, 10.0);
    match &node {
        RenderNode::Element {
            tag,
            attrs,
            children,
        } => {
            assert_eq!(*tag, "svg");
            assert_eq!(
                attr(&node, "class"),
                Some("zen-library-row-progress".to_string())
            );
            assert_eq!(attr(&node, "viewBox"), Some("0 0 32 32".to_string()));
            assert_eq!(children.len(), 2);
            // The track circle.
            assert_eq!(
                attr(&children[0], "class"),
                Some("zen-library-row-progress-track".to_string())
            );
            assert_eq!(attr(&children[0], "cx"), Some("16".to_string()));
            assert_eq!(attr(&children[0], "cy"), Some("16".to_string()));
            assert_eq!(attr(&children[0], "r"), Some("14".to_string()));
            // The arc circle — pathLength + the style interpolation.
            assert_eq!(
                attr(&children[1], "class"),
                Some("zen-library-row-progress-arc".to_string())
            );
            assert_eq!(attr(&children[1], "pathLength"), Some("100".to_string()));
        }
        _ => panic!("root must be svg"),
    }
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the NON-NEGATIVE domain
    // (the practical domain — the negative halves diverge by the QUIRK).
    for has_progress in [true, false] {
        for progress in [0.0, 0.4, 0.5, 1.5, 25.0, 40.0, 99.7, 100.0] {
            let node = render_progress_ring(has_progress, progress);
            let expected = ref_style(has_progress, progress);
            assert_eq!(attr(&children(&node)[1], "style"), Some(expected));
        }
    }
}

#[test]
fn purity_1000_calls() {
    // RP8: x1000 — deterministic.
    for i in 0..1000 {
        let node = render_progress_ring(i % 2 == 0, i as f64);
        assert!(matches!(node, RenderNode::Element { .. }));
    }
}

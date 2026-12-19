// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_getCrossedEdge(posX, posY, element,
// maxDistance)` — `src/zen/compact-mode/ZenCompactMode.mjs:930` (Q0991 —
// size 9): the rect clamp + the FIRST-edge-within-distance search (the
// Q0992 `find` lambda lives INSIDE — B079 mechanism). Citation:
// ZenCompactMode.mjs:930 — the queue row Q0991 (own line, exact, no
// range). Pins from probe b339_probe.js GX1-GX14 (Node host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::compact_mode::get_crossed_edge;

/// The witness rect (left, top, right, bottom) = [0, 0, 100, 50].
const RECT: (f64, f64, f64, f64) = (0.0, 0.0, 100.0, 50.0);

fn run_edge(
    pos_x: f64,
    pos_y: f64,
    rect: (f64, f64, f64, f64),
    max_distance: Option<f64>,
) -> Option<&'static str> {
    get_crossed_edge(pos_x, pos_y, rect, max_distance)
}

/// The IN-TEST reference — an independent clamp+find model. The clamp
/// uses explicit branches: a NaN coordinate fails every comparison and
/// passes through UNCHANGED — the same answer as the JS Math.min/max
/// NaN-poisoning (probe GX11).
fn ref_edge(
    pos_x: f64,
    pos_y: f64,
    rect: (f64, f64, f64, f64),
    max_distance: f64,
) -> Option<&'static str> {
    let (left, top, right, bottom) = rect;
    let mut pos_x = pos_x;
    let mut pos_y = pos_y;
    if pos_x < left {
        pos_x = left;
    } else if pos_x > right {
        pos_x = right;
    }
    if pos_y < top {
        pos_y = top;
    } else if pos_y > bottom {
        pos_y = bottom;
    }
    let edges: [(&str, f64); 4] = [
        ("top", top),
        ("bottom", bottom),
        ("left", left),
        ("right", right),
    ];
    for (index, (edge, value)) in edges.iter().enumerate() {
        let coordinate = if index < 2 { pos_y } else { pos_x };
        let delta = coordinate - *value;
        let distance = if delta < 0.0 { -delta } else { delta };
        if distance <= max_distance {
            return Some(*edge);
        }
    }
    None
}

#[test]
fn unit_main_behavior() {
    // GX1: the position ABOVE the top edge, within the distance (the
    // clamp pins posY to top; distance 0 <= 10) -> "top".
    assert_eq!(run_edge(50.0, -5.0, RECT, Some(10.0)), Some("top"));
}

#[test]
fn unit_four_edges() {
    // GX2/GX3/GX4: each out-of-rect position names ITS edge.
    assert_eq!(run_edge(50.0, 60.0, RECT, Some(10.0)), Some("bottom"));
    assert_eq!(run_edge(-5.0, 25.0, RECT, Some(10.0)), Some("left"));
    assert_eq!(run_edge(110.0, 25.0, RECT, Some(10.0)), Some("right"));
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the witness domain.
    let cases: Vec<(f64, f64, (f64, f64, f64, f64), f64)> = vec![
        (50.0, -5.0, RECT, 10.0),
        (50.0, 60.0, RECT, 10.0),
        (-5.0, 25.0, RECT, 10.0),
        (110.0, 25.0, RECT, 10.0),
        (50.0, 25.0, RECT, 10.0),
        (50.0, -1000.0, RECT, 10.0),
        (-5.0, -5.0, RECT, 10.0),
        (200.0, 25.0, RECT, 10.0),
        (50.0, 200.0, RECT, 10.0),
        (50.0, 10.0, RECT, 10.0),
        (50.0, 11.0, RECT, 10.0),
        (50.0, 30.0, RECT, 31.0),
        (f64::NAN, 25.0, RECT, 10.0),
        (-50.0, -55.0, (-100.0, -50.0, 0.0, 0.0), 10.0),
        (-50.0, -25.0, (-100.0, -50.0, 0.0, 0.0), 10.0),
        (60.0, 25.0, (50.0, 25.0, 50.0, 25.0), 10.0),
    ];
    for (pos_x, pos_y, rect, max_distance) in cases {
        let expected = ref_edge(pos_x, pos_y, rect, max_distance);
        let res = run_edge(pos_x, pos_y, rect, Some(max_distance));
        assert_eq!(res, expected, "case {:?}", (pos_x, pos_y, rect));
    }
}

#[test]
fn edge_clamp_extreme() {
    // GX6: an extreme out-of-bounds coordinate still clamps INTO the
    // rect — the boundary detection is total.
    assert_eq!(run_edge(50.0, -1000.0, RECT, Some(10.0)), Some("top"));
    assert_eq!(run_edge(50.0, 1000.0, RECT, Some(10.0)), Some("bottom"));
    assert_eq!(run_edge(-1000.0, 25.0, RECT, Some(10.0)), Some("left"));
    assert_eq!(run_edge(1000.0, 25.0, RECT, Some(10.0)), Some("right"));
}

#[test]
fn edge_corner_tie() {
    // GX7: the corner position clamps to (0, 0); the search order
    // ["top", "bottom", "left", "right"] makes TOP the first match.
    assert_eq!(run_edge(-5.0, -5.0, RECT, Some(10.0)), Some("top"));
}

#[test]
fn edge_axis_mapping() {
    // GX8a/GX8b: i < 2 (top/bottom) compare the Y coordinate; i >= 2
    // (left/right) compare the X coordinate — an out-of-rect X with an
    // inside Y names the X edge and vice versa.
    assert_eq!(run_edge(200.0, 25.0, RECT, Some(10.0)), Some("right"));
    assert_eq!(run_edge(50.0, 200.0, RECT, Some(10.0)), Some("bottom"));
}

#[test]
fn edge_distance_inclusive() {
    // GX9a/GX9b: the distance bound is INCLUSIVE (<=): exactly 10
    // matches; 11 does not.
    assert_eq!(run_edge(50.0, 10.0, RECT, Some(10.0)), Some("top"));
    assert_eq!(run_edge(50.0, 11.0, RECT, Some(10.0)), None);
}

#[test]
fn edge_custom_and_default_distance() {
    // GX10: an explicit maxDistance=31 covers the distance 30.
    assert_eq!(run_edge(50.0, 30.0, RECT, Some(31.0)), Some("top"));
    // GX14: the None default is 10 (JS parameter default, port-side):
    // 9 covers, 11 does not.
    assert_eq!(run_edge(50.0, 9.0, RECT, None), Some("top"));
    assert_eq!(run_edge(50.0, 11.0, RECT, None), None);
}

#[test]
fn edge_nan_poisoning() {
    // GX11: a NaN coordinate poisons the clamp (JS Math.min/max carry
    // NaN through; the js_min/js_max pair models it) — every distance
    // is NaN, every `<=` comparison is false -> None.
    assert_eq!(run_edge(f64::NAN, 25.0, RECT, Some(10.0)), None);
    assert_eq!(run_edge(50.0, f64::NAN, RECT, Some(10.0)), None);
}

#[test]
fn edge_negative_rect() {
    // GX12/GX12b: a fully negative rect — the same clamp+search answers.
    let rect = (-100.0, -50.0, 0.0, 0.0);
    assert_eq!(run_edge(-50.0, -55.0, rect, Some(10.0)), Some("top"));
    assert_eq!(run_edge(-50.0, -25.0, rect, Some(10.0)), None);
}

#[test]
fn edge_zero_size_rect() {
    // GX13: a zero-size rect [50, 25, 50, 25] — the clamp collapses any
    // position onto the point; the distance to top is 0 -> the first
    // match wins.
    assert_eq!(
        run_edge(60.0, 25.0, (50.0, 25.0, 50.0, 25.0), Some(10.0)),
        Some("top")
    );
    assert_eq!(
        run_edge(0.0, 0.0, (50.0, 25.0, 50.0, 25.0), Some(10.0)),
        Some("top")
    );
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::build_smooth_path;

/// Independent reference for `buildSmoothPath(points)`
/// (ZenBoostShareDialog.mjs:465-478): index-loop construction with a
/// different code shape (while-index + segment join) from the unit's
/// iterator-windows construction. Empty input → `None` (the original
/// dereferences `points[0]` → `TypeError`, no recovery path observed).
fn reference_build_smooth_path(points: &[(f64, f64)]) -> Option<String> {
    if points.is_empty() {
        return None;
    }
    let count = points.len();
    let mut segments: Vec<String> = Vec::new();
    segments.push(format!("M{} {}", points[0].0, points[0].1));
    let mut i = 1;
    while i + 1 < count {
        let (xi, yi) = points[i];
        let (xj, yj) = points[i + 1];
        segments.push(format!(
            "Q{} {} {} {}",
            xi,
            yi,
            (xi + xj) / 2.0,
            (yi + yj) / 2.0
        ));
        i += 1;
    }
    if count >= 2 {
        let (lx, ly) = points[count - 1];
        segments.push(format!("L{} {}", lx, ly));
    }
    Some(segments.join(" "))
}

#[test]
fn unit_three_points_m_q_l() {
    // Observed contract (:465-478): M-start, one Q per intermediate
    // point with the midpoint to the next point, L-tail to the last
    // point. Midpoint of (30,40)-(50,60) = (40,50).
    let points = [(10.0, 20.0), (30.0, 40.0), (50.0, 60.0)];
    assert_eq!(
        build_smooth_path(&points).as_deref(),
        Some("M10 20 Q30 40 40 50 L50 60")
    );
}

#[test]
fn unit_single_point_bare_move() {
    // Observed early-return branch (:466-468): length < 2 → bare
    // "M{x} {y}" start; for length 1 the unit's main path produces the
    // same string (no Q segments, no L tail).
    let points = [(7.5, -3.25)];
    assert_eq!(build_smooth_path(&points).as_deref(), Some("M7.5 -3.25"));
}

#[test]
fn edge_two_points_move_line() {
    // Length 2: the Q loop body never runs (i < 1 fails at once), the
    // L tail targets points[1].
    let points = [(0.0, 0.0), (4.0, 8.0)];
    assert_eq!(build_smooth_path(&points).as_deref(), Some("M0 0 L4 8"));
}

#[test]
fn edge_empty_input_is_error_channel() {
    // Observed: empty array → points[0].x throws TypeError (no guard).
    // Modeled as None — panic-free error channel, no fabricated
    // recovery path, no fabricated empty-path string.
    assert_eq!(build_smooth_path(&[]), None);
}

#[test]
fn behavioral_matches_independent_reference() {
    // Pixel-scale finite domain where JS Number::toString and Rust
    // f64 Display agree (shortest round-trip decimal, no exponent);
    // divergence boundary (exponent/-0/Infinity) recorded in the unit
    // doc — tests stay inside the observed signature-coordinate domain.
    let cases: Vec<Vec<(f64, f64)>> = vec![
        vec![(10.0, 20.0), (30.0, 40.0), (50.0, 60.0)],
        vec![(0.0, 0.0)],
        vec![
            (1.5, -2.25),
            (3.75, 4.0),
            (5.0, 6.5),
            (7.25, 8.0),
            (9.0, 10.5),
        ],
        vec![(-10.0, -20.0), (-30.0, -40.0)],
        vec![
            (100.0, 100.5),
            (200.25, 200.5),
            (300.0, 300.75),
            (400.0, 400.0),
            (500.0, 500.0),
        ],
    ];
    for points in &cases {
        assert_eq!(
            build_smooth_path(points),
            reference_build_smooth_path(points),
            "points={points:?}"
        );
    }
    // Empty-input parity.
    assert_eq!(
        build_smooth_path(&[]),
        reference_build_smooth_path(&[]),
        "empty input"
    );
}

#[test]
fn security_nonfinite_and_payload_inputs_are_inert_data() {
    // Input domain is numeric (f64) — string payloads (<script>,
    // javascript:, ; rm -rf /) cannot enter the unit at all; the unit
    // has no execution surface. NaN/Infinity inputs must not panic and
    // yield inert data strings (JS would print "NaN"/"Infinity" in
    // template contexts; Rust prints "NaN"/"inf" — divergence recorded
    // in the unit doc, out of the pixel domain).
    let with_nan = [(f64::NAN, 1.0), (2.0, 3.0), (4.0, 5.0)];
    let d = build_smooth_path(&with_nan);
    assert!(d.is_some(), "non-empty input must yield Some");
    if let Some(text) = d {
        assert!(text.starts_with('M'), "path grammar start");
        assert!(text.contains("NaN"), "NaN flows through as inert data");
    }
    let with_inf = [(f64::INFINITY, 0.0), (1.0, 1.0), (2.0, 2.0)];
    if let Some(text) = build_smooth_path(&with_inf) {
        assert!(text.contains("inf"), "Infinity flows through as data");
    }
    // Finite pixel-domain output is data-only: path-grammar characters
    // and numeric tokens — no script/command surface.
    let finite = [(10.0, 20.0), (30.0, 40.0), (50.0, 60.0)];
    if let Some(text) = build_smooth_path(&finite) {
        assert!(text
            .chars()
            .all(|c| { c.is_ascii_digit() || matches!(c, 'M' | 'Q' | 'L' | ' ' | '.' | '-') }));
    }
}

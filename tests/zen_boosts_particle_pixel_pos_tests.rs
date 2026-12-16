// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `particlePixelPos(index)` —
// `src/zen/boosts/ZenZapDissolve.sys.mjs:64` (Q0624): the grid layout
// (cols guard, row/col split, cell-center placement with the texture
// offsets). Pins from probe b106_probe.js P3a-P3e/P6a-P6c (Node v24
// host-language reimplementation; NOT original-code runs). The body is
// pure arithmetic (floor/mul/add) — the exact literals are IEEE-safe.
use rewritten_rust::zen::boosts::{particle_pixel_pos, GlVec2};

fn reference_particle_pixel_pos(index: f64, tw: f64, ps: f64, tl: f64, tt: f64) -> GlVec2 {
    // Independent test reference for the original GLSL
    // `cols = floor(u_TextureWidth / u_ParticleSize); if (cols < 1.0)
    //  cols = 1.0; row = floor(index / cols); col = index - row *
    //  cols; return vec2((col + 0.5) * ps + tl, (row + 0.5) * ps +
    //  tt);`.
    let mut cols = (tw / ps).floor();
    if cols < 1.0 {
        cols = 1.0;
    }
    let row = (index / cols).floor();
    let col = index - row * cols;
    GlVec2 {
        x: (col + 0.5) * ps + tl,
        y: (row + 0.5) * ps + tt,
    }
}

fn same_f64(x: f64, y: f64) -> bool {
    // IEEE-754 comparison tolerant to NaN (NaN != NaN); no panic.
    (x.is_nan() && y.is_nan()) || x == y
}

fn same_vec(a: GlVec2, b: GlVec2) -> bool {
    same_f64(a.x, b.x) && same_f64(a.y, b.y)
}

#[test]
fn unit_grid_first_cells() {
    // P3a: 10x10 grid (tw=100, ps=10): index 0 → cell (0,0) center
    // (5, 5); index 1 → cell (1,0) center (15, 5).
    assert_eq!(
        particle_pixel_pos(0.0, 100.0, 10.0, 0.0, 0.0),
        GlVec2 { x: 5.0, y: 5.0 }
    );
    assert_eq!(
        particle_pixel_pos(1.0, 100.0, 10.0, 0.0, 0.0),
        GlVec2 { x: 15.0, y: 5.0 }
    );
}

#[test]
fn unit_grid_row_wrap_with_offsets() {
    // P3b: index 11 → row 1, col 1; the texture offsets (5, 7) shift
    // both axes: x = 1.5*10 + 5 = 20; y = 1.5*10 + 7 = 22.
    assert_eq!(
        particle_pixel_pos(11.0, 100.0, 10.0, 5.0, 7.0),
        GlVec2 { x: 20.0, y: 22.0 }
    );
}

#[test]
fn edge_cols_guard_clamp() {
    // P3c: tw/ps < 1 → floor 0 → the guard clamps cols to 1: index 3
    // → row 3, col 0 → (5, 35). P6a: cols EXACTLY 1.0 (tw === ps) does
    // NOT trigger the guard (1.0 < 1.0 false): index 2 → row 2, col 0
    // → (5, 25).
    assert_eq!(
        particle_pixel_pos(3.0, 5.0, 10.0, 0.0, 0.0),
        GlVec2 { x: 5.0, y: 35.0 }
    );
    assert_eq!(
        particle_pixel_pos(2.0, 10.0, 10.0, 0.0, 0.0),
        GlVec2 { x: 5.0, y: 25.0 }
    );
}

#[test]
fn edge_row_boundary() {
    // P3d: index === cols (10) lands exactly on the row boundary:
    // row 1, col 0 → (5, 15).
    assert_eq!(
        particle_pixel_pos(10.0, 100.0, 10.0, 0.0, 0.0),
        GlVec2 { x: 5.0, y: 15.0 }
    );
}

#[test]
fn edge_axes_assignment() {
    // P3e: the axis assignment — x from col, y from row: index 3 in a
    // 10-wide grid → row 0, col 3 → x = 35, y = 5.
    assert_eq!(
        particle_pixel_pos(3.0, 100.0, 10.0, 0.0, 0.0),
        GlVec2 { x: 35.0, y: 5.0 }
    );
}

#[test]
fn edge_fractional_cols_floor() {
    // P6b: tw=95, ps=10 → floor(9.5) = 9 columns: index 20 → row 2,
    // col 2 → (25, 25).
    assert_eq!(
        particle_pixel_pos(20.0, 95.0, 10.0, 0.0, 0.0),
        GlVec2 { x: 25.0, y: 25.0 }
    );
}

#[test]
fn edge_negative_index_floor_semantics() {
    // P6c: a negative index follows the `floor` semantics: floor(-0.1)
    // = -1 → col = -1 - (-1 * 10) = 9 → x = 95; y = -0.5 * 10 = -5.
    // (The caller feeds `a_ParticleIndex >= 0`; the math mirrors.)
    assert_eq!(
        particle_pixel_pos(-1.0, 100.0, 10.0, 0.0, 0.0),
        GlVec2 { x: 95.0, y: -5.0 }
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases = [
        (0.0, 100.0, 10.0, 0.0, 0.0),
        (11.0, 100.0, 10.0, 5.0, 7.0),
        (3.0, 5.0, 10.0, 0.0, 0.0),
        (20.0, 95.0, 10.0, 0.0, 0.0),
        (7.0, 333.0, 17.5, -3.0, 2.5),
        (1000.0, 640.0, 8.0, 0.0, 0.0),
        (f64::MAX, 100.0, 10.0, 0.0, 0.0),
        (1.0, f64::NAN, 10.0, 0.0, 0.0),
    ];
    for (index, tw, ps, tl, tt) in cases {
        assert!(
            same_vec(
                particle_pixel_pos(index, tw, ps, tl, tt),
                reference_particle_pixel_pos(index, tw, ps, tl, tt)
            ),
            "mismatch for {index},{tw},{ps},{tl},{tt}"
        );
    }
}

#[test]
fn purity_repeated_calls_identical_bits() {
    // 1000 repeated calls — identical BITS.
    for k in 0..1000 {
        let a = particle_pixel_pos(k as f64, 100.0, 10.0, 0.0, 0.0);
        let b = particle_pixel_pos(k as f64, 100.0, 10.0, 0.0, 0.0);
        assert_eq!(a.x.to_bits(), b.x.to_bits());
        assert_eq!(a.y.to_bits(), b.y.to_bits());
    }
}

#[test]
fn security_hostile_floats_no_panic() {
    // f64-only domain: no injection surface (type-level); hostile
    // floats produce IEEE-754 results without panic. A zero particle
    // size yields the documented degenerate chain (cols = inf →
    // row 0 → col = index - 0*inf = NaN → x NaN; y = 0.5 * 0 = 0 —
    // probe-verified split).
    let z = particle_pixel_pos(5.0, 100.0, 0.0, 0.0, 0.0);
    assert!(z.x.is_nan());
    assert_eq!(z.y, 0.0);
    let n = particle_pixel_pos(f64::NAN, 100.0, 10.0, 0.0, 0.0);
    assert!(n.x.is_nan() && n.y.is_nan());
    // Determinism: a pure function gives the same result twice.
    assert_eq!(
        particle_pixel_pos(3.0, 100.0, 10.0, 1.0, 2.0),
        particle_pixel_pos(3.0, 100.0, 10.0, 1.0, 2.0)
    );
}

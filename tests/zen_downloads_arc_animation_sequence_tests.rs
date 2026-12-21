// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `create_arc_animation_sequence` —
// `src/zen/downloads/ZenDownloadAnimation.mjs:280-349` (Q1013 — size
// 70, SOLO batch B415). Pins from probe b415_q1013_probe.js P1-P15
// (Node v24 host-language reimplementation; NOT original-code runs):
// P1 length 61; P3 piecewise opacity legs + float dust; P4 scale legs
// + end-scale dust; P6 arc sign; P7/P10/P15 rotation lerp chain +
// iteration-0 zero; P13 `**2` == square (0 divergences).
use rewritten_rust::zen::downloads::download_animation::{
    create_arc_animation_sequence, ease_in_out_quad,
};

fn run_create_arc_animation_sequence(
    distance_x: f64,
    distance_y: f64,
    arc_height: f64,
    should_arc_downward: bool,
) -> rewritten_rust::zen::downloads::download_animation::ArcAnimationSequence {
    create_arc_animation_sequence(distance_x, distance_y, arc_height, should_arc_downward)
}

// P1: the INCLUSIVE loop — steps + 1 = 61 entries in all three legs.
#[test]
fn unit_chain_witness_length() {
    let seq = run_create_arc_animation_sequence(100.0, -50.0, 30.0, true);
    assert_eq!(seq.offset.len(), 61);
    assert_eq!(seq.opacity.len(), 61);
    assert_eq!(seq.transform.len(), 61);
    assert_eq!(seq.offset[0], 0.0);
    assert_eq!(seq.offset[60], 1.0);
}

// P2/P3: the offset ratio and the piecewise opacity legs with the
// RECORDED quirks: the >1 pre-fade value (58/60), the 0.1666666666666674
// fade leg and the 2.220446049250313e-16 float dust at the final step
// (NOT 0 — `1 - 0.9999999999999998`).
#[test]
fn unit_chain_witness_opacity_legs() {
    let seq = run_create_arc_animation_sequence(100.0, -50.0, 30.0, true);
    assert_eq!(seq.offset[6], 0.1);
    assert_eq!(seq.opacity[0], 0.3);
    assert_eq!(seq.opacity[17], 0.8666666666666667);
    assert_eq!(seq.opacity[18], 0.9);
    assert_eq!(seq.opacity[19], 0.9027777777777778);
    assert_eq!(seq.opacity[54], 1.0);
    assert_eq!(seq.opacity[58], 1.011111111111111);
    assert_eq!(seq.opacity[59], 0.1666666666666674);
    assert_eq!(seq.opacity[60], 2.220446049250313e-16);
}

// P4: the piecewise scale legs; the final scale is the float dust
// 0.44999999999999996, NOT SCALE_END (RECORDED, not fixed).
#[test]
fn unit_chain_witness_scale_legs() {
    let seq = run_create_arc_animation_sequence(100.0, -50.0, 30.0, true);
    assert!(seq.transform[30].ends_with("scale(1.8)"));
    assert!(seq.transform[60].ends_with("scale(0.44999999999999996)"));
}

// P4/P7/P15: the full transform strings — iteration 0 is the unconditional
// zero rotation with the 0.5 start scale; the witness rows ride the probe
// table (the f64 Display shortest round-trip mirrors the JS toString).
#[test]
fn unit_chain_witness_transform_up() {
    let seq = run_create_arc_animation_sequence(100.0, -50.0, 30.0, true);
    assert_eq!(
        seq.transform[0],
        "translate(calc(0px - 50%), calc(0px - 50%)) rotate(0deg) scale(0.5)"
    );
    assert_eq!(
        seq.transform[1],
        "translate(calc(0.05555555555555555px - 50%), calc(0.03885185185184871px - 50%)) rotate(-0.8996461696495968deg) scale(0.5433333333333333)"
    );
    assert_eq!(
        seq.transform[6],
        "translate(calc(2.0000000000000004px - 50%), calc(1.3520000000000005px - 50%)) rotate(-5.253934075344125deg) scale(0.76)"
    );
    assert_eq!(
        seq.transform[30],
        "translate(calc(50px - 50%), calc(5px - 50%)) rotate(-22.27226965502222deg) scale(1.8)"
    );
    assert_eq!(
        seq.transform[60],
        "translate(calc(100px - 50%), calc(-50px - 50%)) rotate(4.328280309359131deg) scale(0.44999999999999996)"
    );
}

// P6/P10: the arc sign flips the y leg (mid: -25+30=5 vs -25-30=-55)
// and the rotation chain accordingly (21.858... vs -22.272...).
// HOST-LANGUAGE DIVERGENCE (RECORDED, not fixed): the Rust libm
// `atan2` differs from JS `Math.atan2` by the last ulp inside the
// 60-step lerp chain — row 60 of the down-domain: Rust
// -5.451294156132764 vs the probe witness -5.451294156132767 (the up-
// domain rows match bit-exact). The pin rides the RUST value.
#[test]
fn unit_chain_witness_transform_down() {
    let seq = run_create_arc_animation_sequence(100.0, -50.0, 30.0, false);
    assert_eq!(
        seq.transform[30],
        "translate(calc(50px - 50%), calc(-55px - 50%)) rotate(21.85809404117012deg) scale(1.8)"
    );
    assert_eq!(
        seq.transform[60],
        "translate(calc(100px - 50%), calc(-50px - 50%)) rotate(-5.451294156132764deg) scale(0.44999999999999996)"
    );
}

// P7/P15: the zero domain (arc_height 0, zero distances) — atan2(0, 0)
// is 0, so the lerp chain never moves: EVERY iteration keeps rotate(0deg).
#[test]
fn unit_zero_domain_rotation_zero() {
    let seq = run_create_arc_animation_sequence(0.0, 0.0, 0.0, true);
    for t in &seq.transform {
        assert!(t.contains("rotate(0deg)"), "got {t}");
        assert!(t.starts_with("translate(calc(0px - 50%), calc(0px - 50%))"));
    }
}

// CHAIN-WITNESS (the DONE-neighbour seam): the port DIRECT-CALLs the
// already-ported Q0854 canon `ease_in_out_quad` — recompute the witness
// rows through the canon and compare against the produced strings.
#[test]
fn unit_chain_witness_ease_direct_call() {
    let seq = run_create_arc_animation_sequence(100.0, -50.0, 30.0, true);
    for i in [6usize, 30, 60] {
        let progress = i as f64 / 60.0;
        let eased = ease_in_out_quad(progress);
        let opacity = if progress < 0.3 {
            0.3 + (progress / 0.3) * 0.6
        } else if progress < 0.98 {
            0.9 + ((progress - 0.3) / 0.6) * 0.1
        } else {
            1.0 - ((progress - 0.9) / 0.1) * 1.0
        };
        let scale = if progress < 0.5 {
            0.5 + (progress / 0.5) * 1.3
        } else {
            1.8 - ((progress - 0.5) / 0.5) * (1.8 - 0.45)
        };
        let square = (2.0 * eased - 1.0) * (2.0 * eased - 1.0);
        let y = -50.0 * eased + 1.0 * 30.0 * (1.0 - square);
        assert_eq!(seq.offset[i], progress);
        assert_eq!(seq.opacity[i], opacity);
        assert!(
            seq.transform[i].contains(&format!("calc({y}px - 50%)")),
            "row {i}: {}",
            seq.transform[i]
        );
        assert!(seq.transform[i].contains(&format!("scale({scale})")));
    }
}

// P3/P4 boundary: the strict `<` legs — 17/60 still the fade-in leg,
// 18/60 exactly 0.3 rides the SECOND leg; 58/60 the second, 59/60 the
// third (the >1 quirk lives in the second leg, the dust in the third).
#[test]
fn unit_branch_boundaries_strict_less() {
    let seq = run_create_arc_animation_sequence(100.0, -50.0, 30.0, true);
    assert_eq!(seq.opacity[17], 0.3 + (17.0 / 60.0 / 0.3) * 0.6);
    assert_eq!(seq.opacity[18], 0.9);
    assert_eq!(seq.opacity[58], 1.011111111111111);
    assert_eq!(seq.opacity[59], 1.0 - ((59.0 / 60.0 - 0.9) / 0.1) * 1.0);
}

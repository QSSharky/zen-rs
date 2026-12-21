// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 3 tests — the geometry domain adapter
// (src/host/geometry_facts.rs): the rects/heights read tables.
// The adapter SERVES recorded oracle facts as the seams the ports
// take (the shapes VERIFIED at the call sites — the INTEGRATION-6
// lesson); these tests witness the wiring END-TO-END: adapter ->
// DONE port -> recorded/expected observable. The f64 domain is
// the FLOAT-DUST territory (the tests pin the RUST values — the
// layer-4 oracle comparison is the authority).

use rewritten_rust::host::geometry_facts::GeometryFacts;
use rewritten_rust::zen::folders::calculate_height_shift;
use rewritten_rust::zen::library::begin_tab_landing;

// --- A. THE FACT TABLES ------------------------------------------------------

#[test]
fn unit_bounding_rects_table() {
    // The FULL form: the recorded DOMRect 4-tuple (LEFT, TOP,
    // WIDTH, HEIGHT) + the MISS domain (the zero rect — the
    // RECORDED default) + the re-record REPLACES.
    let mut facts = GeometryFacts::new();
    facts.record_bounding_rect(42, 1.0, 2.0, 30.0, 40.0);
    assert_eq!(
        facts.bounding_rect_seam()(42),
        (1.0, 2.0, 30.0, 40.0),
        "the recorded rect rides as-given"
    );
    assert_eq!(
        facts.bounding_rect_seam()(99),
        (0.0, 0.0, 0.0, 0.0),
        "the MISS -> the zero rect (RECORDED)"
    );
    facts.record_bounding_rect(42, 5.0, 6.0, 7.0, 8.0);
    assert_eq!(
        facts.bounding_rect_seam()(42),
        (5.0, 6.0, 7.0, 8.0),
        "the re-record REPLACES"
    );
}

#[test]
fn unit_bounding_rect_pair_extraction() {
    // The PAIR form: the (WIDTH, HEIGHT) extraction from the
    // recorded 4-tuple (the indices 2/3 — the port-doc order) +
    // the MISS domain ((0.0, 0.0) — the guard falsifies).
    let mut facts = GeometryFacts::new();
    facts.record_bounding_rect(42, 1.0, 2.0, 30.0, 40.0);
    assert_eq!(
        facts.bounding_rect_pair_seam()(42),
        (30.0, 40.0),
        "the (WIDTH, HEIGHT) extraction"
    );
    assert_eq!(
        facts.bounding_rect_pair_seam()(99),
        (0.0, 0.0),
        "the MISS -> (0.0, 0.0) (RECORDED)"
    );
}

#[test]
fn unit_bounding_rect_option_form() {
    // The OPTION form: the recorded Some + the MISS None (the
    // null-element leg — the show_highlight probe S3 semantics).
    let mut facts = GeometryFacts::new();
    facts.record_bounding_rect(42, 1.0, 2.0, 30.0, 40.0);
    assert_eq!(
        facts.bounding_rect_option_seam()(42),
        Some((1.0, 2.0, 30.0, 40.0)),
        "the recorded rect"
    );
    assert_eq!(
        facts.bounding_rect_option_seam()(99),
        None,
        "the MISS -> None (RECORDED)"
    );
}

#[test]
fn unit_bounds_heights_table() {
    // The HEIGHT form: the recorded height + the MISS 0.0.
    let mut facts = GeometryFacts::new();
    facts.record_bounds_height(11, 100.0);
    assert_eq!(facts.bounds_height_seam()(11), 100.0, "the recorded height");
    assert_eq!(
        facts.bounds_height_seam()(22),
        0.0,
        "the MISS -> 0.0 (RECORDED)"
    );
}

#[test]
fn unit_bounds_rects_b226_table() {
    // The FULL B226 form: the recorded quadruple (TOP, LEFT,
    // WIDTH, HEIGHT) — the order DIFFERS from the bounding-rect
    // full form (the port-doc domains) + the MISS zero.
    let mut facts = GeometryFacts::new();
    facts.record_bounds_rect(11, 1.0, 2.0, 30.0, 40.0);
    assert_eq!(
        facts.bounds_rect_seam()(11),
        (1.0, 2.0, 30.0, 40.0),
        "the recorded B226 quadruple"
    );
    assert_eq!(
        facts.bounds_rect_seam()(22),
        (0.0, 0.0, 0.0, 0.0),
        "the MISS -> the zero quadruple (RECORDED)"
    );
}

#[test]
fn unit_bounds_this_pair_table() {
    // The AMBIENT pair form: the recorded (TOP, BOTTOM) + the
    // MISS (0.0, 0.0).
    let mut facts = GeometryFacts::new();
    assert_eq!(
        facts.bounds_this_pair_seam()(),
        (0.0, 0.0),
        "the MISS -> (0.0, 0.0)"
    );
    facts.record_bounds_this_pair(5.0, 60.0);
    assert_eq!(
        facts.bounds_this_pair_seam()(),
        (5.0, 60.0),
        "the recorded ambient pair"
    );
}

// --- B. THE END-TO-END COMPOSITIONS --------------------------------------------

#[test]
fn begin_tab_landing_end_to_end() {
    // The END-TO-END composition (library/sections/spaces.rs:335 —
    // begin_tab_landing, Q1745 DONE): the leg ORDER (landing
    // write + refresh FIRST, then the copy read + the connected
    // guard + the rect pair) + the (WIDTH, HEIGHT) truthiness
    // guard (ZERO falsy -> None; the NaN self-comparison carries
    // the NaN falsiness — probe P1 corners) + the copy short-
    // circuit (the rect NEVER read — the `?` propagation).
    let mut facts = GeometryFacts::new();
    facts.record_bounding_rect(42, 0.0, 0.0, 10.0, 20.0);
    let order = std::cell::RefCell::new(Vec::new());
    let result = begin_tab_landing(
        7,
        |flag| order.borrow_mut().push(format!("landing={flag}")),
        || order.borrow_mut().push("refresh".to_owned()),
        |tab| {
            order.borrow_mut().push(format!("copy={tab}"));
            Some(42)
        },
        |copy| {
            order.borrow_mut().push(format!("connected={copy}"));
            true
        },
        |copy| {
            order.borrow_mut().push(format!("rect={copy}"));
            facts.bounding_rect_pair_seam()(copy)
        },
    );
    assert_eq!(result, Some(42), "the non-zero pair -> Some(copy)");
    assert_eq!(
        *order.borrow(),
        vec![
            "landing=true".to_owned(),
            "refresh".to_owned(),
            "copy=7".to_owned(),
            "connected=42".to_owned(),
            "rect=42".to_owned(),
        ],
        "the leg ORDER (the flag + refresh FIRST)"
    );

    // LEG 2 — the ZERO width falsifies -> None.
    facts.record_bounding_rect(42, 0.0, 0.0, 0.0, 20.0);
    let result2 = begin_tab_landing(
        7,
        |_| {},
        || {},
        |_| Some(42),
        |_| true,
        facts.bounding_rect_pair_seam(),
    );
    assert_eq!(result2, None, "the ZERO width -> falsy -> None");

    // LEG 3 — the NaN width: the self-comparison carries the
    // NaN falsiness -> None.
    facts.record_bounding_rect(42, 0.0, 0.0, f64::NAN, 20.0);
    let result3 = begin_tab_landing(
        7,
        |_| {},
        || {},
        |_| Some(42),
        |_| true,
        facts.bounding_rect_pair_seam(),
    );
    assert_eq!(result3, None, "the NaN width -> falsy -> None");

    // LEG 4 — the copy short-circuit: the rect NEVER read.
    let rect_reads = std::cell::RefCell::new(0);
    let result4 = begin_tab_landing(
        7,
        |_| {},
        || {},
        |_| None,
        |_| true,
        |copy| {
            *rect_reads.borrow_mut() += 1;
            facts.bounding_rect_pair_seam()(copy)
        },
    );
    assert_eq!(result4, None, "the null copy -> None");
    assert_eq!(
        *rect_reads.borrow(),
        0,
        "the rect NEVER read (short-circuit)"
    );
}

#[test]
fn calculate_height_shift_end_to_end() {
    // The END-TO-END composition (folders/folders_ops.rs:663 —
    // calculate_height_shift, Q1179 DONE): the INVERTED QUIRK
    // (non-empty selection -> 0.0, ZERO reads) + the height
    // accumulation + the separator subtraction (the SAME seam
    // called on the separator handle).
    let mut facts = GeometryFacts::new();
    facts.record_bounds_height(11, 100.0);

    // LEG 1 — the inverted quirk: non-empty selection -> 0.0,
    // ZERO reads.
    let reads = std::cell::RefCell::new(0);
    let shift = {
        let seam = facts.bounds_height_seam();
        calculate_height_shift(
            11,
            &[5],
            |handle| {
                *reads.borrow_mut() += 1;
                seam(handle)
            },
            |_| None,
        )
    };
    assert_eq!(shift, 0.0, "the inverted quirk -> 0.0");
    assert_eq!(*reads.borrow(), 0, "ZERO reads on the non-empty selection");

    // LEG 2 — the empty selection, no separator -> the container
    // height only.
    let shift2 = calculate_height_shift(11, &[], facts.bounds_height_seam(), |_| None);
    assert_eq!(shift2, 100.0, "the container height only");

    // LEG 3 — the separator present -> the height minus the
    // separator height (the SAME seam, the second handle).
    facts.record_bounds_height(22, 30.0);
    let shift3 = calculate_height_shift(11, &[], facts.bounds_height_seam(), |_| Some(22));
    assert_eq!(shift3, 70.0, "100.0 - 30.0 (the separator leg)");
}

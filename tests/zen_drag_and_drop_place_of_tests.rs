// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::drag_and_drop::{place_of, DraggedElement};

/// Build the injected element carrier with distinct screen coordinates.
fn element(screen_x: i32, screen_y: i32) -> DraggedElement {
    DraggedElement { screen_x, screen_y }
}

/// Independent reference model: the place string as explicit concatenation
/// of the two stringified members around the comma. Distinct code path from
/// the unit.
fn reference_place(screen_x: i32, screen_y: i32) -> String {
    let mut out = String::new();
    out.push_str(&screen_x.to_string());
    out.push(',');
    out.push_str(&screen_y.to_string());
    out
}

#[test]
fn unit_interpolates_the_two_members() {
    // Observed contract (`ZenDragAndDrop.js:1192-1194`): the template
    // yields `screenX,screenY` — the place key of the element.
    assert_eq!(place_of(&element(100, 200)), "100,200");
}

#[test]
fn edge_extreme_coordinates() {
    // The `i32` extremes and neighbours stringify exactly — no separators,
    // no exponent, negatives keep the sign.
    assert_eq!(
        place_of(&element(i32::MIN, i32::MAX)),
        "-2147483648,2147483647"
    );
    assert_eq!(
        place_of(&element(i32::MAX, i32::MIN)),
        "2147483647,-2147483648"
    );
    assert_eq!(place_of(&element(0, 0)), "0,0");
    assert_eq!(place_of(&element(-1, 1)), "-1,1");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Grid over coordinate pairs (including the extremes): the output
    // equals the reference concatenation in every cell.
    for (x, y) in [
        (0, 0),
        (1, 2),
        (-1, -2),
        (12345, -67890),
        (i32::MIN, i32::MAX),
        (i32::MAX, i32::MIN),
    ] {
        assert_eq!(
            place_of(&element(x, y)),
            reference_place(x, y),
            "x={x} y={y}"
        );
    }
}

#[test]
fn separator_and_order_pin() {
    // The comma separator and the member order (`screenX` first, `screenY`
    // second) are pinned by an asymmetric input and the output's shape.
    let out = place_of(&element(1, 2));
    assert_eq!(out, "1,2");
    assert_eq!(out.chars().nth(1), Some(','));
    assert_eq!(out.chars().count(), 3);
}

#[test]
fn purity_repeated_calls_are_stable() {
    // No hidden state: repeated calls over the same carrier agree; the
    // carrier is `Copy` and survives the call untouched.
    let carrier = element(42, -42);
    for _ in 0..3 {
        assert_eq!(place_of(&carrier), "42,-42");
    }
    assert_eq!(carrier.screen_x, 42);
    assert_eq!(carrier.screen_y, -42);
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — the unit has no string input: both members are `i32`
    // (payloads not representable — pinned by the type). The output's
    // character set is digits, the `-` sign, and the comma — nothing else
    // can reach it. No DOM, no command execution, no panic.
    for payload in ["<script>alert(1)</script>", "javascript:", "; rm -rf /"] {
        let _ = payload; // labeled; the type domain pins the surface away.
        let out = place_of(&element(i32::MIN, i32::MAX));
        assert!(
            out.chars()
                .all(|c| c.is_ascii_digit() || c == '-' || c == ','),
            "payload={payload:?}"
        );
        assert_eq!(out, "-2147483648,2147483647", "payload={payload:?}");
    }
}

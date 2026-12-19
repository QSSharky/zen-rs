// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get_color_harmony_type` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1019` (Q2432 — size 45):
// the color-harmony picker (inner fn of calculateCompliments — the
// static table + the captured useHarmony/action params). Citation:
// ZenGradientGenerator.mjs:1019 — the queue row Q2432 (own line,
// exact, no range). Pins from probe b393_probe.js P1-P14 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{get_color_harmony_type, ColorHarmony};

fn harmony(harmony_type: &'static str, angles: &'static [i32]) -> ColorHarmony {
    ColorHarmony {
        harmony_type,
        angles,
    }
}

// P1 — gate 1 update: the selected harmony rides back.
#[test]
fn unit_gate1_update_selected() {
    let result = get_color_harmony_type(0, 3, "triadic", "update");
    assert_eq!(result, Some(harmony("triadic", &[120, 240])));
}

// P2/P3 — gate 1 add: the target = selected.angles.len() + 1 (the
// find-first-match order: complementary -> the FIRST 2-angle entry;
// triadic -> target 3 -> NO match).
#[test]
fn unit_gate1_add_targets() {
    let found = get_color_harmony_type(0, 1, "complementary", "add");
    assert_eq!(found, Some(harmony("splitComplementary", &[150, 210])));
    let missing = get_color_harmony_type(0, 3, "triadic", "add");
    assert_eq!(missing, None);
}

// P4/P5/P6 — the three remove legs: with dots (target 0 -> floating);
// without dots (the :1031 fresh literal); floating selected (the -1
// leg -> NO match).
#[test]
fn unit_gate1_remove_legs() {
    let with_dots = get_color_harmony_type(0, 5, "complementary", "remove");
    assert_eq!(with_dots, Some(harmony("floating", &[])));
    let no_dots = get_color_harmony_type(0, 0, "complementary", "remove");
    assert_eq!(no_dots, Some(harmony("floating", &[])));
    let minus_one = get_color_harmony_type(0, 5, "floating", "remove");
    assert_eq!(minus_one, None);
}

// P7 — selected MISSING (unknown useHarmony) + update -> FALLS
// THROUGH to gate 2 (the find len+1 === num_dots).
#[test]
fn behavioral_fallthrough_unknown_harmony() {
    let result = get_color_harmony_type(3, 3, "no-such-harmony", "update");
    assert_eq!(result, Some(harmony("splitComplementary", &[150, 210])));
}

// P8/P9 — gate 2 update + add: the IDENTICAL arms (the same find —
// the identical-arm quirk kept as in the original).
#[test]
fn behavioral_gate2_update_add_identical() {
    let updated = get_color_harmony_type(3, 3, "", "update");
    assert_eq!(updated, Some(harmony("splitComplementary", &[150, 210])));
    let added = get_color_harmony_type(3, 3, "", "add");
    assert_eq!(added, Some(harmony("splitComplementary", &[150, 210])));
}

// P10/P11 — gate 2 remove: the find-first-match order (num_dots 2 ->
// the FIRST 2-angle entry — NOT analogous — the DEAD-LEG quirk: the
// analogous reassignment never fires; num_dots 1 -> complementary).
#[test]
fn behavioral_gate2_remove_analogous_dead() {
    let two = get_color_harmony_type(2, 2, "", "remove");
    assert_eq!(two, Some(harmony("splitComplementary", &[150, 210])));
    let one = get_color_harmony_type(1, 1, "", "remove");
    assert_eq!(one, Some(harmony("complementary", &[180])));
}

// P12 — the CRASH-LEG fold: the find no-match remove leg (JS
// harmony.type THROWS TypeError; the A1 B386 precedent — the port
// answers None).
#[test]
fn edge_crash_leg_fold() {
    let result = get_color_harmony_type(5, 5, "", "remove");
    assert_eq!(result, None);
}

// P13 — the unknown action (gate 2) -> the :1062 null leg.
#[test]
fn edge_unknown_action_null() {
    let result = get_color_harmony_type(2, 2, "", "bogus");
    assert_eq!(result, None);
}

// Purity: no hidden state and no mutation — repeated calls on the
// same input agree.
#[test]
fn purity_repeated_calls_stable() {
    let first = get_color_harmony_type(3, 3, "triadic", "update");
    for _ in 0..1000 {
        assert_eq!(get_color_harmony_type(3, 3, "triadic", "update"), first);
    }
}

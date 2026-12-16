// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getPrimaryColor` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2384` (Q2502): first truthy
// `isPrimary` → its `.c`; empty → `undefined`; otherwise the MIDDLE entry
// `colors[Math.floor(colors.length / 2)]` → its `.c`. Probe pins: middle
// indices len 1→0, 2→1, 3→1, 4→2, 5→2; primary WINS over middle; string
// and array `.c` both pass through. SEAM: `Option<&GradientColorValue>`
// (None ≡ undefined; borrow, no clone). Expected values pinned by local
// Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::{get_primary_color, GradientColor, GradientColorValue};

fn entry(c: GradientColorValue, is_primary: bool) -> GradientColor {
    GradientColor {
        c,
        is_primary,
        is_custom: false,
        algorithm: String::new(),
        lightness: 50.0,
    }
}

fn css(s: &str) -> GradientColorValue {
    GradientColorValue::Css(s.to_string())
}

#[test]
fn unit_primary_found() {
    // Probe: [C("a"), C("b", true), C("c")] → "b" (the primary's .c).
    let colors = vec![
        entry(css("a"), false),
        entry(css("b"), true),
        entry(css("c"), false),
    ];
    assert_eq!(get_primary_color(&colors), Some(&css("b")));
    // Probe: array .c passes through: [C([1,2,3], true)] → [1,2,3].
    let rgb_primary = vec![entry(GradientColorValue::Rgb([1.0, 2.0, 3.0]), true)];
    assert_eq!(
        get_primary_color(&rgb_primary),
        Some(&GradientColorValue::Rgb([1.0, 2.0, 3.0]))
    );
}

#[test]
fn empty_returns_none() {
    // Probe: getPrimaryColor([]) → undefined (the `length === 0` branch).
    assert_eq!(get_primary_color(&[]), None);
}

#[test]
fn middle_index_floor() {
    // Probe middle indices: Math.floor(len / 2) — len 1→0, 2→1, 3→1,
    // 4→2, 5→2 (no primary anywhere).
    let len1 = vec![entry(css("a"), false)];
    assert_eq!(get_primary_color(&len1), Some(&css("a")));
    let len2 = vec![entry(css("a"), false), entry(css("b"), false)];
    assert_eq!(get_primary_color(&len2), Some(&css("b")));
    let len3 = vec![
        entry(css("a"), false),
        entry(css("b"), false),
        entry(css("c"), false),
    ];
    assert_eq!(get_primary_color(&len3), Some(&css("b")));
    let len4 = vec![
        entry(css("a"), false),
        entry(css("b"), false),
        entry(css("c"), false),
        entry(css("d"), false),
    ];
    assert_eq!(get_primary_color(&len4), Some(&css("c")));
    let len5 = vec![
        entry(css("a"), false),
        entry(css("b"), false),
        entry(css("c"), false),
        entry(css("d"), false),
        entry(css("e"), false),
    ];
    assert_eq!(get_primary_color(&len5), Some(&css("c")));
}

#[test]
fn primary_wins_over_middle() {
    // Probe: [C("a", true), C("b"), C("c")] → "a" — find returns the
    // FIRST truthy isPrimary regardless of the middle index.
    let colors = vec![
        entry(css("a"), true),
        entry(css("b"), false),
        entry(css("c"), false),
    ];
    assert_eq!(get_primary_color(&colors), Some(&css("a")));
    // Primary at the END wins over the middle too.
    let tail = vec![
        entry(css("a"), false),
        entry(css("b"), false),
        entry(css("c"), true),
    ];
    assert_eq!(get_primary_color(&tail), Some(&css("c")));
}

#[test]
fn first_primary_of_many() {
    // `find` semantics: the FIRST truthy isPrimary wins (later primaries
    // ignored).
    let colors = vec![
        entry(css("a"), false),
        entry(css("first"), true),
        entry(css("second"), true),
    ];
    assert_eq!(get_primary_color(&colors), Some(&css("first")));
}

#[test]
fn borrow_points_into_input() {
    // The seam BORROWS (no clone): the returned reference addresses the
    // input slice element.
    let colors = vec![entry(css("a"), false), entry(css("b"), false)];
    let got = get_primary_color(&colors);
    let addr_in = &colors[1].c as *const GradientColorValue as usize;
    let addr_out = got.expect("middle entry") as *const GradientColorValue as usize;
    assert_eq!(addr_in, addr_out);
}

#[test]
fn purity_determinism() {
    let colors = vec![
        entry(css("a"), false),
        entry(css("b"), true),
        entry(css("c"), false),
    ];
    for _ in 0..3 {
        assert_eq!(get_primary_color(&colors), Some(&css("b")));
        assert_eq!(get_primary_color(&[]), None);
    }
}

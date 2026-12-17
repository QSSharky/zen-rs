// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #searchPopupOptions()` —
// `src/zen/folders/ZenFolders.mjs:994` (Q1155 — size 14): the
// popup placement getter (position/x/y literals, the min(.,6)×48
// size, y = size / -2). Pins from probe b151_probe.js P1–P3
// (Node v24 host-language reimplementation; NOT original-code
// runs). Citation: ZenFolders.mjs:994 — the queue row Q1155
// (exact line, no ranges).
use rewritten_rust::zen::folders::{search_popup_options, SearchPopupOptions};

/// Independent reference — a different shape (explicit branches).
fn reference(is_right_side: bool, children: u64) -> SearchPopupOptions {
    let mut position = String::new();
    let mut x = 0;
    if is_right_side {
        position = "topleft topright".to_string();
        x = -10;
    } else {
        position = "topright topleft".to_string();
        x = 10;
    }
    let capped = if children < 6 { children } else { 6 };
    let size = capped * 48;
    SearchPopupOptions {
        position,
        x,
        y: size as i64 / -2,
    }
}

fn run(is_right_side: bool, children: u64) -> SearchPopupOptions {
    search_popup_options(is_right_side, move || children)
}

#[test]
fn unit_right_side_literal_trio() {
    // P1: the right side — the VERBATIM position literal, x -10;
    // 3 children → 3×48=144 → y -72.
    let got = run(true, 3);
    assert_eq!(
        got,
        SearchPopupOptions {
            position: "topleft topright".to_string(),
            x: -10,
            y: -72,
        }
    );
}

#[test]
fn unit_left_side_literal_trio() {
    // P2: the left side — «topright topleft», x +10; 10 children
    // → min(10,6)=6 → 288 → y -144.
    let got = run(false, 10);
    assert_eq!(
        got,
        SearchPopupOptions {
            position: "topright topleft".to_string(),
            x: 10,
            y: -144,
        }
    );
}

#[test]
fn unit_zero_children_y_zero() {
    // P3: 0 children → size 0 → y 0 (the JS -0 note: the i64
    // domain gives 0; the position/x literals hold).
    let got = run(false, 0);
    assert_eq!(got.y, 0);
    assert_eq!(got.x, 10);
    assert_eq!(got.position, "topright topleft");
}

#[test]
fn unit_min_clamps_at_six() {
    // The Math.min bound is INCLUSIVE: 6 children → 288 → y
    // -144; 7+ children CLAMP to the same value (the cap is the
    // pin).
    assert_eq!(run(true, 6).y, -144);
    assert_eq!(run(true, 7).y, -144);
    assert_eq!(run(true, 100).y, -144);
    assert_eq!(run(true, 5).y, -120);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (side × children 0..8 + extremes) against the
    // independent reference.
    for is_right_side in [false, true] {
        for children in [0, 1, 2, 3, 4, 5, 6, 7, 8, 100, u64::MAX] {
            assert_eq!(
                run(is_right_side, children),
                reference(is_right_side, children),
                "side={is_right_side} children={children}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let want = reference(true, 4);
    for i in 0..1000 {
        assert_eq!(run(true, 4), want, "i={i}");
    }
}

#[test]
fn unit_x_literals_verbatim() {
    // The x offsets are the VERBATIM literals (-10 / +10) — the
    // sign FLIPS with the side.
    assert_eq!(run(true, 1).x, -10);
    assert_eq!(run(false, 1).x, 10);
}

#[test]
fn security_opaque_handles_verbatim() {
    // The children count is OPAQUE host data — u64::MAX clamps
    // through the min (no overflow: 6×48=288 max, the cap
    // protects the arithmetic).
    let got = run(true, u64::MAX);
    assert_eq!(got.y, -144);
    assert_eq!(got.x, -10);
}

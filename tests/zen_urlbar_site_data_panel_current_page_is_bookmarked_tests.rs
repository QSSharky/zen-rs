// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get #currentPageIsBookmarked()` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:369` (Q3062 — the
// bookmarked-getter half of the B214 state-judgment pair). The name is
// UNIQUE on the original side — the name-match confirms the row. The
// sibling `#setAddonsOverflow` (Q3061, :360) is covered by
// zen_urlbar_site_data_panel_set_addons_overflow_tests.rs.
// Citations: ZenSiteDataPanel.sys.mjs:369 — the queue row Q3062
// (own line, exact, no range). Pins from probe b214_probe.js P2
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 5 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::current_page_is_bookmarked;

// B1: star есть + starred -> Some(true) (:372).
#[test]
fn b1_starred_true() {
    assert_eq!(current_page_is_bookmarked(true, true), Some(true));
}

// B2: star есть + НЕ starred -> Some(false).
#[test]
fn b2_not_starred_false() {
    assert_eq!(current_page_is_bookmarked(true, false), Some(false));
}

// B3: star ОТСУТСТВУЕТ -> None (chaining short-circuit -> undefined) —
// НЕ Some(false)! Независимо от второго факта.
#[test]
fn b3_absent_star_none() {
    assert_eq!(current_page_is_bookmarked(false, true), None);
    assert_eq!(current_page_is_bookmarked(false, false), None);
}

// B4: None НЕ ОТЛИЧАЕТСЯ от Some(false) — порт различает домены
// (undefined-короткое замыкание против hasAttribute-результата).
#[test]
fn b4_none_distinct_from_some_false() {
    let absent = current_page_is_bookmarked(false, false);
    let present = current_page_is_bookmarked(true, false);
    assert!(absent.is_none());
    assert!(present.is_some());
    assert_ne!(absent, present);
}

// B5: PURE — один и тот же вход дважды -> идентичные исходы.
#[test]
fn b5_pure_same_input_same_result() {
    assert_eq!(
        current_page_is_bookmarked(true, true),
        current_page_is_bookmarked(true, true)
    );
}

// B6: независимость входов — три разных входа, три разных исхода.
#[test]
fn b6_independence_of_inputs() {
    let outcomes = [
        current_page_is_bookmarked(true, true),
        current_page_is_bookmarked(true, false),
        current_page_is_bookmarked(false, true),
    ];
    assert_eq!(outcomes, [Some(true), Some(false), None]);
}

// B7: полная таблица 2x2 (все 4 комбинации).
#[test]
fn b7_full_2x2_table() {
    assert_eq!(current_page_is_bookmarked(true, true), Some(true));
    assert_eq!(current_page_is_bookmarked(true, false), Some(false));
    assert_eq!(current_page_is_bookmarked(false, true), None);
    assert_eq!(current_page_is_bookmarked(false, false), None);
}

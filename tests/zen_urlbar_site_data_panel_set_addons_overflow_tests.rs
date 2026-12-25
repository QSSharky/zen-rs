// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setAddonsOverflow()` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:360` (Q3061 — the
// overflow-flag half of the B214 state-judgment pair; the name is
// UNIQUE on the original side — the name-match confirms the row).
// The sibling `get #currentPageIsBookmarked` (Q3062, :369) is covered
// by zen_urlbar_site_data_panel_current_page_is_bookmarked_tests.rs.
// Citations: ZenSiteDataPanel.sys.mjs:360 — the queue row Q3061
// (own line, exact, no range). Pins from probe b214_probe.js P1
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 8 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::set_addons_overflow;

// O1: height 500 > 420 -> ONLY the set leg (:363).
#[test]
fn o1_over_threshold_sets_only() {
    let mut set = 0;
    let mut remove = 0;
    set_addons_overflow(500.0, || set += 1, || remove += 1);
    assert_eq!((set, remove), (1, 0));
}

// O2: height 100 < 420 -> ONLY the remove leg (:365).
#[test]
fn o2_under_threshold_removes_only() {
    let mut set = 0;
    let mut remove = 0;
    set_addons_overflow(100.0, || set += 1, || remove += 1);
    assert_eq!((set, remove), (0, 1));
}

// O3: ГРАНИЦА — height ровно 420 -> REMOVE (strict > : 420 не больше 420).
#[test]
fn o3_boundary_420_removes() {
    let mut set = 0;
    let mut remove = 0;
    set_addons_overflow(420.0, || set += 1, || remove += 1);
    assert_eq!((set, remove), (0, 1));
}

// O4: XOR-инвариант — РОВНО ОДИН флаг во всём диапазоне
// (0/1/419/420/421/1000 — эксклюзивность if/else).
// (Cell — обе замыкания одновременно мута-борроу ОДИН счётчик; b212/b213 уроки.)
#[test]
fn o4_exactly_one_leg_across_range() {
    for h in [0.0, 1.0, 419.0, 420.0, 421.0, 1000.0] {
        let legs = std::cell::Cell::new(0);
        set_addons_overflow(h, || legs.set(legs.get() + 1), || legs.set(legs.get() + 1));
        assert_eq!(legs.get(), 1, "height {}", h);
    }
}

// O5: PURE — один и тот же вход дважды -> идентичные исходы.
// (Раздельные счётчики — два мута-борроу разных переменных.)
#[test]
fn o5_pure_same_input_same_result() {
    let mut s1 = 0;
    let mut r1 = 0;
    let mut s2 = 0;
    let mut r2 = 0;
    set_addons_overflow(500.0, || s1 += 1, || r1 += 1);
    set_addons_overflow(500.0, || s2 += 1, || r2 += 1);
    assert_eq!((s1, r1), (s2, r2));
    assert_eq!((s1, r1), (1, 0));
}

// O6: нулевая высота -> remove.
#[test]
fn o6_zero_height_removes() {
    let mut set = 0;
    let mut remove = 0;
    set_addons_overflow(0.0, || set += 1, || remove += 1);
    assert_eq!((set, remove), (0, 1));
}

// O7: near-threshold 420.5 -> set (strict > на дробных значениях).
#[test]
fn o7_fractional_over_threshold_sets() {
    let mut set = 0;
    let mut remove = 0;
    set_addons_overflow(420.5, || set += 1, || remove += 1);
    assert_eq!((set, remove), (1, 0));
}

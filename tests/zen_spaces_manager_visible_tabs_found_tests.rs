// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `visibleTabsFound()` — the const
// arrow inside `updateShouldHideSeparator` —
// `src/zen/spaces/ZenSpaceManager.mjs:3032` (Q2760 — the
// scan-pair half of B223; the sibling
// `flushSessionRestoreFragments()` (Q2661, :579) is covered by
// zen_spaces_manager_flush_session_restore_fragments_tests.rs).
// Citation: ZenSpaceManager.mjs:3032 — the queue row Q2760 (own
// line, exact, no range). Pins from probe b223_probe.js P2 (Node
// host-language reimplementation; NOT original-code runs).
// Complexity 17 ≤ 20 — the floor-7 test set (the GOAL §3 rule);
// V1-V10 pins fold into 8 tests.
use rewritten_rust::zen::spaces::visible_tabs_found;
use std::cell::{Cell, RefCell};

// V1: пустой список -> false; леги НЕ вызваны.
#[test]
fn v1_empty_children_false() {
    let ha = Cell::new(0u32);
    let ic = Cell::new(0u32);
    let r = visible_tabs_found(
        &[],
        |_, _| {
            ha.set(ha.get() + 1);
            false
        },
        |_| {
            ic.set(ic.get() + 1);
            false
        },
    );
    assert!(!r);
    assert_eq!(ha.get(), 0);
    assert_eq!(ic.get(), 0);
}

// V2: ОДИН видимый ребёнок -> false (порог > 1 VERBATIM: count=1
// НЕ срабатывает, :3041).
#[test]
fn v2_single_visible_below_threshold() {
    let r = visible_tabs_found(&[1], |_, _| false, |_| false);
    assert!(!r);
}

// V3: ДВА видимых -> true на втором; ТРЕТИЙ ребёнок НЕ прочитан
// (early return, :3043): has_attribute x4 (2 на ребёнка),
// is_closing x2.
#[test]
fn v3_two_visible_early_return() {
    let ha = Cell::new(0u32);
    let ic = Cell::new(0u32);
    let r = visible_tabs_found(
        &[1, 2, 3],
        |_, _| {
            ha.set(ha.get() + 1);
            false
        },
        |_| {
            ic.set(ic.get() + 1);
            false
        },
    );
    assert!(r);
    assert_eq!(ha.get(), 4);
    assert_eq!(ic.get(), 2);
}

// V4 (+V7 short-circuit-порядок): hidden TRUE -> closing И
// zen-empty-tab НЕ читаются для этого ребёнка (:3036 stop):
// has_attribute a:1 + b:2 = 3; is_closing: 1 (только b).
#[test]
fn v4_hidden_short_circuits() {
    let ha = Cell::new(0u32);
    let ic = Cell::new(0u32);
    let r = visible_tabs_found(
        &[1, 2],
        |c, n| {
            ha.set(ha.get() + 1);
            c == 1 && n == "hidden"
        },
        |_| {
            ic.set(ic.get() + 1);
            false
        },
    );
    assert!(!r);
    assert_eq!(ha.get(), 3);
    assert_eq!(ic.get(), 1);
}

// V5: closing TRUE -> zen-empty-tab НЕ читается (:3037 stop):
// closing-ребёнок читает только hidden; оба ребёнка — closing-read.
#[test]
fn v5_closing_short_circuits() {
    let ha = Cell::new(0u32);
    let ic = Cell::new(0u32);
    let r = visible_tabs_found(
        &[1, 2],
        |_, _| {
            ha.set(ha.get() + 1);
            false
        },
        |c| {
            ic.set(ic.get() + 1);
            c == 1
        },
    );
    assert!(!r);
    assert_eq!(ha.get(), 3);
    assert_eq!(ic.get(), 2);
}

// V6: zen-empty-tab TRUE -> count НЕ инкрементируется (:3038):
// полный конъюнкт (2 attr-read) на empty-tab-ребёнке.
#[test]
fn v6_empty_tab_skipped() {
    let ha = Cell::new(0u32);
    let ic = Cell::new(0u32);
    let r = visible_tabs_found(
        &[1, 2],
        |c, n| {
            ha.set(ha.get() + 1);
            n == "zen-empty-tab" && c == 1
        },
        |_| {
            ic.set(ic.get() + 1);
            false
        },
    );
    assert!(!r);
    assert_eq!(ha.get(), 4);
    assert_eq!(ic.get(), 2);
}

// V8: смешанный [vis, hidden, vis, closing] -> true на третьем;
// четвёртый НЕ прочитан: is_closing x2, has_attribute x5.
#[test]
fn v8_mixed_fourth_not_read() {
    let ha = Cell::new(0u32);
    let ic = Cell::new(0u32);
    let r = visible_tabs_found(
        &[1, 2, 3, 4],
        |c, n| {
            ha.set(ha.get() + 1);
            c == 2 && n == "hidden"
        },
        |c| {
            ic.set(ic.get() + 1);
            c == 4
        },
    );
    assert!(r);
    assert_eq!(ic.get(), 2);
    assert_eq!(ha.get(), 5);
}

// V9+V10: PURE — два идентичных прогона (join-discipline) +
// VERBATIM-имена в порядке конъюнкта: hidden ПЕРЕД zen-empty-tab
// на первом видимом ребёнке (:3036/:3038).
#[test]
fn v9_v10_pure_and_name_order() {
    let p1 = RefCell::new(Vec::<String>::new());
    let p2 = RefCell::new(Vec::<String>::new());
    let run = |sink: &RefCell<Vec<String>>| {
        visible_tabs_found(
            &[1, 2],
            |c, n| {
                sink.borrow_mut().push(format!("h{c}{n}"));
                false
            },
            |c| {
                sink.borrow_mut().push(format!("g{c}"));
                false
            },
        );
    };
    run(&p1);
    run(&p2);
    assert_eq!(p1.borrow().join(","), p2.borrow().join(","));
    assert_eq!(
        p1.borrow().join(","),
        "h1hidden,g1,h1zen-empty-tab,h2hidden,g2,h2zen-empty-tab"
    );
    // V10: порядок имён на одном ребёнке.
    let names = RefCell::new(Vec::<String>::new());
    visible_tabs_found(
        &[1],
        |_, n| {
            names.borrow_mut().push(n.to_string());
            false
        },
        |_| false,
    );
    assert_eq!(names.borrow().join(","), "hidden,zen-empty-tab");
}

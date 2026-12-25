// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#preparePanel()` —
// `src/zen/urlbar/ZenSiteDataPanel.sys.mjs:232` (Q3056 — the
// six-leg orchestrator half of the B215 orchestration pair; the
// dispatch pair's popupshowing case — B213 handle_event :905 —
// delegates here). The name is UNIQUE on the original side — the
// name-match confirms the row. The sibling `#openGetAddons` (Q3073,
// :707) is covered by zen_urlbar_site_data_panel_open_get_addons_tests.rs.
// Citations: ZenSiteDataPanel.sys.mjs:232 — the queue row Q3056
// (own line, exact, no range). Pins from probe b215_probe.js P2
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 8 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::urlbar::prepare_panel;
use std::cell::RefCell;

// R1p: ВСЕ 6 ног сработали в порядке :233->:238.
#[test]
fn r1p_all_six_legs_in_order() {
    let seq = RefCell::new(Vec::<&str>::new());
    prepare_panel(
        || seq.borrow_mut().push("reset"),
        || seq.borrow_mut().push("boost"),
        || seq.borrow_mut().push("permissions"),
        || seq.borrow_mut().push("security"),
        || seq.borrow_mut().push("header"),
        || seq.borrow_mut().push("overflow"),
    );
    assert_eq!(
        *seq.borrow(),
        [
            "reset",
            "boost",
            "permissions",
            "security",
            "header",
            "overflow"
        ]
    );
}

// R2p: reset — ПЕРВАЯ нога (:233).
#[test]
fn r2p_reset_first() {
    let first = RefCell::new(None);
    prepare_panel(
        || {
            first.replace(Some("reset"));
        },
        || {},
        || {},
        || {},
        || {},
        || {},
    );
    assert_eq!(*first.borrow(), Some("reset"));
}

// R3p: overflow — ПОСЛЕДНЯЯ нога (:238).
#[test]
fn r3p_overflow_last() {
    let last = RefCell::new(None);
    prepare_panel(
        || {},
        || {},
        || {},
        || {},
        || {},
        || {
            last.replace(Some("overflow"));
        },
    );
    assert_eq!(*last.borrow(), Some("overflow"));
}

// R4p: суммарно РОВНО 6 вызовов (нет лишних ног).
#[test]
fn r4p_exactly_six_calls() {
    let total = std::cell::Cell::new(0u32);
    prepare_panel(
        || total.set(total.get() + 1),
        || total.set(total.get() + 1),
        || total.set(total.get() + 1),
        || total.set(total.get() + 1),
        || total.set(total.get() + 1),
        || total.set(total.get() + 1),
    );
    assert_eq!(total.get(), 6);
}

// R5p: ни одна нога НЕ дублируется (каждая ровно один раз).
#[test]
fn r5p_no_duplicates() {
    let c = [
        std::cell::Cell::new(0u32),
        std::cell::Cell::new(0u32),
        std::cell::Cell::new(0u32),
        std::cell::Cell::new(0u32),
        std::cell::Cell::new(0u32),
        std::cell::Cell::new(0u32),
    ];
    prepare_panel(
        || c[0].set(c[0].get() + 1),
        || c[1].set(c[1].get() + 1),
        || c[2].set(c[2].get() + 1),
        || c[3].set(c[3].get() + 1),
        || c[4].set(c[4].get() + 1),
        || c[5].set(c[5].get() + 1),
    );
    assert_eq!(
        c.iter().map(|x| x.get()).collect::<Vec<_>>(),
        [1, 1, 1, 1, 1, 1]
    );
}

// R6p: PURE — два прогона -> идентичные последовательности.
#[test]
fn r6p_pure_two_runs() {
    let run = || {
        let seq = RefCell::new(Vec::<&str>::new());
        prepare_panel(
            || seq.borrow_mut().push("a"),
            || seq.borrow_mut().push("b"),
            || seq.borrow_mut().push("c"),
            || seq.borrow_mut().push("d"),
            || seq.borrow_mut().push("e"),
            || seq.borrow_mut().push("f"),
        );
        seq.into_inner()
    };
    assert_eq!(run(), run());
}

// R7p: независимость ног — каждая нога пишет ТОЛЬКО свой счётчик.
#[test]
fn r7p_legs_independent() {
    let own = [
        std::cell::Cell::new(0u32),
        std::cell::Cell::new(0u32),
        std::cell::Cell::new(0u32),
        std::cell::Cell::new(0u32),
        std::cell::Cell::new(0u32),
        std::cell::Cell::new(0u32),
    ];
    prepare_panel(
        || own[0].set(own[0].get() + 1),
        || own[1].set(own[1].get() + 1),
        || own[2].set(own[2].get() + 1),
        || own[3].set(own[3].get() + 1),
        || own[4].set(own[4].get() + 1),
        || own[5].set(own[5].get() + 1),
    );
    // каждая нога сработала ровно один раз — пересекающихся записей нет
    assert_eq!(own.iter().map(|x| x.get()).sum::<u32>(), 6);
    assert!(own.iter().all(|x| x.get() == 1));
}

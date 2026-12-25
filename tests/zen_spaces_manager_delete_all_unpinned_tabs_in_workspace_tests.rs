// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#deleteAllUnpinnedTabsInWorkspace()`
// — `src/zen/spaces/ZenSpaceManager.mjs:1750` (Q2713 — the
// tab-ops-pair half of B220; the sibling
// `contextChangeContainerTab` (Q2766, :3253) is covered by
// zen_spaces_manager_context_change_container_tab_tests.rs). The
// name is UNIQUE on the original side — the name-match confirms the
// row. Citations: ZenSpaceManager.mjs:1750 — the queue row Q2713
// (own line, exact, no range). Pins from probe b220_probe.js P1
// (Node host-language reimplementation; NOT original-code runs).
// Complexity 14 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::spaces::delete_all_unpinned_tabs_in_workspace;
use std::cell::Cell;

// D1: guard FALSE -> early return false; remove НЕ вызван
// (:1751-1757 — short-circuit).
#[test]
fn d1_guard_false_early_return() {
    let removes = Cell::new(0u32);
    let r = delete_all_unpinned_tabs_in_workspace(
        &[1, 2],
        |_| false,
        |_| {
            removes.set(removes.get() + 1);
        },
    );
    assert!(!r);
    assert_eq!(removes.get(), 0);
}

// D2: guard TRUE -> return true; remove ОДИН раз с ТЕМЖЕ slices
// (:1759-1762).
#[test]
fn d2_guard_true_returns_true_and_removes() {
    let seen = std::cell::RefCell::new(Vec::<u64>::new());
    let r = delete_all_unpinned_tabs_in_workspace(
        &[1, 2, 3],
        |_| true,
        |t| {
            seen.borrow_mut().extend_from_slice(t);
        },
    );
    assert!(r);
    assert_eq!(*seen.borrow(), vec![1u64, 2, 3]);
}

// D3: warn-шейв получает tabs.length (:1753).
#[test]
fn d3_warn_receives_length() {
    let got = Cell::new(0usize);
    delete_all_unpinned_tabs_in_workspace(
        &[7, 8],
        |n| {
            got.set(n);
            true
        },
        |_| {},
    );
    assert_eq!(got.get(), 2);
}

// D4: ПУСТОЙ список — warn(0); guard TRUE -> remove(&[]) ВСЁ РАВНО
// вызван (UNCONDITIONAL — Q2714 P9-прецедент), return true.
#[test]
fn d4_empty_list_unconditional_remove() {
    let warn_arg = Cell::new(usize::MAX);
    let removed = std::cell::RefCell::new(Vec::<u64>::new());
    let r = delete_all_unpinned_tabs_in_workspace(
        &[],
        |n| {
            warn_arg.set(n);
            true
        },
        |t| {
            removed.borrow_mut().extend_from_slice(t);
        },
    );
    assert!(r);
    assert_eq!(warn_arg.get(), 0);
    assert!(removed.borrow().is_empty());
}

// D5: remove вызван РОВНО ОДИН раз (guard TRUE).
#[test]
fn d5_remove_called_exactly_once() {
    let calls = Cell::new(0u32);
    delete_all_unpinned_tabs_in_workspace(
        &[1],
        |_| true,
        |_| {
            calls.set(calls.get() + 1);
        },
    );
    assert_eq!(calls.get(), 1);
}

// D6: PURE — два прогона идентичны.
#[test]
fn d6_pure_two_runs() {
    let p1 = std::cell::RefCell::new(Vec::<String>::new());
    let p2 = std::cell::RefCell::new(Vec::<String>::new());
    let run = |sink: &std::cell::RefCell<Vec<String>>| {
        let r = delete_all_unpinned_tabs_in_workspace(
            &[5],
            |n| {
                sink.borrow_mut().push(format!("w{n}"));
                true
            },
            |t| {
                sink.borrow_mut().push(format!("r{:?}", t));
            },
        );
        sink.borrow_mut().push(format!("ret{r}"));
    };
    run(&p1);
    run(&p2);
    assert_eq!(*p1.borrow(), *p2.borrow());
}

// D7: return-домейн — ровно false на guard / true после remove.
#[test]
fn d7_return_domain_exact() {
    let rf = delete_all_unpinned_tabs_in_workspace(&[1], |_| false, |_| {});
    let rt = delete_all_unpinned_tabs_in_workspace(&[1], |_| true, |_| {});
    assert!(!rf);
    assert!(rt);
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#pushTabAndGlance()` —
// `src/zen/spaces/ZenSpaceManager.mjs:3538` (Q2781 — the tab-list
// pair half of B217; the sibling `getTabsToExclude` (Q2776, :3427)
// is covered by zen_spaces_manager_get_tabs_to_exclude_tests.rs).
// The name is UNIQUE on the original side — the name-match confirms
// the row. Citations: ZenSpaceManager.mjs:3538 — the queue row
// Q2781 (own line, exact, no range). Pins from probe b217_probe.js
// P1 (Node host-language reimplementation; NOT original-code runs).
// Complexity 9 ≤ 20 — the floor-7 test set (the GOAL §3 rule).
use rewritten_rust::zen::spaces::push_tab_and_glance;

// T1: tab ВСЕГДА первым (:3539 — безусловно).
#[test]
fn t1_tab_always_pushed() {
    let mut tabs = Vec::new();
    push_tab_and_glance(&mut tabs, 5, |_t, _a| false, |_t, _s| None);
    assert_eq!(tabs, [5u64]);
}

// T2: glance-id ЕСТЬ + glance найден -> tab и glance (:3540-3543 — порядок).
#[test]
fn t2_tab_then_glance() {
    let mut tabs = Vec::new();
    push_tab_and_glance(&mut tabs, 5, |_t, _a| true, |_t, _s| Some(77));
    assert_eq!(tabs, [5u64, 77]);
}

// T3: glance-id ЕСТЬ + glance NULL -> только tab (:3542 guard).
#[test]
fn t3_null_glance_skipped() {
    let mut tabs = Vec::new();
    push_tab_and_glance(&mut tabs, 5, |_t, _a| true, |_t, _s| None);
    assert_eq!(tabs, [5u64]);
}

// T4: glance-id НЕТ -> querySelector НЕ вызывается.
#[test]
fn t4_no_query_without_attribute() {
    let queries = std::cell::Cell::new(0u32);
    let mut tabs = Vec::new();
    push_tab_and_glance(
        &mut tabs,
        5,
        |_t, _a| false,
        |_t, _s| {
            queries.set(queries.get() + 1);
            Some(77)
        },
    );
    assert_eq!(queries.get(), 0);
}

// T5: атрибут «glance-id» + селектор «.tabbrowser-tab[glance-id]»
// VERBATIM (:3540 / :3541) + порядок чтения (атрибут ПЕРЕД запросом).
#[test]
fn t5_attribute_and_selector_verbatim() {
    let seen_attrs = std::cell::RefCell::new(Vec::<String>::new());
    let seen_sels = std::cell::RefCell::new(Vec::<String>::new());
    let mut tabs = Vec::new();
    push_tab_and_glance(
        &mut tabs,
        5,
        |_t, a| {
            seen_attrs.borrow_mut().push(a.to_string());
            true
        },
        |_t, s| {
            seen_sels.borrow_mut().push(s.to_string());
            None
        },
    );
    assert_eq!(*seen_attrs.borrow(), ["glance-id"]);
    assert_eq!(*seen_sels.borrow(), [".tabbrowser-tab[glance-id]"]);
}

// T6: PURE — два вызова -> идентичные списки.
#[test]
fn t6_pure_two_calls() {
    let t6a = std::cell::RefCell::new(Vec::<u64>::new());
    let t6b = std::cell::RefCell::new(Vec::<u64>::new());
    push_tab_and_glance(&mut t6a.borrow_mut(), 5, |_t, _a| true, |_t, _s| Some(77));
    push_tab_and_glance(&mut t6b.borrow_mut(), 5, |_t, _a| true, |_t, _s| Some(77));
    assert_eq!(*t6a.borrow(), *t6b.borrow());
}

// T7: ровно ОДИН push на элемент — glance == tab handle (:3543 —
// querySelector-ответ пушится как есть, дедупа НЕТ).
#[test]
fn t7_one_push_per_element() {
    let mut tabs = Vec::new();
    push_tab_and_glance(&mut tabs, 5, |_t, _a| true, |_t, _s| Some(5));
    assert_eq!(tabs, [5u64, 5]);
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#changeToEmptyTab()` —
// `src/zen/spaces/ZenSpaceManager.mjs:3194` (Q2764 — size 8): the
// read-then-two-writes sequence with the shared isEmpty value
// (leading-`#` convention dropped, B171). Citation:
// ZenSpaceManager.mjs:3194 — the queue row Q2764 (own line, exact,
// no range). Pins from probe b200_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::change_to_empty_tab;

/// The IN-TEST reference — an independent read-then-writes model.
fn ref_change(is_empty: bool, order: &mut Vec<&'static str>) -> bool {
    // JS: const isEmpty = ...hasAttribute("zen-empty-tab");
    order.push("has");
    // JS: sidebar.toggleAttribute("zen-has-empty-tab", isEmpty);
    order.push("toggle");
    // JS: documentElement.setAttribute("zen-has-empty-tab", isEmpty);
    order.push("set");
    is_empty
}

#[test]
fn unit_order_has_toggle_set() {
    // P3 order witness: the read runs FIRST, then toggle, then set
    // (the JS statement sequence).
    let order = std::cell::RefCell::new(Vec::new());
    change_to_empty_tab(
        |_| {
            order.borrow_mut().push("has");
            true
        },
        |_, _| order.borrow_mut().push("toggle"),
        |_, _| order.borrow_mut().push("set"),
    );
    assert_eq!(*order.borrow(), vec!["has", "toggle", "set"]);
}

#[test]
fn unit_read_literal_zen_empty_tab() {
    // P3: the READ carries the VERBATIM literal "zen-empty-tab"
    // (the selectedTab attribute).
    let seen = std::cell::RefCell::new(String::new());
    change_to_empty_tab(
        |name| {
            *seen.borrow_mut() = name.to_string();
            false
        },
        |_, _| (),
        |_, _| (),
    );
    assert_eq!(*seen.borrow(), "zen-empty-tab");
}

#[test]
fn unit_write_literals_zen_has_empty_tab_twice() {
    // P3: BOTH writes carry the VERBATIM literal "zen-has-empty-tab"
    // (toggle on the sidebar + setAttribute on documentElement).
    let seen = std::cell::RefCell::new(Vec::new());
    change_to_empty_tab(
        |_| false,
        |name, _| seen.borrow_mut().push(name.to_string()),
        |name, _| seen.borrow_mut().push(name.to_string()),
    );
    assert_eq!(*seen.borrow(), vec!["zen-has-empty-tab".to_string(); 2]);
}

#[test]
fn unit_shared_value_true_on_both_writes() {
    // P3: isEmpty true — BOTH writes receive the SAME value.
    let values = std::cell::RefCell::new(Vec::new());
    change_to_empty_tab(
        |_| true,
        |_, v| values.borrow_mut().push(v),
        |_, v| values.borrow_mut().push(v),
    );
    assert_eq!(*values.borrow(), vec![true, true]);
}

#[test]
fn unit_shared_value_false_on_both_writes() {
    // P3: isEmpty false — both writes false (the value never
    // varies per write).
    let values = std::cell::RefCell::new(Vec::new());
    change_to_empty_tab(
        |_| false,
        |_, v| values.borrow_mut().push(v),
        |_, v| values.borrow_mut().push(v),
    );
    assert_eq!(*values.borrow(), vec![false, false]);
}

#[test]
fn unit_each_seam_exactly_once() {
    // One call in — one read + one toggle + one set (no duplication).
    let calls = std::cell::Cell::new(0);
    change_to_empty_tab(
        |_| {
            calls.set(calls.get() + 1);
            true
        },
        |_, _| calls.set(calls.get() + 1),
        |_, _| calls.set(calls.get() + 1),
    );
    assert_eq!(calls.get(), 3);
}

#[test]
fn family_pair_attribute_toggle_shapes() {
    // Family pin: the attribute-write family — B197
    // toggle_customizing ("customizing"/"checked") and B199
    // set_animating_background ("animating-background"): the
    // toggleAttribute/setAttribute shape recurs with DISTINCT
    // VERBATIM literals per port (witnessed by the literals
    // coexisting).
    let seen = std::cell::RefCell::new(String::new());
    change_to_empty_tab(
        |_| true,
        |name, _| *seen.borrow_mut() = name.to_string(),
        |_, _| (),
    );
    assert_eq!(*seen.borrow(), "zen-has-empty-tab");
    assert_ne!(*seen.borrow(), "customizing");
    assert_ne!(*seen.borrow(), "animating-background");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every isEmpty shape matches the independent
    // reference — stable answers, no drift.
    for i in 0..1000 {
        let is_empty = i % 2 == 0;
        let mut expect_order = Vec::new();
        let expect_value = ref_change(is_empty, &mut expect_order);
        let order = std::cell::RefCell::new(Vec::new());
        let values = std::cell::RefCell::new(Vec::new());
        change_to_empty_tab(
            |_| {
                order.borrow_mut().push("has");
                is_empty
            },
            |_, v| {
                order.borrow_mut().push("toggle");
                values.borrow_mut().push(v);
            },
            |_, v| {
                order.borrow_mut().push("set");
                values.borrow_mut().push(v);
            },
        );
        assert_eq!(*order.borrow(), expect_order, "case {i}");
        assert_eq!(
            *values.borrow(),
            vec![expect_value, expect_value],
            "case {i}"
        );
    }
}

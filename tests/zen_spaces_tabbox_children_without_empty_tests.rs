// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get tabboxChildrenWithoutEmpty()` —
// `src/zen/spaces/ZenSpaceManager.mjs:324` (Q2644): the strip
// children filtered by the VERBATIM "zen-empty-tab" attribute.
// Pins from probe b118_probe.js P2 (Node v24 host-language
// reimplementation with recording harness; NOT original-code runs).
use rewritten_rust::zen::spaces::{tabbox_children, tabbox_children_without_empty};

fn reference_without_empty(children: &[u64], empty: &[u64]) -> Vec<u64> {
    // Independent test reference for
    // `this.tabboxChildren.filter(child => !child.hasAttribute(
    //  "zen-empty-tab"))` (ZenSpaceManager.mjs:325-327): explicit
    // membership scan instead of Iterator::filter.
    let mut out = Vec::new();
    for &child in children {
        let mut is_empty = false;
        for &e in empty {
            if e == child {
                is_empty = true;
            }
        }
        if !is_empty {
            out.push(child);
        }
    }
    out
}

#[test]
fn unit_mixed_filter() {
    // P2a: the empty-tab child is removed; the rest survive.
    let children = [10_u64, 20, 30];
    let got = tabbox_children_without_empty(&children, |c, _| c == 20);
    assert_eq!(got, vec![10, 30]);
    assert_eq!(got, reference_without_empty(&children, &[20]));
}

#[test]
fn unit_none_empty() {
    // P2b: no empty-tab children — the full list passes.
    let children = [10_u64, 30];
    let got = tabbox_children_without_empty(&children, |c, _| c == 20);
    assert_eq!(got, vec![10, 30]);
}

#[test]
fn unit_all_empty() {
    // P2c: every child carries the attribute — the result is [].
    let children = [10_u64, 20];
    let got = tabbox_children_without_empty(&children, |c, _| c == 10 || c == 20);
    assert_eq!(got, Vec::<u64>::new());
}

#[test]
fn unit_empty_input() {
    // P2d: the empty children list — the filter is total.
    let got = tabbox_children_without_empty(&[], |_, _| true);
    assert_eq!(got, Vec::<u64>::new());
}

#[test]
fn unit_literal_zen_empty_tab_verbatim() {
    // The attribute-name literal is the VERBATIM "zen-empty-tab" —
    // the seam receives EXACTLY that string (the value witness, not
    // just the call).
    let children = [1_u64];
    let received = std::cell::RefCell::new(String::new());
    tabbox_children_without_empty(&children, |_, attr| {
        received.borrow_mut().push_str(attr);
        false
    });
    assert_eq!(*received.borrow(), "zen-empty-tab");
}

#[test]
fn unit_order_preserved_for_survivors() {
    // Filter semantics: removal WITHOUT reordering — the survivors
    // keep their relative order.
    let children = [9_u64, 1, 7, 3, 5];
    let got = tabbox_children_without_empty(&children, |c, _| c == 1 || c == 3);
    assert_eq!(got, vec![9, 7, 5]);
}

#[test]
fn family_children_source_is_q2643() {
    // P7a chain: the input IS `tabboxChildren`' output (Q2643) —
    // end-to-end witness: strip → getter → filter.
    let strip = [10_u64, 20, 30, 20];
    let children = tabbox_children(Some(&strip));
    let filtered = tabbox_children_without_empty(&children, |c, _| c == 20);
    assert_eq!(filtered, vec![10, 30]);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (pure filter).
    let children = [1_u64, 2, 3, 2];
    for _ in 0..1000 {
        assert_eq!(
            tabbox_children_without_empty(&children, |c, _| c == 2),
            vec![1, 3]
        );
    }
}

#[test]
fn security_no_surface() {
    // The domain is &[u64] + a bool predicate: hostile handles are
    // inert data; the filter is total; the literal is fixed.
    let hostile = [u64::MAX, 0, u64::MAX];
    let got = tabbox_children_without_empty(&hostile, |c, _| c == 0);
    assert_eq!(got, vec![u64::MAX, u64::MAX]);
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get tabboxChildren()` —
// `src/zen/spaces/ZenSpaceManager.mjs:320` (Q2643): the strip
// children array with the optional-chaining fallback. Pins from
// probe b118_probe.js P1 (Node v24 host-language reimplementation
// with recording harness; NOT original-code runs).
use rewritten_rust::zen::spaces::{tabbox_children, tabbox_children_without_empty};

fn reference_tabbox_children(strip_children: Option<&[u64]>) -> Vec<u64> {
    // Independent test reference for
    // `Array.from(this.activeWorkspaceStrip?.children || [])`
    // (ZenSpaceManager.mjs:321): explicit match on the optional
    // strip instead of Option::unwrap_or_default.
    match strip_children {
        Some(children) => {
            let mut out = Vec::new();
            for &child in children {
                out.push(child);
            }
            out
        }
        None => Vec::new(),
    }
}

#[test]
fn unit_null_strip_yields_empty() {
    // P1a/P1b: a null/undefined strip — the optional chain yields
    // undefined, `|| []` turns it into an empty array.
    assert_eq!(tabbox_children(None), Vec::<u64>::new());
    assert_eq!(tabbox_children(None), reference_tabbox_children(None));
}

#[test]
fn unit_children_copied_verbatim() {
    // P1c: Array.from over the children collection — the handles
    // copy in order.
    let children = [10_u64, 20, 30];
    assert_eq!(tabbox_children(Some(&children)), vec![10, 20, 30]);
    assert_eq!(
        tabbox_children(Some(&children)),
        reference_tabbox_children(Some(&children))
    );
}

#[test]
fn unit_empty_children_collection() {
    // P1d: an EMPTY children collection is still an object (truthy)
    // — `|| []` does NOT fire; Array.from of it is [].
    assert_eq!(tabbox_children(Some(&[])), Vec::<u64>::new());
}

#[test]
fn unit_order_preserved() {
    // The copy preserves the collection order exactly.
    let children = [7_u64, 3, 9, 1, 5];
    assert_eq!(tabbox_children(Some(&children)), vec![7, 3, 9, 1, 5]);
}

#[test]
fn unit_reference_matches_across_domain() {
    // The port and the independent reference agree across the
    // whole probed domain (single, multi, empty, absent).
    for children in [
        None,
        Some(&[] as &[u64]),
        Some(&[42_u64][..]),
        Some(&[u64::MAX, 0][..]),
    ] {
        assert_eq!(
            tabbox_children(children),
            reference_tabbox_children(children)
        );
    }
}

#[test]
fn family_feeds_without_empty_filter() {
    // P7a chain: this getter's output IS the Q2644 filter's input —
    // end-to-end witness (strip with one empty-tab child).
    let strip = [10_u64, 20, 30];
    let children = tabbox_children(Some(&strip));
    let filtered = tabbox_children_without_empty(&children, |c, _| c == 20);
    assert_eq!(filtered, vec![10, 30]);
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — identical results (pure read).
    let strip = [1_u64, 2, 3];
    for _ in 0..1000 {
        assert_eq!(tabbox_children(Some(&strip)), vec![1, 2, 3]);
        assert_eq!(tabbox_children(None), Vec::<u64>::new());
    }
}

#[test]
fn security_no_surface() {
    // The domain is Option<&[u64]>: hostile handles are inert data —
    // the copy is total and side-effect-free.
    let hostile = [u64::MAX, 0, u64::MAX - 1];
    assert_eq!(
        tabbox_children(Some(&hostile)),
        vec![u64::MAX, 0, u64::MAX - 1]
    );
    assert_eq!(
        tabbox_children(Some(&hostile)),
        reference_tabbox_children(Some(&hostile))
    );
}

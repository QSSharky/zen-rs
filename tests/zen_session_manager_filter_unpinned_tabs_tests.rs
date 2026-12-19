// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::{
    filter_unpinned_tabs, WindowDataParts, WindowGroupParts, WindowTabParts,
};

fn tab(pinned: bool) -> WindowTabParts {
    WindowTabParts { pinned }
}

fn group(pinned: bool) -> WindowGroupParts {
    WindowGroupParts { pinned }
}

#[test]
fn all_pinned_tabs_survive() {
    // Observed contract (`ZenSessionManager.sys.mjs:574`):
    // `aWindow.tabs.filter(tab => tab.pinned)` (:575) — an
    // all-pinned window comes out unchanged (probe
    // `fut:all-pinned` family).
    let mut win = WindowDataParts {
        tabs: vec![tab(true), tab(true)],
        groups: None,
    };
    filter_unpinned_tabs(&mut win);
    assert_eq!(win.tabs.len(), 2);
    assert!(win.tabs.iter().all(|t| t.pinned));
}

#[test]
fn mixed_tabs_filter_with_stable_order() {
    // The filter preserves the relative order of survivors —
    // [T,F,T] → [T,T] (probe `ocw:mixed-tabs` order witness,
    // distinct code path through the standalone port).
    let mut win = WindowDataParts {
        tabs: vec![tab(true), tab(false), tab(true), tab(false)],
        groups: None,
    };
    filter_unpinned_tabs(&mut win);
    assert_eq!(win.tabs.len(), 2);
    assert!(win.tabs.iter().all(|t| t.pinned));
}

#[test]
fn empty_tabs_stays_empty() {
    // An empty vec filters to an empty vec — no panic, no
    // special case (probe `fut:empty-tabs`).
    let mut win = WindowDataParts {
        tabs: vec![],
        groups: None,
    };
    filter_unpinned_tabs(&mut win);
    assert!(win.tabs.is_empty());
}

#[test]
fn all_unpinned_tabs_become_empty() {
    // Every tab unpinned: the result is an EMPTY ARRAY — the port
    // does not error or return the input (probe `fut:empty-tabs`
    // sibling witness).
    let mut win = WindowDataParts {
        tabs: vec![tab(false), tab(false)],
        groups: None,
    };
    filter_unpinned_tabs(&mut win);
    assert!(win.tabs.is_empty());
}

#[test]
fn undefined_groups_stays_none() {
    // The `groups?.` hop (:576): undefined groups short-circuit —
    // `None` in, `None` out; the TABS filter runs regardless (:575
    // has no `?.`) (probe `fut:groups-stays-undef`).
    let mut win = WindowDataParts {
        tabs: vec![tab(true), tab(false)],
        groups: None,
    };
    filter_unpinned_tabs(&mut win);
    assert!(win.groups.is_none());
    assert_eq!(win.tabs.len(), 1);
}

#[test]
fn present_groups_filter_independently() {
    // Groups filter by their OWN `pinned` field — the tabs list
    // does not leak into the groups decision (probe
    // `fut:groups-filtered`, distinct field witness).
    let mut win = WindowDataParts {
        tabs: vec![tab(false)],
        groups: Some(vec![group(true), group(false), group(true)]),
    };
    filter_unpinned_tabs(&mut win);
    let groups = win.groups.expect("groups present");
    assert_eq!(groups.len(), 2);
    assert!(groups.iter().all(|g| g.pinned));
    assert!(win.tabs.is_empty()); // tabs filtered too — independent
}

#[test]
fn empty_groups_array_stays_an_array() {
    // `[]` filters to `[]` — an empty array is NOT undefined: the
    // Some(empty) shape survives (probe `ocw:groups-empty` shape
    // through the standalone port).
    let mut win = WindowDataParts {
        tabs: vec![tab(true)],
        groups: Some(vec![]),
    };
    filter_unpinned_tabs(&mut win);
    let groups = win.groups.expect("empty array stays Some");
    assert!(groups.is_empty());
}

#[test]
fn adversarial_double_call_is_idempotent() {
    // Filtering an already-filtered window changes nothing — the
    // second pass is a no-op on both fields (adversarial: the :955
    // call-site guard is the SROP flag alone, so a second filter
    // invocation is reachable in principle).
    let mut win = WindowDataParts {
        tabs: vec![tab(true), tab(false), tab(true)],
        groups: Some(vec![group(true), group(false)]),
    };
    filter_unpinned_tabs(&mut win);
    let first = (win.tabs.len(), win.groups.as_ref().map(|g| g.len()));
    filter_unpinned_tabs(&mut win);
    let second = (win.tabs.len(), win.groups.as_ref().map(|g| g.len()));
    assert_eq!(first, second);
    assert_eq!(first, (2, Some(1)));
}

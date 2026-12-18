// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#serializeSplitGroup(group)` —
// `src/zen/share/ZenShareManager.mjs:102` (Q2308 — size 9 —
// PRIVATE): the filter(!zen-empty-tab) → map(serializeTab,
// {pinned}) → filter(Boolean) chain + the `>= 2` guard + the
// MAX_TABS slice. Citation: ZenShareManager.mjs:102 — the queue
// row Q2308 (own line, exact, no range). Pins from probe
// b233_probe.js P1 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::share::{
    serialize_split_group, SerializedSplitGroup, SerializedTab, SplitGroupTab,
};
use std::cell::RefCell;

fn tab(h: u64, pinned: bool) -> SplitGroupTab {
    SplitGroupTab { handle: h, pinned }
}

fn run_ssg(
    order: &RefCell<Vec<String>>,
    tabs: Vec<SplitGroupTab>,
    empty_flags: Vec<bool>,
    max_tabs: u64,
) -> Option<SerializedSplitGroup> {
    let flags = RefCell::new(empty_flags);
    let pos = RefCell::new(0usize);
    serialize_split_group(
        tabs,
        max_tabs,
        |handle, attr| {
            order.borrow_mut().push(format!("hasAttr:{handle}:{attr}"));
            let p = *pos.borrow();
            let empty = flags.borrow().get(p).copied().unwrap_or(false);
            pos.replace(p + 1);
            empty
        },
        |handle, pinned| {
            order.borrow_mut().push(format!("serTab:{handle}:{pinned}"));
            Some(SerializedTab {
                kind: "tab",
                url: format!("https://tab{handle}"),
                label: None,
                image: None,
                is_pinned: pinned,
            })
        },
    )
}

fn reference_ssg(
    order: &RefCell<Vec<String>>,
    tabs: &[SplitGroupTab],
    empty_flags: &[bool],
    max_tabs: u64,
) -> Option<(&'static str, Vec<u64>)> {
    // Independent test reference for the original body
    // (ZenShareManager.mjs:102-110): the filter-map-filter chain +
    // the >= 2 guard + the slice(0, MAX_TABS).
    let mut kept = Vec::new();
    for (i, t) in tabs.iter().enumerate() {
        order
            .borrow_mut()
            .push(format!("hasAttr:{}:zen-empty-tab", t.handle));
        if empty_flags.get(i).copied().unwrap_or(false) {
            continue;
        }
        order
            .borrow_mut()
            .push(format!("serTab:{}:{}", t.handle, t.pinned));
        kept.push(t.handle);
    }
    if kept.len() >= 2 {
        return Some((
            "splitView",
            kept.into_iter().take(max_tabs as usize).collect(),
        ));
    }
    None
}

fn compare(port: &Option<SerializedSplitGroup>, reference: &Option<(&'static str, Vec<u64>)>) {
    let port_kind: Option<&str> = port.as_ref().map(|g| g.kind);
    // The seam builds urls «https://tab{handle}» — the reference
    // handles map back to the same urls (no parsing needed).
    let port_urls: Option<Vec<String>> = port
        .as_ref()
        .map(|g| g.tabs.iter().map(|t| t.url.clone()).collect());
    let ref_urls: Option<Vec<String>> = reference
        .as_ref()
        .map(|(_, h)| h.iter().map(|x| format!("https://tab{x}")).collect());
    assert_eq!(port_kind, reference.as_ref().map(|(k, _)| *k));
    assert_eq!(port_urls, ref_urls);
}

#[test]
fn unit_reference_matrix() {
    // The port answers equal the independent reference on the FULL
    // path (2 kept) + the guard corner (1 kept → None).
    let tabs = vec![tab(1, false), tab(2, true)];
    let port_order = RefCell::new(Vec::new());
    let ref_order = RefCell::new(Vec::new());
    let port = run_ssg(&port_order, tabs.clone(), vec![false, false], 4);
    let reference = reference_ssg(&ref_order, &tabs, &[false, false], 4);
    assert_eq!(*port_order.borrow(), *ref_order.borrow());
    compare(&port, &reference);
    let short = run_ssg(
        &RefCell::new(Vec::new()),
        vec![tab(1, false)],
        vec![false],
        4,
    );
    assert!(short.is_none());
}

#[test]
fn order_exact_sequence() {
    // TWO legs per tab in the EXACT JS order: hasAttr FIRST,
    // serTab SECOND; tabs in input order (the probe P1 witness).
    let order = RefCell::new(Vec::new());
    run_ssg(
        &order,
        vec![tab(1, false), tab(2, true)],
        vec![false, false],
        4,
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "hasAttr:1:zen-empty-tab".to_string(),
            "serTab:1:false".to_string(),
            "hasAttr:2:zen-empty-tab".to_string(),
            "serTab:2:true".to_string(),
        ]
    );
}

#[test]
fn verbatim_attr_literal_pin() {
    // The VERBATIM «zen-empty-tab» attribute literal rides the
    // hasAttr leg (the port-side literal through the seam).
    let order = RefCell::new(Vec::new());
    run_ssg(&order, vec![tab(1, false)], vec![false], 4);
    assert!(order.borrow()[0].ends_with(":zen-empty-tab"));
}

#[test]
fn empty_tab_filter() {
    // The empty tab: hasAttr leg ONLY — NO serTab leg (the
    // filter skips it before the map; the probe P1 empty witness).
    let order = RefCell::new(Vec::new());
    let out = run_ssg(
        &order,
        vec![tab(1, false), tab(2, false)],
        vec![true, false],
        4,
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "hasAttr:1:zen-empty-tab".to_string(),
            "hasAttr:2:zen-empty-tab".to_string(),
            "serTab:2:false".to_string(),
        ]
    );
    assert!(out.is_none()); // 1 kept < 2.
}

#[test]
fn guard_shape() {
    // The guard: 0 kept → None; 1 kept → None; 2 kept → Some (the
    // probe P1 zero/one/full witnesses).
    let zero = run_ssg(&RefCell::new(Vec::new()), vec![], vec![], 4);
    assert!(zero.is_none());
    let one = run_ssg(
        &RefCell::new(Vec::new()),
        vec![tab(1, false)],
        vec![false],
        4,
    );
    assert!(one.is_none());
    let two = run_ssg(
        &RefCell::new(Vec::new()),
        vec![tab(1, false), tab(2, false)],
        vec![false, false],
        4,
    );
    assert!(two.is_some());
}

#[test]
fn slice_clamp_shapes() {
    // The slice: 3 tabs with max_tabs=2 → 2 kept; max_tabs=0 →
    // Some with an EMPTY tabs vec (the guard passes FIRST — the
    // JS shape); max_tabs beyond the count → clamped (slice
    // semantics).
    let sliced = run_ssg(
        &RefCell::new(Vec::new()),
        vec![tab(1, false), tab(2, false), tab(3, false)],
        vec![false, false, false],
        2,
    );
    assert_eq!(sliced.as_ref().map(|g| g.tabs.len()), Some(2));
    let zero_slice = run_ssg(
        &RefCell::new(Vec::new()),
        vec![tab(1, false), tab(2, false)],
        vec![false, false],
        0,
    );
    assert_eq!(zero_slice.as_ref().map(|g| g.tabs.len()), Some(0));
    assert!(zero_slice.is_some());
    let over = run_ssg(
        &RefCell::new(Vec::new()),
        vec![tab(1, false), tab(2, false)],
        vec![false, false],
        99,
    );
    assert_eq!(over.as_ref().map(|g| g.tabs.len()), Some(2));
}

#[test]
fn filter_boolean_discard() {
    // The seam None answers DROP (the filter(Boolean) leg): 3 tabs
    // with one None → 2 kept → Some; 2 tabs with one None → 1
    // kept → None (the probe P1 filter witnesses).
    let out = run_ssg_null(
        &RefCell::new(Vec::new()),
        vec![tab(1, false), tab(2, false), tab(3, false)],
        vec![false, true, false],
        4,
    );
    assert_eq!(out.as_ref().map(|g| g.tabs.len()), Some(2));
    let one_left = run_ssg_null(
        &RefCell::new(Vec::new()),
        vec![tab(1, false), tab(2, false)],
        vec![false, true],
        4,
    );
    assert!(one_left.is_none());
}

fn run_ssg_null(
    order: &RefCell<Vec<String>>,
    tabs: Vec<SplitGroupTab>,
    null_flags: Vec<bool>,
    max_tabs: u64,
) -> Option<SerializedSplitGroup> {
    // The seam-answer variant: the flags mark the tabs whose
    // serializeTab seam answers None (the filter(Boolean) discard
    // witness; the empty flags stay all-false).
    let nulls = RefCell::new(null_flags);
    let pos = RefCell::new(0usize);
    serialize_split_group(
        tabs,
        max_tabs,
        |handle, attr| {
            order.borrow_mut().push(format!("hasAttr:{handle}:{attr}"));
            false // never-empty: all flags false.
        },
        |handle, pinned| {
            order.borrow_mut().push(format!("serTab:{handle}:{pinned}"));
            let p = *pos.borrow();
            let is_null = nulls.borrow().get(p).copied().unwrap_or(false);
            pos.replace(p + 1);
            if is_null {
                return None;
            }
            Some(SerializedTab {
                kind: "tab",
                url: format!("https://tab{handle}"),
                label: None,
                image: None,
                is_pinned: pinned,
            })
        },
    )
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the chain stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let out = run_ssg(
            &order,
            vec![tab(i, false), tab(i + 1, true)],
            vec![false, false],
            4,
        );
        assert!(out.is_some(), "iteration {i}");
        assert_eq!(order.borrow().len(), 4, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + max_tabs=0 flow through the chain (the
    // port carries everything — no truncation beyond the slice).
    let order = RefCell::new(Vec::new());
    let out = run_ssg(
        &order,
        vec![tab(u64::MAX, false), tab(u64::MAX - 1, true)],
        vec![false, false],
        0,
    );
    assert_eq!(out.as_ref().map(|g| g.tabs.len()), Some(0));
    assert_eq!(
        order.borrow().last().map(String::as_str),
        Some(format!("serTab:{}:true", u64::MAX - 1).as_str())
    );
}

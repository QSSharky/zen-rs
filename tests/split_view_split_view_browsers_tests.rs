// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `splitViewBrowsers` getter —
// `src/zen/split-view/ZenViewSplitter.mjs:2694` (Q2894 —
// size 6): the guard `currentView < 0` returns EMPTY (the
// EXACT COMPLEMENT of splitViewActive — the family pin
// below); otherwise each tab of the active group maps through
// the linked-browser seam (ONCE PER TAB, order preserved).
// LATENT: an out-of-range currentView would THROW in JS
// (undefined.tabs) — the port is TOTAL-by-contract → empty
// (probe P4d; FINDINGS). Pins from probe b144_probe.js
// P4a–P6 (Node v24 host-language reimplementation; NOT
// original-code runs). The accessor-cluster siblings
// (tabBrowserPanel, canSplit) are NAME-ONLY per the B138
// lesson; splitViewActive is the complement pair (own
// binary). Citation: ZenViewSplitter.mjs:2694 — the queue
// row Q2894 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::split_view::{SplitData, ZenViewSplitter};

fn sd(tabs: &[&str]) -> SplitData {
    SplitData {
        group_id: None,
        tabs: tabs.iter().map(|t| t.to_string()).collect(),
        grid_type: "vsep".to_string(),
        layout_tree: None,
    }
}

fn splitter(cv: i64, data: Vec<SplitData>) -> ZenViewSplitter {
    let mut s = ZenViewSplitter::new();
    s.current_view = cv;
    s.data = data;
    s
}

/// Independent reference (a DIFFERENT code shape: index loop
/// vs iterator chain) of the getter: guard, then the per-tab
/// map (the seam fires once per tab, in tab order).
fn reference(
    cv: i64,
    data: &[Vec<String>],
    extract: impl Fn(&str) -> u64,
    log: &mut Vec<String>,
) -> Vec<u64> {
    if cv < 0 {
        return Vec::new();
    }
    if cv as usize >= data.len() {
        return Vec::new(); // TOTAL-by-contract (JS would THROW)
    }
    let mut out = Vec::new();
    let tabs = &data[cv as usize];
    for i in 0..tabs.len() {
        log.push(tabs[i].clone());
        out.push(extract(&tabs[i]));
    }
    out
}

#[test]
fn unit_guard_inactive_empty() {
    // P4a: currentView < 0 → EMPTY even WITH data present —
    // the seam NEVER fires (the guard short-circuits).
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = Rc::clone(&log);
    let s = splitter(-1, vec![sd(&["a", "b"])]);
    let got = s.split_view_browsers(move |t| {
        l.borrow_mut().push(t.to_string());
        1_u64
    });
    assert!(got.is_empty());
    assert!(log.borrow().is_empty(), "seam must not fire when inactive");
}

#[test]
fn unit_active_maps_browsers_in_order() {
    // P4b: the active group's tabs map through the seam —
    // ORDER PRESERVED (b1, b2, b3).
    let s = splitter(0, vec![sd(&["b1", "b2", "b3"])]);
    let got = s.split_view_browsers(|t| {
        let mut h = 100_u64;
        for b in t.bytes() {
            h = h.wrapping_mul(31).wrapping_add(b as u64);
        }
        h
    });
    assert_eq!(got.len(), 3);
    // The handles differ per name (the seam saw DISTINCT tabs).
    assert_ne!(got[0], got[1]);
    assert_ne!(got[1], got[2]);
}

#[test]
fn unit_empty_tabs_empty_vec() {
    // P4c: active group with ZERO tabs → empty Vec.
    let s = splitter(0, vec![sd(&[])]);
    assert!(s.split_view_browsers(|_| 1_u64).is_empty());
}

#[test]
fn unit_seam_once_per_tab_in_tab_order() {
    // P6: the seam fires ONCE PER TAB, in TAB ORDER (the log
    // records exactly the tab names, sequentially).
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = Rc::clone(&log);
    let s = splitter(0, vec![sd(&["first", "second", "third"])]);
    let got = s.split_view_browsers(move |t| {
        l.borrow_mut().push(t.to_string());
        7_u64
    });
    assert_eq!(got, vec![7_u64, 7_u64, 7_u64]);
    assert_eq!(
        *log.borrow(),
        vec![
            "first".to_string(),
            "second".to_string(),
            "third".to_string()
        ][..]
    );
}

#[test]
fn unit_second_group_indexed_not_zero() {
    // currentView selects the group — index 1 reads the
    // SECOND group (not the first).
    let s = splitter(1, vec![sd(&["g0a", "g0b"]), sd(&["g1a"])]);
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = Rc::clone(&log);
    let got = s.split_view_browsers(move |t| {
        l.borrow_mut().push(t.to_string());
        1_u64
    });
    assert_eq!(got.len(), 1);
    assert_eq!(*log.borrow(), vec!["g1a".to_string()]);
}

#[test]
fn unit_out_of_range_total_contract() {
    // P4d (LATENT): currentView beyond the data — JS reads
    // undefined.tabs and THROWS; the port is TOTAL-by-contract
    // (host invariant: currentView is a valid split index) →
    // empty. Documented, NOT fixed (quirk policy).
    let s = splitter(5, vec![sd(&["a"])]);
    assert!(s.split_view_browsers(|_| 1_u64).is_empty());
    let s2 = splitter(i64::MAX, vec![]);
    assert!(s2.split_view_browsers(|_| 1_u64).is_empty());
}

#[test]
fn unit_guard_i64_min_inactive() {
    // The guard fires for i64::MIN (the most negative).
    let s = splitter(i64::MIN, vec![sd(&["a"])]);
    assert!(s.split_view_browsers(|_| 1_u64).is_empty());
}

#[test]
fn family_link_active_complement() {
    // P5 (FAMILY): the guard (cv < 0) is the EXACT COMPLEMENT
    // of splitViewActive (cv >= 0) — with data present AND a
    // VALID group index (the host invariant): INACTIVE ⟺
    // EMPTY result. The out-of-range case is the SEPARATE
    // TOTAL-by-contract pin above (it leaves the complement).
    for cv in [-9_i64, -1, 0, 1] {
        let s = splitter(cv, vec![sd(&["a"]), sd(&["b"])]);
        let active = s.split_view_active();
        let browsers = s.split_view_browsers(|_| 1_u64);
        assert_eq!(browsers.is_empty(), !active, "cv={cv}: empty ⟺ inactive");
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The cv × data matrix against the independent reference.
    let cases: Vec<(i64, Vec<Vec<String>>)> = vec![
        (-1, vec![vec!["a".to_string(), "b".to_string()]]),
        (0, vec![vec!["a".to_string()], vec!["b".to_string()]]),
        (1, vec![vec!["a".to_string()], vec![]]),
        (0, vec![vec![]]),
        (2, vec![vec!["a".to_string()]]), // OOB — TOTAL contract
    ];
    for (cv, data) in &cases {
        let log = Rc::new(RefCell::new(Vec::new()));
        let l1 = Rc::clone(&log);
        let l2 = Rc::clone(&log);
        let s = splitter(
            *cv,
            data.iter()
                .map(|t| SplitData {
                    group_id: None,
                    tabs: t.clone(),
                    grid_type: "vsep".to_string(),
                    layout_tree: None,
                })
                .collect::<Vec<_>>(),
        );
        let got = s.split_view_browsers(move |t| {
            l1.borrow_mut().push(t.to_string());
            1000 + t.len() as u64
        });
        let mut ref_log = Vec::new();
        let want = reference(*cv, data, &|t: &str| 1000 + t.len() as u64, &mut ref_log);
        assert_eq!(got, want, "cv={cv} data={data:?}");
        assert_eq!(*l2.borrow(), ref_log, "seam order cv={cv}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical record each time.
    let s = splitter(0, vec![sd(&["a", "b", "c"])]);
    for i in 0..1000 {
        let got = s.split_view_browsers(|t| t.len() as u64);
        assert_eq!(got, vec![1_u64, 1_u64, 1_u64], "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX travels verbatim for
    // every tab; the tab NAMES reach the seam unmodified.
    let log = Rc::new(RefCell::new(Vec::new()));
    let l = Rc::clone(&log);
    let s = splitter(0, vec![sd(&["x", "y"])]);
    let got = s.split_view_browsers(move |t| {
        l.borrow_mut().push(t.to_string());
        u64::MAX
    });
    assert_eq!(got, vec![u64::MAX, u64::MAX]);
    assert_eq!(*log.borrow(), vec!["x".to_string(), "y".to_string()]);
}

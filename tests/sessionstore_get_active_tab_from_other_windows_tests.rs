// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get_active_tab_from_other_windows` —
// zen_window_sync.rs.
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:1127` (Q2130): the
// all-windows tab lookup — the COMPOSITION with the ported
// run_on_all_windows (Q2104 — name-only, the B348 lesson): the
// identity short-circuit + the closing read + the truthy early
// return ride the sibling; the lookup seam wires to the REAL
// get_item_from_window port (Q2112 — chain witness). Probe
// b354_probe.js W1-W13.
use rewritten_rust::zen::sessionstore::{
    get_active_tab_from_other_windows, get_item_from_window, run_on_all_windows,
};
use std::cell::Cell;
use std::collections::HashMap;

const A_WINDOW: u64 = 0; // the excluded window (identity leg)

/// The default tab getter: the window's tab (missing key = the
/// falsy lookup leg).
fn tab_getter(tabs: HashMap<u64, Option<String>>) -> impl Fn(&u64, Option<&str>) -> Option<String> {
    move |w: &u64, _: Option<&str>| tabs.get(w).cloned().flatten()
}

/// The default filter: an existing (visible) tab passes.
fn visible_filter(tab: &Option<String>) -> bool {
    tab.is_some()
}

#[test]
fn unit_first_match_wins() {
    // W1 — the first window with a visible tab wins (scan order).
    let tabs: HashMap<u64, Option<String>> =
        [(1, Some("t1".to_string())), (2, Some("t2".to_string()))]
            .into_iter()
            .collect();
    let out = get_active_tab_from_other_windows(
        &[1u64, 2],
        &A_WINDOW,
        |_| false,
        Some("tid"),
        tab_getter(tabs),
        visible_filter,
    );
    assert_eq!(out.as_deref(), Some("t1"));
}

#[test]
fn behavioral_identity_skip() {
    // W2 — the a_window IDENTITY leg skips the excluded window
    // (the SAME value — the port's PartialEq carries the host
    // identity): the excluded window's tab comes FIRST and the
    // filter would accept it, yet it is NEVER returned.
    let tabs: HashMap<u64, Option<String>> =
        [(100, Some("t0".to_string())), (1, Some("t1".to_string()))]
            .into_iter()
            .collect();
    let out = get_active_tab_from_other_windows(
        &[100u64, 1],
        &100,
        |_| false,
        Some("tid"),
        tab_getter(tabs),
        visible_filter,
    );
    assert_eq!(out.as_deref(), Some("t1"));
}

#[test]
fn behavioral_closing_skip() {
    // W3 — the CLOSING leg skips closing windows.
    let tabs: HashMap<u64, Option<String>> =
        [(1, Some("t1".to_string())), (2, Some("t2".to_string()))]
            .into_iter()
            .collect();
    let out = get_active_tab_from_other_windows(
        &[1u64, 2],
        &A_WINDOW,
        |w: &u64| *w == 1,
        Some("tid"),
        tab_getter(tabs),
        visible_filter,
    );
    assert_eq!(out.as_deref(), Some("t2"));
}

#[test]
fn edge_no_match_null() {
    // W4 — no window matches: None (the null fallback).
    let tabs: HashMap<u64, Option<String>> = [(1, Some("t1".to_string()))].into_iter().collect();
    let out = get_active_tab_from_other_windows(
        &[1u64],
        &A_WINDOW,
        |_| false,
        Some("tid"),
        tab_getter(tabs),
        |_| false,
    );
    assert!(out.is_none());
}

#[test]
fn edge_missing_item_continue() {
    // W5 — the item MISSING (the lookup null) + filter false: the
    // loop continues, then None.
    let tabs: HashMap<u64, Option<String>> = HashMap::new();
    let out = get_active_tab_from_other_windows(
        &[1u64, 2],
        &A_WINDOW,
        |_| false,
        Some("tid"),
        tab_getter(tabs),
        visible_filter,
    );
    assert!(out.is_none());
}

#[test]
fn edge_filter_true_missing_continues() {
    // W6 — the KEY EDGE: filter TRUE on the MISSING item — the
    // callback returns the item itself (None — FALSY): the loop
    // CONTINUES (the truthy early return never fires on None).
    let tabs: HashMap<u64, Option<String>> = [(2, Some("t2".to_string()))].into_iter().collect();
    let out = get_active_tab_from_other_windows(
        &[1u64, 2],
        &A_WINDOW,
        |_| false,
        Some("tid"),
        tab_getter(tabs),
        |_| true,
    );
    assert_eq!(out.as_deref(), Some("t2"));
}

#[test]
fn behavioral_tab_id_verbatim() {
    // W7 — the tab id travels VERBATIM into the lookup seam on
    // EVERY iteration.
    let seen = std::cell::RefCell::new(Vec::<(u64, String)>::new());
    get_active_tab_from_other_windows(
        &[1u64, 2],
        &A_WINDOW,
        |_| false,
        Some("the-tab-id"),
        |w: &u64, id: Option<&str>| -> Option<String> {
            seen.borrow_mut()
                .push((*w, id.unwrap_or("<none>").to_string()));
            None
        },
        |_| false,
    );
    assert_eq!(
        seen.borrow().as_slice(),
        &[
            (1u64, "the-tab-id".to_string()),
            (2u64, "the-tab-id".to_string())
        ]
    );
}

#[test]
fn behavioral_second_window() {
    // W8 — the SECOND window's tab is returned when the first
    // filters false (the scan does not stop at the first window).
    let tabs: HashMap<u64, Option<String>> =
        [(1, Some("t1".to_string())), (2, Some("t2".to_string()))]
            .into_iter()
            .collect();
    let out = get_active_tab_from_other_windows(
        &[1u64, 2],
        &A_WINDOW,
        |_| false,
        Some("tid"),
        tab_getter(tabs),
        |t: &Option<String>| t.as_deref() == Some("t2"),
    );
    assert_eq!(out.as_deref(), Some("t2"));
}

#[test]
fn edge_empty_windows() {
    // W9 — empty windows: None.
    let out = get_active_tab_from_other_windows::<u64, String>(
        &[],
        &A_WINDOW,
        |_| false,
        Some("tid"),
        |_, _| Option::<String>::None,
        |_| true,
    );
    assert!(out.is_none());
}

#[test]
fn purity_deterministic() {
    // W10 — identical inputs, identical trajectories (x2).
    let run = || {
        let t: HashMap<u64, Option<String>> = [(2, Some("t2".to_string()))].into_iter().collect();
        get_active_tab_from_other_windows(
            &[1u64, 2],
            &A_WINDOW,
            |_| false,
            Some("tid"),
            tab_getter(t),
            visible_filter,
        )
    };
    assert_eq!(run().as_deref(), Some("t2"));
    assert_eq!(run().as_deref(), Some("t2"));
}

#[test]
fn behavioral_chain_falsy_id_guard() {
    // W11 — CHAIN WITNESS: the lookup seam wired to the REAL
    // get_item_from_window port (Q2112 — name-only): an EMPTY
    // tab id short-circuits the lookup (the falsy guard — the
    // sibling's leg): the scan continues through every window and
    // returns None.
    let get_item = |w: &u64, id: Option<&str>| -> Option<String> {
        let elem = get_item_from_window(*w, id, |_, _| Some(999u64));
        elem.map(|_| format!("tab-{}", w))
    };
    let out = get_active_tab_from_other_windows(
        &[1u64, 2],
        &A_WINDOW,
        |_| false,
        Some(""),
        get_item,
        visible_filter,
    );
    assert!(out.is_none());
}

#[test]
fn behavioral_chain_lookup_runs() {
    // W11b — the chain witness, NON-falsy id: the lookup RUNS per
    // window (the getElementById leg) and the found tab flows
    // through the filter.
    let lookups = Cell::new(0u64);
    let get_item = |w: &u64, id: Option<&str>| -> Option<String> {
        let elem = get_item_from_window(*w, id, |_, _| {
            lookups.set(lookups.get() + 1);
            Some(999u64)
        });
        elem.map(|_| format!("tab-{}", w))
    };
    let out = get_active_tab_from_other_windows(
        &[1u64, 2],
        &A_WINDOW,
        |_| false,
        Some("tid"),
        get_item,
        |t: &Option<String>| t.as_deref() == Some("tab-2"),
    );
    assert_eq!(out.as_deref(), Some("tab-2"));
    assert_eq!(lookups.get(), 2);
}

#[test]
fn behavioral_closing_seam_legs() {
    // W12 — the closing seam receives EVERY candidate window
    // EXCEPT the identity-skipped one (the identity leg
    // SHORT-CIRCUITS the closing read — the Q2104 port doc).
    let asked = std::cell::RefCell::new(Vec::<u64>::new());
    get_active_tab_from_other_windows(
        &[1u64, 5, 2],
        &5,
        |w: &u64| {
            asked.borrow_mut().push(*w);
            false
        },
        Some("tid"),
        |_, _| Option::<String>::None,
        |_| false,
    );
    assert_eq!(asked.borrow().as_slice(), &[1u64, 2]);
}

#[test]
fn behavioral_composition_equal() {
    // W13 — composition re-derivation: the port trajectory equals
    // the hand-written run_on_all_windows composition (the Q2104
    // sibling — name-only) with the same callback shape.
    let tabs: HashMap<u64, Option<String>> = [(2, Some("t2".to_string()))].into_iter().collect();
    let manual = run_on_all_windows(
        &[1u64, 2],
        &A_WINDOW,
        |_| false,
        |w: &u64| {
            let tab = tabs.get(w).cloned().flatten();
            if visible_filter(&tab) {
                tab
            } else {
                None
            }
        },
    );
    let port = get_active_tab_from_other_windows(
        &[1u64, 2],
        &A_WINDOW,
        |_| false,
        Some("tid"),
        tab_getter(tabs),
        visible_filter,
    );
    assert_eq!(port, manual);
    assert_eq!(port.as_deref(), Some("t2"));
}

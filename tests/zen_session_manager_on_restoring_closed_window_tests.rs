// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::{
    on_restoring_closed_window, WindowDataParts, WindowGroupParts, WindowTabParts,
};
use std::cell::RefCell;
use std::rc::Rc;

fn tab(pinned: bool) -> WindowTabParts {
    WindowTabParts { pinned }
}

fn group(pinned: bool) -> WindowGroupParts {
    WindowGroupParts { pinned }
}

/// Scenario driver: runs the port with a recording log seam; returns
/// (message log, mutated window data). The `Option` models the
/// `aWinData?.` hop (:563) — `None` is the undefined window data.
fn scenario(srop: bool, win: Option<WindowDataParts>) -> (Option<String>, Option<WindowDataParts>) {
    let logged = Rc::new(RefCell::new(None));
    let sink = Rc::clone(&logged);
    let mut win = win;
    on_restoring_closed_window(srop, win.as_mut(), move |msg| {
        *sink.borrow_mut() = Some(msg.to_string());
    });
    let logged_out = logged.borrow().clone();
    (logged_out, win)
}

#[test]
fn srop_false_is_silent_and_untouched() {
    // Observed contract (`ZenSessionManager.sys.mjs:560`): the
    // guard's first operand (:563) — a false SROP result skips
    // everything: no log, no filter, the window data stays AS IS
    // (probe `ocw:srop-false-silent` / `ocw:srop-false-untouched`).
    let (msg, win) = scenario(
        false,
        Some(WindowDataParts {
            tabs: vec![tab(true), tab(false)],
            groups: Some(vec![group(true), group(false)]),
        }),
    );
    assert!(msg.is_none());
    let win = win.expect("window data survives untouched");
    assert_eq!(win.tabs.len(), 2);
    assert_eq!(win.groups.expect("groups survive").len(), 2);
}

#[test]
fn missing_window_data_skips_without_panic() {
    // The `aWinData?.` hop: undefined window data is falsy → skip,
    // even when SROP is true (probe `ocw:undef-win`).
    let (msg, win) = scenario(true, None);
    assert!(msg.is_none());
    assert!(win.is_none());
}

#[test]
fn empty_tabs_skips_the_body() {
    // `tabs?.length` with an empty vec is 0 — falsy → no log, no
    // filter (probe `ocw:empty-tabs`). The host maps the original's
    // undefined-tabs to the empty vec — both falsy, the filter is
    // unreachable behind the guard (carrier contract).
    let (msg, win) = scenario(
        true,
        Some(WindowDataParts {
            tabs: vec![],
            groups: Some(vec![group(true)]),
        }),
    );
    assert!(msg.is_none());
    let win = win.expect("window data survives");
    assert!(win.tabs.is_empty());
    assert_eq!(win.groups.expect("groups untouched").len(), 1);
}

#[test]
fn single_pinned_tab_logs_then_filters() {
    // The pass path: the log message (:564) VERBATIM, then the
    // filter (:575) — a single pinned tab survives unchanged (probe
    // `ocw:one-pinned-seq` / `ocw:one-pinned-msg`).
    let (msg, win) = scenario(
        true,
        Some(WindowDataParts {
            tabs: vec![tab(true)],
            groups: None,
        }),
    );
    assert_eq!(
        msg.as_deref(),
        Some("Restoring only pinned tabs for closed window")
    );
    let win = win.expect("window data");
    assert_eq!(win.tabs.len(), 1);
}

#[test]
fn mixed_data_filters_with_stable_order() {
    // The full filter through the OCW path: tabs [T,F,T] → [T,T]
    // (order preserved), groups [T,F] → [T] (probe `ocw:mixed-tabs`
    // / `ocw:mixed-groups`).
    let (_, win) = scenario(
        true,
        Some(WindowDataParts {
            tabs: vec![tab(true), tab(false), tab(true)],
            groups: Some(vec![group(true), group(false)]),
        }),
    );
    let win = win.expect("window data");
    assert_eq!(win.tabs.len(), 2);
    assert!(win.tabs.iter().all(|t| t.pinned));
    let groups = win.groups.expect("groups present");
    assert_eq!(groups.len(), 1);
    assert!(groups[0].pinned);
}

#[test]
fn undefined_groups_stays_none() {
    // The `groups?.` hop (:576): undefined groups short-circuit —
    // the port keeps `None` (the original's `= undefined` assignment
    // is a value-semantics no-op; probe `ocw:groups-undef-value`).
    // The tab filter STILL runs (:575 has no `?.`).
    let (_, win) = scenario(
        true,
        Some(WindowDataParts {
            tabs: vec![tab(false)],
            groups: None,
        }),
    );
    let win = win.expect("window data");
    assert!(win.groups.is_none());
    assert!(win.tabs.is_empty()); // the unpinned tab was dropped
}

#[test]
fn empty_groups_array_stays_an_array() {
    // `[]` filters to `[]` — an empty array is NOT undefined: the
    // port keeps `Some(empty)` (probe `ocw:groups-empty`).
    let (_, win) = scenario(
        true,
        Some(WindowDataParts {
            tabs: vec![tab(true)],
            groups: Some(vec![]),
        }),
    );
    let win = win.expect("window data");
    let groups = win.groups.expect("empty array stays Some");
    assert!(groups.is_empty());
}

#[test]
fn all_unpinned_groups_become_empty_array() {
    // Every group unpinned: the filter yields an empty ARRAY —
    // distinct from the undefined hop above (probe
    // `ocw:groups-all-unpinned`).
    let (_, win) = scenario(
        true,
        Some(WindowDataParts {
            tabs: vec![tab(true)],
            groups: Some(vec![group(false), group(false)]),
        }),
    );
    let win = win.expect("window data");
    let groups = win.groups.expect("empty array stays Some");
    assert!(groups.is_empty());
}

#[test]
fn adversarial_only_unpinned_tabs_still_logs() {
    // The guard checks `tabs?.length` BEFORE the filter — a window
    // whose every tab is unpinned still passes the guard (length 1)
    // and still LOGS; the filter then empties the array (adversarial
    // guard-then-mutate order witness).
    let (msg, win) = scenario(
        true,
        Some(WindowDataParts {
            tabs: vec![tab(false)],
            groups: None,
        }),
    );
    assert_eq!(
        msg.as_deref(),
        Some("Restoring only pinned tabs for closed window")
    );
    let win = win.expect("window data");
    assert!(win.tabs.is_empty());
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Canonical path — flat re-export (B264: unique repo-wide, the B328
// precedent). Citations: `ZenSessionManager.sys.mjs:749-758` (Q2084
// collectWindowData). Goldens: probe b264_probe.js (23/23).
use rewritten_rust::zen::sessionstore::{
    collect_window_data, CollectedSidebarData, CollectedTabParts, StateWindowParts, TabDataParts,
};
use std::cell::RefCell;
use std::rc::Rc;

fn simple_window() -> StateWindowParts {
    // One window-state object: tabs absent (the falsy leg), the four
    // firstWindow fields distinct.
    StateWindowParts {
        tabs: None,
        folders: Some(7),
        split_view_data: Some(8),
        groups: Some(9),
        spaces: Some(10),
    }
}

fn collectable_tab() -> CollectedTabParts {
    // A tab that passes should_collect_tab (Q2085): non-empty + truthy
    // zenSyncId (the gh-12152 short-circuit).
    let parts = TabDataParts {
        zen_is_empty: false,
        group_id: false,
        zen_sync_id: true,
        split_view_id: false,
        entry_urls: vec![],
        zen_is_active_tab: true,
    };
    CollectedTabParts {
        zen_sync_id: Some("x".to_string()),
        parts,
    }
}

#[test]
fn clock_called_before_store() {
    // :753-757 — Date.now() runs BEFORE the tabs leg (:756) and the
    // assignment (:757); probe `collect:clock-before-store`.
    let seq = Rc::new(RefCell::new(Vec::<String>::new()));
    let s1 = Rc::clone(&seq);
    let s2 = Rc::clone(&seq);
    let now = move || {
        s1.borrow_mut().push("now".to_string());
        12345
    };
    let store = move |_d: CollectedSidebarData| {
        s2.borrow_mut().push("store".to_string());
    };
    let windows = vec![simple_window()];
    let _ = collect_window_data(&windows, now, store);
    assert_eq!(*seq.borrow(), vec!["now".to_string(), "store".to_string()]);
}

#[test]
fn last_collected_stamp() {
    // :755 — the stored carrier carries the Date.now() stamp; probe
    // `collect:stamp`.
    let stored = Rc::new(RefCell::new(None::<CollectedSidebarData>));
    let s = Rc::clone(&stored);
    let store = move |d: CollectedSidebarData| {
        *s.borrow_mut() = Some(d);
    };
    let windows = vec![simple_window()];
    collect_window_data(&windows, || 12345, store).expect("ok path");
    let d = stored.borrow().as_ref().cloned().expect("stored");
    assert_eq!(d.last_collected, 12345);
}

#[test]
fn tabs_leg_composes_q2088() {
    // :756 — the tabs leg is the Q2089 collectTabsData port (in-module
    // composition, the B175/B326 affinity): one collectable tab rides
    // through the Q2088 grouping; probe `collect:first-window-fields`
    // (tabs leg shape).
    let tab = collectable_tab();
    let window = StateWindowParts {
        tabs: Some(vec![Some(tab.clone())]),
        folders: None,
        split_view_data: None,
        groups: None,
        spaces: None,
    };
    let stored = Rc::new(RefCell::new(None::<CollectedSidebarData>));
    let s = Rc::clone(&stored);
    let store = move |d: CollectedSidebarData| {
        *s.borrow_mut() = Some(d);
    };
    let windows = vec![window];
    collect_window_data(&windows, || 1, store).expect("ok path");
    let d = stored.borrow().as_ref().cloned().expect("stored");
    assert_eq!(d.parts.tabs.len(), 1);
    assert_eq!(d.parts.tabs[0].zen_sync_id, Some("x".to_string()));
    assert!(d.parts.tabs[0].parts.zen_sync_id);
}

#[test]
fn first_window_fields_copied() {
    // :756 (Q2089 :844-847) — the four firstWindow fields land on the
    // stored carrier; probe `collect:first-window-fields`.
    let stored = Rc::new(RefCell::new(None::<CollectedSidebarData>));
    let s = Rc::clone(&stored);
    let store = move |d: CollectedSidebarData| {
        *s.borrow_mut() = Some(d);
    };
    let windows = vec![simple_window()];
    collect_window_data(&windows, || 1, store).expect("ok path");
    let d = stored.borrow().as_ref().cloned().expect("stored");
    assert_eq!(d.parts.folders, Some(7));
    assert_eq!(d.parts.split_view_data, Some(8));
    assert_eq!(d.parts.groups, Some(9));
    assert_eq!(d.parts.spaces, Some(10));
}

#[test]
fn empty_windows_err_no_store() {
    // :756 — the EMPTY-windows leg: collectTabsData THROWS (the Q2089
    // Err unit — the :844 read on undefined); the assignment :757 NEVER
    // runs (the throw propagates); probe `collect:empty-throws` /
    // `collect:empty-no-store`.
    let fired = Rc::new(RefCell::new(false));
    let f = Rc::clone(&fired);
    let store = move |_d: CollectedSidebarData| {
        *f.borrow_mut() = true;
    };
    let windows: Vec<StateWindowParts> = vec![];
    let r = collect_window_data(&windows, || 1, store);
    assert!(r.is_err());
    assert!(!*fired.borrow());
}

#[test]
fn store_fires_once() {
    // :757 — the assignment fires EXACTLY once on the success path;
    // probe `collect:store-once`.
    let n = Rc::new(RefCell::new(0u32));
    let counter = Rc::clone(&n);
    let store = move |_d: CollectedSidebarData| {
        *counter.borrow_mut() += 1;
    };
    let windows = vec![simple_window()];
    collect_window_data(&windows, || 1, store).expect("ok path");
    assert_eq!(*n.borrow(), 1);
}

#[test]
fn ok_path_all_fields_assigned() {
    // :753-757 — the success path: stamp + tabs + four fields all
    // present on the stored carrier (the partial-write leg is Err-only).
    let tab = collectable_tab();
    let window = StateWindowParts {
        tabs: Some(vec![Some(tab)]),
        folders: Some(1),
        split_view_data: Some(2),
        groups: Some(3),
        spaces: Some(4),
    };
    let stored = Rc::new(RefCell::new(None::<CollectedSidebarData>));
    let s = Rc::clone(&stored);
    let store = move |d: CollectedSidebarData| {
        *s.borrow_mut() = Some(d);
    };
    let windows = vec![window];
    collect_window_data(&windows, || 99, store).expect("ok path");
    let d = stored.borrow().as_ref().cloned().expect("stored");
    assert_eq!(d.last_collected, 99);
    assert_eq!(d.parts.tabs.len(), 1);
    assert_eq!(d.parts.folders, Some(1));
    assert_eq!(d.parts.split_view_data, Some(2));
    assert_eq!(d.parts.groups, Some(3));
    assert_eq!(d.parts.spaces, Some(4));
}

#[test]
fn falsy_tabs_iterate_nothing() {
    // The Q2088 tabs leg `window.tabs || []`: the None (undefined) tabs
    // iterate nothing — the stored tabs stay empty; probe
    // `collect:falsy-tabs-empty`.
    let stored = Rc::new(RefCell::new(None::<CollectedSidebarData>));
    let s = Rc::clone(&stored);
    let store = move |d: CollectedSidebarData| {
        *s.borrow_mut() = Some(d);
    };
    let windows = vec![simple_window()];
    collect_window_data(&windows, || 1, store).expect("ok path");
    let d = stored.borrow().as_ref().cloned().expect("stored");
    assert!(d.parts.tabs.is_empty());
}

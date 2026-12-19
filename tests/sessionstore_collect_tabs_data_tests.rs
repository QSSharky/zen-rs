// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `collect_tabs_data` —
// zen_session_manager.rs.
// `src/zen/sessionstore/ZenSessionManager.sys.mjs:840` (Q2089): the
// tabs-and-first-window wiring of the save flow — written-state
// carrier with the observable PARTIAL WRITE on the throw leg. Probe
// b353_probe.js T1-T8. The composition sibling
// collect_used_tabs_from_windows (Q2088) is name-only (the B348
// lesson) — the wiring composes it internally.
use rewritten_rust::zen::sessionstore::zen_session_manager::{
    collect_tabs_data, CollectedTabParts, SidebarDataParts, StateWindowParts, TabDataParts,
};

fn mk_tab(id: &str, url: &str) -> CollectedTabParts {
    CollectedTabParts {
        zen_sync_id: Some(id.to_string()),
        parts: TabDataParts {
            zen_is_empty: false,
            group_id: false,
            zen_sync_id: true,
            split_view_id: false,
            entry_urls: vec![Some(url.to_string())],
            zen_is_active_tab: false,
        },
    }
}

fn mk_window(
    tabs: Option<Vec<CollectedTabParts>>,
    folders: Option<u64>,
    split_view_data: Option<u64>,
    groups: Option<u64>,
    spaces: Option<u64>,
) -> StateWindowParts {
    StateWindowParts {
        // The carrier's elements are Option (the :822 missing-element
        // leg); the helper wraps the simple vec.
        tabs: tabs.map(|tabs| tabs.into_iter().map(Some).collect()),
        folders,
        split_view_data,
        groups,
        spaces,
    }
}

fn empty_sidebar() -> SidebarDataParts {
    SidebarDataParts {
        tabs: Vec::new(),
        folders: None,
        split_view_data: None,
        groups: None,
        spaces: None,
    }
}

fn ids(list: &[CollectedTabParts]) -> Vec<String> {
    list.iter()
        .map(|t| t.zen_sync_id.clone().unwrap_or_default())
        .collect()
}

#[test]
fn unit_full_wiring() {
    // T1 — the normal path: tabs from the composition + the four
    // firstWindow fields verbatim (:841-847).
    let mut s = empty_sidebar();
    let windows = [mk_window(
        Some(vec![mk_tab("t1", "http://one")]),
        Some(11),
        Some(22),
        Some(33),
        Some(44),
    )];
    let outcome = collect_tabs_data(&mut s, &windows);
    assert!(outcome.is_ok());
    assert_eq!(ids(&s.tabs), ["t1"]);
    assert_eq!(
        (s.folders, s.split_view_data, s.groups, s.spaces),
        (Some(11), Some(22), Some(33), Some(44))
    );
}

#[test]
fn edge_empty_windows_throws() {
    // T2 — the EMPTY windows array: firstWindow undefined, the
    // .folders read THROWS (the Err unit — the B352 Result-seam
    // precedent).
    let mut s = empty_sidebar();
    assert!(collect_tabs_data(&mut s, &[]).is_err());
}

#[test]
fn edge_partial_write_tabs() {
    // T2b — the PARTIAL WRITE: the tabs leg (:841) lands BEFORE the
    // throw (:844) — tabs assigned, the four fields untouched.
    let mut s = empty_sidebar();
    s.folders = Some(99); // a PREVIOUS value must survive the throw
    let outcome = collect_tabs_data(&mut s, &[]);
    assert!(outcome.is_err());
    assert!(s.tabs.is_empty());
    assert_eq!(s.folders, Some(99));
}

#[test]
fn edge_absent_fields_none() {
    // T3 — firstWindow missing the four fields: the None (undefined)
    // leg assigns; the fields stay PRESENT in the carrier.
    let mut s = empty_sidebar();
    let windows = [mk_window(
        Some(vec![mk_tab("t3", "http://x")]),
        None,
        None,
        None,
        None,
    )];
    assert!(collect_tabs_data(&mut s, &windows).is_ok());
    assert_eq!(ids(&s.tabs), ["t3"]);
    assert_eq!(
        (s.folders, s.split_view_data, s.groups, s.spaces),
        (None, None, None, None)
    );
}

#[test]
fn behavioral_composition_dedup() {
    // T4 — the composition leg: duplicate keys inside firstWindow
    // dedup through the Q2088 port (name-only sibling).
    let mut s = empty_sidebar();
    let windows = [mk_window(
        Some(vec![
            mk_tab("d1", "about:blank"),
            mk_tab("d1", "http://real"),
            mk_tab("d2", "http://two"),
        ]),
        Some(1),
        Some(2),
        Some(3),
        Some(4),
    )];
    assert!(collect_tabs_data(&mut s, &windows).is_ok());
    assert_eq!(ids(&s.tabs), ["d1", "d2"]);
}

#[test]
fn behavioral_first_window_only() {
    // T5 — ONLY the FIRST window feeds the four fields (the later
    // windows ride only through the tabs composition).
    let mut s = empty_sidebar();
    let windows = [
        mk_window(
            Some(vec![mk_tab("t5", "http://a")]),
            Some(1),
            Some(2),
            Some(3),
            Some(4),
        ),
        mk_window(Some(Vec::new()), Some(9), Some(9), Some(9), Some(9)),
    ];
    assert!(collect_tabs_data(&mut s, &windows).is_ok());
    assert_eq!(
        (s.folders, s.split_view_data, s.groups, s.spaces),
        (Some(1), Some(2), Some(3), Some(4))
    );
}

#[test]
fn edge_falsy_tabs_first_window() {
    // T6 — firstWindow with falsy tabs (None): the `|| []` leg
    // inside the composition; the four fields still wire.
    let mut s = empty_sidebar();
    let windows = [mk_window(None, Some(5), Some(6), Some(7), Some(8))];
    assert!(collect_tabs_data(&mut s, &windows).is_ok());
    assert!(s.tabs.is_empty());
    assert_eq!(
        (s.folders, s.split_view_data, s.groups, s.spaces),
        (Some(5), Some(6), Some(7), Some(8))
    );
}

#[test]
fn behavioral_no_carry_over() {
    // T7 — repeated calls on the SAME carrier: fresh tabs, the four
    // fields overwritten — no carry-over from the previous call.
    let mut s = empty_sidebar();
    let first = [mk_window(
        Some(vec![mk_tab("r1", "http://1")]),
        Some(1),
        Some(1),
        Some(1),
        Some(1),
    )];
    assert!(collect_tabs_data(&mut s, &first).is_ok());
    let second = [mk_window(
        Some(vec![mk_tab("r2", "http://2")]),
        Some(2),
        Some(2),
        Some(2),
        Some(2),
    )];
    assert!(collect_tabs_data(&mut s, &second).is_ok());
    assert_eq!(ids(&s.tabs), ["r2"]);
    assert_eq!(s.folders, Some(2));
}

#[test]
fn purity_deterministic() {
    // T8 — identical inputs give identical trajectories (x2).
    let run = || {
        let mut s = empty_sidebar();
        let windows = [mk_window(
            Some(vec![mk_tab("q1", "http://q"), mk_tab("q1", "about:blank")]),
            Some(7),
            Some(7),
            Some(7),
            Some(7),
        )];
        assert!(collect_tabs_data(&mut s, &windows).is_ok());
        s.tabs.len()
    };
    assert_eq!((run(), run()), (1, 1));
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `collect_used_tabs_from_windows` —
// zen_session_manager.rs.
// `src/zen/sessionstore/ZenSessionManager.sys.mjs:814` (Q2088): the
// sync-id grouping of the collect flow — Map semantics with
// first-insertion order preserved. Probe b353_probe.js C1-C13. The
// composition siblings should_collect_tab (Q2085) and
// is_better_tab_data (Q2087) are name-only (the B348 lesson).
use rewritten_rust::zen::sessionstore::zen_session_manager::{
    collect_used_tabs_from_windows, CollectedTabParts, StateWindowParts, TabDataParts,
};

fn mk_tab(id: Option<&str>, url: Option<&str>) -> CollectedTabParts {
    CollectedTabParts {
        zen_sync_id: id.map(String::from),
        parts: TabDataParts {
            zen_is_empty: false,
            group_id: false,
            // The host-extracted truthiness of the raw id: falsy
            // includes the empty string.
            zen_sync_id: id.map_or(false, |s| !s.is_empty()),
            split_view_id: false,
            entry_urls: vec![url.map(String::from)],
            zen_is_active_tab: false,
        },
    }
}

fn mk_window(tabs: Option<Vec<CollectedTabParts>>) -> StateWindowParts {
    StateWindowParts {
        // The carrier's elements are Option (the :822 missing-element
        // leg); the helper wraps the simple vec.
        tabs: tabs.map(|tabs| tabs.into_iter().map(Some).collect()),
        folders: None,
        split_view_data: None,
        groups: None,
        spaces: None,
    }
}

fn ids(list: &[CollectedTabParts]) -> Vec<String> {
    list.iter()
        .map(|t| t.zen_sync_id.clone().unwrap_or_else(|| "undef".to_string()))
        .collect()
}

fn url_of(t: &CollectedTabParts) -> Option<String> {
    t.parts.entry_urls.first().and_then(|u| u.clone())
}

#[test]
fn unit_empty_windows() {
    // C1 — no windows: the empty result.
    assert!(collect_used_tabs_from_windows(&[]).is_empty());
}

#[test]
fn edge_falsy_tabs_leg() {
    // C2 — the `|| []` leg (:821): None tabs iterate nothing.
    let windows = [
        mk_window(None),
        mk_window(Some(Vec::new())),
        mk_window(None),
    ];
    assert!(collect_used_tabs_from_windows(&windows).is_empty());
}

#[test]
fn unit_sync_id_passes() {
    // C3 — a sync-id tab passes via the gh-12152 short-circuit.
    let windows = [mk_window(Some(vec![mk_tab(Some("s1"), Some("http://x"))]))];
    assert_eq!(ids(&collect_used_tabs_from_windows(&windows)), ["s1"]);
}

#[test]
fn unit_guard_skips_empty_nogroup() {
    // C4 — the guard (zenIsEmpty && !groupId) skips EVEN with a sync
    // id (:822 — the guard PRECEDES the gh-12152 line).
    let mut tab = mk_tab(Some("s2"), Some("http://x"));
    tab.parts.zen_is_empty = true;
    let windows = [mk_window(Some(vec![tab]))];
    assert!(collect_used_tabs_from_windows(&windows).is_empty());
}

#[test]
fn edge_groupid_guard_pass() {
    // C5 — a truthy groupId passes the guard: collected despite blank.
    let mut tab = mk_tab(Some("s3"), Some("about:blank"));
    tab.parts.zen_is_empty = true;
    tab.parts.group_id = true;
    let windows = [mk_window(Some(vec![tab]))];
    assert_eq!(ids(&collect_used_tabs_from_windows(&windows)), ["s3"]);
}

#[test]
fn behavioral_replace_blank_by_nonblank() {
    // C6/C6b — same key: the NON-blank candidate replaces the blank
    // kept one (the gh-14004 blankness-mismatch leg).
    let windows = [mk_window(Some(vec![
        mk_tab(Some("s4"), Some("about:blank")),
        mk_tab(Some("s4"), Some("http://y")),
    ]))];
    let out = collect_used_tabs_from_windows(&windows);
    assert_eq!(ids(&out), ["s4"]);
    assert_eq!(out.len(), 1);
    assert_eq!(url_of(&out[0]).as_deref(), Some("http://y"));
}

#[test]
fn behavioral_insertion_order_kept() {
    // C7 — the Map position rule: k1 stays FIRST even when its value
    // is replaced by a later candidate.
    let windows = [mk_window(Some(vec![
        mk_tab(Some("k1"), Some("about:blank")),
        mk_tab(Some("k2"), Some("http://b")),
        mk_tab(Some("k3"), Some("http://c")),
        mk_tab(Some("k1"), Some("http://a")),
    ]))];
    assert_eq!(
        ids(&collect_used_tabs_from_windows(&windows)),
        ["k1", "k2", "k3"]
    );
}

#[test]
fn edge_undef_key_collected() {
    // C8 — undefined sync id + NON-blank tab: collected under the
    // undefined key (!!undefined false, !blank true).
    let windows = [mk_window(Some(vec![mk_tab(None, Some("http://z"))]))];
    assert_eq!(ids(&collect_used_tabs_from_windows(&windows)), ["undef"]);
}

#[test]
fn edge_undef_blank_skipped() {
    // C8b — undefined sync id + BLANK tab + no groupId: NOT collected
    // (!!undefined false && !blank false).
    let windows = [mk_window(Some(vec![mk_tab(None, Some("about:blank"))]))];
    assert!(collect_used_tabs_from_windows(&windows).is_empty());
}

#[test]
fn behavioral_undef_key_collision() {
    // C9 — the undefined key COLLIDES with every other undefined-key
    // tab (SameValueZero): the active candidate wins.
    let mut second = mk_tab(None, Some("http://b"));
    second.parts.zen_is_active_tab = true;
    let windows = [mk_window(Some(vec![
        mk_tab(None, Some("http://a")),
        second,
    ]))];
    let out = collect_used_tabs_from_windows(&windows);
    assert_eq!(out.len(), 1);
    assert_eq!(url_of(&out[0]).as_deref(), Some("http://b"));
}

#[test]
fn behavioral_cross_window_dedup() {
    // C10 — CROSS-WINDOW dedup by sync id (the :817-820 comment
    // intent): the active candidate from window 2 wins.
    let mut second = mk_tab(Some("s5"), Some("http://two"));
    second.parts.zen_is_active_tab = true;
    let windows = [
        mk_window(Some(vec![mk_tab(Some("s5"), Some("http://one"))])),
        mk_window(Some(vec![second])),
    ];
    let out = collect_used_tabs_from_windows(&windows);
    assert_eq!(out.len(), 1);
    assert_eq!(url_of(&out[0]).as_deref(), Some("http://two"));
}

#[test]
fn edge_both_blank_active_leg() {
    // C11 — equal blankness (both blank), same key: the CANDIDATE's
    // _zenIsActiveTab decides; an inactive candidate does NOT
    // replace (the gh-14004 equal-blankness leg).
    let windows = [mk_window(Some(vec![
        mk_tab(Some("s6"), Some("about:blank")),
        mk_tab(Some("s6"), Some("about:home")),
    ]))];
    let out = collect_used_tabs_from_windows(&windows);
    assert_eq!(out.len(), 1);
    assert_eq!(url_of(&out[0]).as_deref(), Some("about:blank"));
}

#[test]
fn edge_empty_window_skipped() {
    // C12 — a window without the tabs field (None) between two real
    // windows: skipped, order preserved.
    let windows = [
        mk_window(Some(vec![mk_tab(Some("m1"), Some("http://1"))])),
        mk_window(None),
        mk_window(Some(vec![mk_tab(Some("m2"), Some("http://2"))])),
    ];
    assert_eq!(ids(&collect_used_tabs_from_windows(&windows)), ["m1", "m2"]);
}

#[test]
fn unit_missing_element_skips() {
    // The :822 `!tabData` leg: a missing array element skips exactly
    // like the original (the faithful Option-element carrier — the
    // Q2085 None leg).
    let windows = [StateWindowParts {
        tabs: Some(vec![None, Some(mk_tab(Some("e1"), Some("http://x"))), None]),
        folders: None,
        split_view_data: None,
        groups: None,
        spaces: None,
    }];
    assert_eq!(ids(&collect_used_tabs_from_windows(&windows)), ["e1"]);
}

#[test]
fn purity_deterministic() {
    // C13 — identical inputs give identical trajectories (x2).
    let mk = || {
        vec![
            mk_window(Some(vec![
                mk_tab(Some("p1"), Some("http://p")),
                mk_tab(Some("p1"), Some("about:blank")),
            ])),
            mk_window(Some(vec![mk_tab(Some("p2"), Some("about:newtab"))])),
        ]
    };
    let first = ids(&collect_used_tabs_from_windows(&mk()));
    let second = ids(&collect_used_tabs_from_windows(&mk()));
    assert_eq!(first, second);
    assert_eq!(first, ["p1", "p2"]);
}

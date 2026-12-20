// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `initialize_workspace_bookmarks` —
// zen/spaces/manager_getters.rs (B403). Pins from probe b403_probe.js
// 89/89 (III1-III8; Node v24 host-language reimplementation; NOT
// original-code runs). The gate order: privateWindowOrDisabled FIRST,
// then cache-presence; the fetch starts BOTH seams before the await
// (guids FIRST — the Promise.all argument order; the async models as
// the sequential chain — the observer_function Q2633 precedent).
use rewritten_rust::zen::spaces::initialize_workspace_bookmarks;
use rewritten_rust::zen::spaces::{BookmarksInitOutcome, WorkspaceBookmarksCache};
use std::cell::RefCell;

#[test]
fn unit_private_window_empty_cache() {
    // III1: privateWindowOrDisabled → the PrivateWindowEmpty leg; the
    // storage seams are NEVER called (III1b).
    let mut guids_calls = 0;
    let mut ts_calls = 0;
    let r = initialize_workspace_bookmarks(
        true,
        false,
        || {
            guids_calls += 1;
            Vec::new()
        },
        || {
            ts_calls += 1;
            123
        },
    );
    assert_eq!(r, BookmarksInitOutcome::PrivateWindowEmpty);
    assert_eq!(guids_calls, 0);
    assert_eq!(ts_calls, 0);
}

#[test]
fn unit_already_cached_no_write() {
    // III2: the cache is present → the AlreadyCached leg; the seams are
    // NOT called (III2b) and the cache is untouched.
    let calls = std::cell::RefCell::new(0);
    let r = initialize_workspace_bookmarks(
        false,
        true,
        || {
            *calls.borrow_mut() += 1;
            Vec::new()
        },
        || {
            *calls.borrow_mut() += 1;
            0
        },
    );
    assert_eq!(r, BookmarksInitOutcome::AlreadyCached);
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_fetch_both_seams_cache_values() {
    // III3: no cache → BOTH seams fire; the Fetched outcome carries the
    // values (guids + timestamp).
    let guids = vec![
        ("wsA".to_string(), vec!["g1".to_string(), "g2".to_string()]),
        ("wsB".to_string(), Vec::new()),
    ];
    let r = initialize_workspace_bookmarks(false, false, || guids.clone(), || 999);
    assert_eq!(
        r,
        BookmarksInitOutcome::Fetched(WorkspaceBookmarksCache {
            bookmarks: guids,
            last_change_timestamp: 999,
        })
    );
}

#[test]
fn unit_fetch_call_order_guids_first() {
    // III4a/b: the seam START order — guids FIRST, ts SECOND (the
    // Promise.all argument order; the Rust struct fields evaluate in
    // written order).
    let order = RefCell::new(Vec::<&str>::new());
    initialize_workspace_bookmarks(
        false,
        false,
        || {
            order.borrow_mut().push("guids");
            Vec::new()
        },
        || {
            order.borrow_mut().push("ts");
            0
        },
    );
    assert_eq!(*order.borrow(), vec!["guids", "ts"]);
}

#[test]
fn unit_private_gate_wins_over_cache() {
    // III7: the GATE ORDER — privateWindowOrDisabled is checked FIRST
    // (it wins even when a cache is present; the cache would be
    // overwritten with the empty shape).
    let r = initialize_workspace_bookmarks(true, true, || Vec::new(), || 5);
    assert_eq!(r, BookmarksInitOutcome::PrivateWindowEmpty);
}

#[test]
fn unit_cache_truthy_empty_contents() {
    // III6: the cache-presence check is a PRESENCE check — a cache with
    // empty contents is STILL truthy → AlreadyCached (the seams silent).
    let calls = std::cell::RefCell::new(0);
    let r = initialize_workspace_bookmarks(
        false,
        true, // the host passes the presence of { bookmarks: {}, ts: 0 }
        || {
            *calls.borrow_mut() += 1;
            Vec::new()
        },
        || {
            *calls.borrow_mut() += 1;
            0
        },
    );
    assert_eq!(r, BookmarksInitOutcome::AlreadyCached);
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_timestamp_passthrough_zero() {
    // III8: the timestamp is a RAW passthrough — 0 stays 0 (the
    // parseInt-||-0 in getLastChangeTimestamp is host-side).
    let r = initialize_workspace_bookmarks(false, false, || Vec::new(), || 0);
    assert_eq!(
        r,
        BookmarksInitOutcome::Fetched(WorkspaceBookmarksCache {
            bookmarks: Vec::new(),
            last_change_timestamp: 0,
        })
    );
}

#[test]
fn unit_fetch_entries_order_preserved() {
    // The B382 entries convention: the slice preserves the seam's ORDER
    // (no sorting quirk — the GROUP BY result order is host-side).
    let guids = vec![
        ("z-ws".to_string(), vec!["g1".to_string()]),
        ("a-ws".to_string(), vec!["g2".to_string()]),
    ];
    let r = initialize_workspace_bookmarks(false, false, || guids.clone(), || 1);
    let BookmarksInitOutcome::Fetched(cache) = r else {
        panic!("expected Fetched");
    };
    let entries: Vec<&str> = cache.bookmarks.iter().map(|(u, _)| u.as_str()).collect();
    assert_eq!(entries, vec!["z-ws", "a-ws"]); // seam order, NOT sorted
}

#[test]
fn behavioral_outcome_variants_distinguishable() {
    // The three legs are distinguishable outcomes (the cache-write the
    // port models — the JS returns undefined on all three).
    let private = initialize_workspace_bookmarks(true, false, || Vec::new(), || 0);
    let cached = initialize_workspace_bookmarks(false, true, || Vec::new(), || 0);
    let fetched = initialize_workspace_bookmarks(false, false, || Vec::new(), || 0);
    assert_ne!(private, cached);
    assert_ne!(cached, fetched);
    assert_ne!(private, fetched);
}

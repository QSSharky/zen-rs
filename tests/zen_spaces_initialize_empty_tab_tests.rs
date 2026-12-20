// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `initialize_empty_tab` —
// zen/spaces/manager_getters.rs (B403). Pins from probe b403_probe.js
// 89/89 (I1-I7; Node v24 host-language reimplementation; NOT
// original-code runs). The outcome is the CHOSEN tab identity (both
// JS legs assign _emptyTab — the assignment is host-side).
use rewritten_rust::zen::spaces::initialize_empty_tab;
use rewritten_rust::zen::spaces::{EmptyTabCandidate, EmptyTabOptions};
use std::cell::RefCell;

fn cand(id: u64, has_attr: bool, pinned: bool) -> EmptyTabCandidate {
    EmptyTabCandidate {
        id,
        has_zen_empty_tab: has_attr,
        pinned,
    }
}

#[test]
fn unit_found_matching_tab_returns_id() {
    // I1a: the scan finds the unpinned zen-empty-tab tab → the FOUND
    // identity; the creation seam NEVER fires (I1d).
    let tabs = [cand(1, false, false), cand(2, true, false)];
    let logs = RefCell::new(Vec::new());
    let mut created = 0;
    let r = initialize_empty_tab(
        &tabs,
        |m| logs.borrow_mut().push(m.to_string()),
        |_url, _opts| {
            created += 1;
            99
        },
    );
    assert_eq!(r, 2);
    assert_eq!(created, 0);
    assert_eq!(logs.borrow().len(), 1);
}

#[test]
fn unit_log_message_verbatim() {
    // I1c: the VERBATIM message "Found existing empty tab from session
    // store!" — the seam receives EXACTLY that string.
    let tabs = [cand(7, true, false)];
    let received = RefCell::new(String::new());
    initialize_empty_tab(
        &tabs,
        |m| *received.borrow_mut() = m.to_string(),
        |_url, _opts| 0,
    );
    assert_eq!(
        *received.borrow(),
        "Found existing empty tab from session store!"
    );
}

#[test]
fn unit_pinned_match_skipped_next_wins() {
    // I2: attribute present but PINNED → skipped; the scan continues
    // and the FIRST UNPINNED match wins.
    let tabs = [cand(3, true, true), cand(4, true, false)];
    let r = initialize_empty_tab(&tabs, |_| {}, |_url, _opts| 77);
    assert_eq!(r, 4);
}

#[test]
fn unit_attribute_absent_not_consulted() {
    // I6 (port-side mirror of the && short-circuit): a tab WITHOUT the
    // attribute never matches even when pinned is false — the scan
    // passes it through to the creation path.
    let tabs = [cand(5, false, false), cand(6, false, true)];
    let r = initialize_empty_tab(&tabs, |_| {}, |_url, _opts| 42);
    assert_eq!(r, 42); // creation — no match found
}

#[test]
fn edge_empty_tabs_list_creation() {
    // I4: the empty snapshot → the creation path.
    let r = initialize_empty_tab(&[], |_| {}, |_url, _opts| 55);
    assert_eq!(r, 55);
}

#[test]
fn unit_creation_url_verbatim() {
    // I5a: the VERBATIM "about:blank" url reaches the seam.
    let received = RefCell::new(String::new());
    initialize_empty_tab(
        &[],
        |_| {},
        |url, _opts| {
            *received.borrow_mut() = url.to_string();
            0
        },
    );
    assert_eq!(*received.borrow(), "about:blank");
}

#[test]
fn unit_creation_options_verbatim() {
    // I5b: ALL six option members VERBATIM (the port builds the
    // object — the B115/B118 literal precedent).
    let received = RefCell::new(Option::<EmptyTabOptions>::None);
    initialize_empty_tab(
        &[],
        |_| {},
        |_url, opts| {
            *received.borrow_mut() = Some(opts);
            0
        },
    );
    let opts = received.borrow().clone().expect("options captured");
    assert!(opts.in_background);
    assert_eq!(opts.user_context_id, 0);
    assert!(opts.for_zen_empty_tab);
    assert!(opts.skip_animation);
    assert!(opts.skip_background_notify);
    assert!(opts.bulk_ordered_open);
}

#[test]
fn unit_no_log_on_creation_path() {
    // I3b: the creation path does NOT log.
    let logs = RefCell::new(0);
    initialize_empty_tab(
        &[cand(8, false, false)],
        |_| {
            *logs.borrow_mut() += 1;
        },
        |_url, _opts| 0,
    );
    assert_eq!(*logs.borrow(), 0);
}

#[test]
fn behavioral_first_match_wins_scan_order() {
    // I5 (scan order): the FIRST qualifying tab wins even when later
    // tabs would also qualify; tabs after the match are not needed.
    let tabs = [
        cand(10, false, false),
        cand(11, true, false),
        cand(12, true, false),
    ];
    let r = initialize_empty_tab(&tabs, |_| {}, |_url, _opts| 66);
    assert_eq!(r, 11);
}

#[test]
fn behavioral_match_after_nonmatching_scan_continues() {
    // I7: the match at position 2 — the scan continues past the
    // non-matching tabs and RETURNS at the match.
    let tabs = [
        cand(20, false, true),
        cand(21, true, true),
        cand(22, true, false),
    ];
    let r = initialize_empty_tab(&tabs, |_| {}, |_url, _opts| 0);
    assert_eq!(r, 22);
}

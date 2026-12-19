// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `onDownloadAdded(download,
// { insertBefore } = {})` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:156-164`
// (Q1539): the download-adder (the downloads lifecycle family).
// Pins from probe b320_probe.js (32/32 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::library::sections::downloads_lifecycle::on_download_added;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_absent_insert_before_pushes() {
    // DA1: the insertBefore ABSENT (None) — the PUSH path + the
    // schedule tail.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_download_added(
        &[5, 6],
        9,
        None,
        |_: u64| calls.borrow_mut().push("push"),
        |_: usize, _: u64| calls.borrow_mut().push("splice"),
        || calls.borrow_mut().push("sched"),
    );
    assert_eq!(calls.borrow().as_slice(), ["push", "sched"]);
}

#[test]
fn unit_found_splices_at_index() {
    // DA2: the insertBefore FOUND at position 1 — the SPLICE leg
    // with the index.
    let seen = RefCell::new(Vec::<(usize, u64)>::new());
    on_download_added(
        &[5, 6],
        9,
        Some(6),
        |_: u64| {},
        |i: usize, d: u64| seen.borrow_mut().push((i, d)),
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), [(1usize, 9u64)]);
}

#[test]
fn unit_not_found_pushes() {
    // DA3: the insertBefore present but NOT in the list — the
    // indexOf sentinel (-1) CONVERGES with the absent case: PUSH.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_download_added(
        &[5, 6],
        9,
        Some(77),
        |_: u64| calls.borrow_mut().push("push"),
        |_: usize, _: u64| calls.borrow_mut().push("splice"),
        || calls.borrow_mut().push("sched"),
    );
    assert_eq!(calls.borrow().as_slice(), ["push", "sched"]);
}

#[test]
fn unit_zero_insert_before_falsy_pushes() {
    // DA4 QUIRK: the insertBefore handle 0 is FALSY (the JS
    // truthiness gate) — the PUSH path runs even when the list
    // HOLDS a 0 (the search is skipped entirely).
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_download_added(
        &[0, 5],
        9,
        Some(0),
        |_: u64| calls.borrow_mut().push("push"),
        |_: usize, _: u64| calls.borrow_mut().push("splice"),
        || calls.borrow_mut().push("sched"),
    );
    assert_eq!(calls.borrow().as_slice(), ["push", "sched"]);
}

#[test]
fn unit_download_verbatim_both_branches() {
    // DA5: the download handle rides VERBATIM into both branches.
    let seen = RefCell::new(Vec::<u64>::new());
    on_download_added(
        &[1],
        0,
        None,
        |d: u64| seen.borrow_mut().push(d),
        |_: usize, d: u64| seen.borrow_mut().push(d),
        || {},
    );
    on_download_added(
        &[1],
        8,
        Some(1),
        |d: u64| seen.borrow_mut().push(d),
        |_: usize, d: u64| seen.borrow_mut().push(d),
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), [0u64, 8u64]);
}

#[test]
fn unit_schedule_once_after_list_op() {
    // DA6: the schedule fires EXACTLY ONCE, AFTER the list op.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_download_added(
        &[1],
        9,
        None,
        |_: u64| calls.borrow_mut().push("push"),
        |_: usize, _: u64| calls.borrow_mut().push("splice"),
        || calls.borrow_mut().push("sched"),
    );
    assert_eq!(calls.borrow().as_slice(), ["push", "sched"]);
}

#[test]
fn unit_purity_x1000() {
    // DA7: the action is PURE — 1000 identical runs.
    for _ in 0..1000 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        on_download_added(
            &[1],
            9,
            Some(1),
            |_: u64| calls.borrow_mut().push("p"),
            |_: usize, _: u64| calls.borrow_mut().push("s"),
            || calls.borrow_mut().push("q"),
        );
        assert_eq!(calls.borrow().as_slice(), ["s", "q"]);
    }
}

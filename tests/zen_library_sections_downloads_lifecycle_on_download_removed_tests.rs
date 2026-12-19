// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `onDownloadRemoved(download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:170-179`
// (Q1541): the download-remover (the downloads lifecycle family).
// Pins from probe b320_probe.js (32/32 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::library::sections::downloads_lifecycle::on_download_removed;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_found_splices_no_hide_when_menu_differs() {
    // DR1: the download FOUND — the splice fires; the menuDownload
    // does NOT match — the hide leg skips; the schedule fires.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_download_removed(
        &[5, 6],
        6,
        |_: usize| calls.borrow_mut().push("splice"),
        Some(33),
        Some(44),
        |_: u64| calls.borrow_mut().push("hide"),
        || calls.borrow_mut().push("sched"),
    );
    assert_eq!(calls.borrow().as_slice(), ["splice", "sched"]);
}

#[test]
fn unit_not_found_no_splice_schedule_fires() {
    // DR2: the download NOT found — the GUARD skips the splice;
    // the schedule STILL fires.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_download_removed(
        &[5, 6],
        9,
        |_: usize| calls.borrow_mut().push("splice"),
        Some(33),
        Some(44),
        |_: u64| calls.borrow_mut().push("hide"),
        || calls.borrow_mut().push("sched"),
    );
    assert_eq!(calls.borrow().as_slice(), ["sched"]);
}

#[test]
fn unit_match_hides_menu() {
    // DR3: the menuDownload === download + the menu present — the
    // hide leg fires with the menu handle VERBATIM.
    let seen = RefCell::new(Vec::<u64>::new());
    on_download_removed(
        &[5],
        5,
        |_: usize| {},
        Some(5),
        Some(44),
        |h: u64| seen.borrow_mut().push(h),
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), [44u64]);
}

#[test]
fn unit_match_null_menu_skips_hide() {
    // DR4: the match + the menu ABSENT — the hide leg skips (the
    // optional chain), the schedule STILL fires.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_download_removed(
        &[5],
        5,
        |_: usize| calls.borrow_mut().push("splice"),
        Some(5),
        None,
        |_: u64| calls.borrow_mut().push("hide"),
        || calls.borrow_mut().push("sched"),
    );
    assert_eq!(calls.borrow().as_slice(), ["splice", "sched"]);
}

#[test]
fn unit_null_menu_download_never_matches_zero() {
    // DR5 QUIRK: the menuDownload null NEVER strict-equals a
    // handle — the 0 handle does NOT match the None menuDownload.
    let calls = RefCell::new(Vec::<&'static str>::new());
    on_download_removed(
        &[0],
        0,
        |_: usize| calls.borrow_mut().push("splice"),
        None,
        Some(44),
        |_: u64| calls.borrow_mut().push("hide"),
        || calls.borrow_mut().push("sched"),
    );
    assert_eq!(calls.borrow().as_slice(), ["splice", "sched"]);
}

#[test]
fn unit_schedule_always_once() {
    // DR6: the schedule fires EXACTLY ONCE in every branch.
    let n = RefCell::new(0usize);
    on_download_removed(
        &[1],
        1,
        |_: usize| {},
        Some(1),
        Some(2),
        |_: u64| {},
        || *n.borrow_mut() += 1,
    );
    on_download_removed(
        &[1],
        2,
        |_: usize| {},
        Some(1),
        None,
        |_: u64| {},
        || *n.borrow_mut() += 1,
    );
    assert_eq!(*n.borrow(), 2);
}

#[test]
fn unit_purity_x1000() {
    // DR7: the action is PURE — 1000 identical runs.
    for _ in 0..1000 {
        let calls = RefCell::new(Vec::<&'static str>::new());
        on_download_removed(
            &[5],
            5,
            |_: usize| calls.borrow_mut().push("sp"),
            Some(5),
            Some(4),
            |_: u64| calls.borrow_mut().push("h"),
            || calls.borrow_mut().push("q"),
        );
        assert_eq!(calls.borrow().as_slice(), ["sp", "h", "q"]);
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#isActionShown(action, download)`
// — `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:488-499`
// (Q1570): the menu-action visibility switch (the downloads
// row-helper family). Pins from probe b321_probe.js (36/36 — Node
// v24 host-language reimplementation).
use rewritten_rust::zen::library::sections::downloads_lifecycle::is_action_shown;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_pause_branch() {
    // IA1: "pause" answers !stopped (both stopped states).
    assert!(!is_action_shown("pause", 1, true, false, false, |_| true));
    assert!(is_action_shown("pause", 1, false, false, false, |_| true));
}

#[test]
fn unit_resume_conjunction() {
    // IA2: "resume" — the conjunction needs BOTH fields.
    assert!(is_action_shown("resume", 1, false, true, true, |_| false));
    assert!(!is_action_shown("resume", 1, false, true, false, |_| false));
    assert!(!is_action_shown("resume", 1, false, false, true, |_| false));
}

#[test]
fn unit_unblock_delegates_verbatim() {
    // IA3: "unblock" — the isBlocked leg receives the handle
    // VERBATIM and its answer rides through.
    let seen = RefCell::new(Vec::<u64>::new());
    let r = is_action_shown("unblock", 7, false, false, false, |h: u64| {
        seen.borrow_mut().push(h);
        true
    });
    assert!(r);
    assert_eq!(seen.borrow().as_slice(), [7u64]);
}

#[test]
fn unit_default_unknown_action_true() {
    // IA4: ANY other action string — the JS default — TRUE (the
    // open/copy/show family AND the unknown alike).
    assert!(is_action_shown("open", 1, true, true, false, |_| false));
    assert!(is_action_shown("", 1, true, true, true, |_| false));
}

#[test]
fn unit_is_blocked_only_on_unblock() {
    // IA5: the isBlocked leg fires ONLY on the "unblock" branch.
    let n = RefCell::new(0usize);
    is_action_shown("pause", 1, false, false, false, |_: u64| {
        *n.borrow_mut() += 1;
        true
    });
    is_action_shown("resume", 1, false, true, true, |_: u64| {
        *n.borrow_mut() += 1;
        true
    });
    assert_eq!(*n.borrow(), 0);
    is_action_shown("unblock", 1, false, false, false, |_: u64| {
        *n.borrow_mut() += 1;
        true
    });
    assert_eq!(*n.borrow(), 1);
}

#[test]
fn unit_case_sensitive_actions() {
    // IA5 complement: the JS switch is CASE-SENSITIVE — "Pause"
    // is NOT "pause" -> the default TRUE.
    assert!(is_action_shown("Pause", 1, true, false, false, |_| false));
    assert!(is_action_shown("RESUME", 1, false, true, true, |_| false));
}

#[test]
fn unit_purity_x1000() {
    // IA6: the switch is PURE — 1000 identical runs.
    for _ in 0..1000 {
        assert!(!is_action_shown("pause", 1, true, false, false, |_| true));
        assert!(is_action_shown("whatever", 1, false, false, false, |_| {
            false
        }));
    }
}

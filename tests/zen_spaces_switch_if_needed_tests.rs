// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `switch_if_needed` —
// zen/spaces/manager_getters.rs (B405); original
// src/zen/spaces/ZenSpaceManager.mjs:3603-3606 (Q2786). Pins from
// probe b405_probe.js 53/53 (SI1-SI7; Node v24 host-language
// reimplementation; NOT original-code runs). Resolve-then-forward:
// getTabForBrowser(browser) → switchTabIfNeeded(tab). QUIRKS
// (recorded, NOT fixed): (1) a NULL tab is forwarded AS-IS (the
// guard lives inside switchTabIfNeeded — Q2787 DONE); (2) the
// switchTabIfNeeded answer is DISCARDED (no return).
use rewritten_rust::zen::spaces::switch_if_needed;
use std::cell::RefCell;

type Log = RefCell<Vec<String>>;

#[test]
fn unit_browser_forwarded_verbatim() {
    // SI1: getTabForBrowser receives the EXACT browser handle.
    let log = Log::new(Vec::new());
    switch_if_needed(
        42,
        |browser| {
            log.borrow_mut().push(format!("resolve:{browser}"));
            Some(7)
        },
        |_| {},
    );
    assert_eq!(*log.borrow(), vec!["resolve:42"]);
}

#[test]
fn unit_tab_forwarded_to_switch() {
    // SI2: switchTabIfNeeded receives the resolved tab.
    let seen = RefCell::new(Vec::new());
    switch_if_needed(42, |_| Some(7), |tab| seen.borrow_mut().push(tab));
    assert_eq!(*seen.borrow(), vec![Some(7)]);
}

#[test]
fn unit_each_sees_exactly_once_in_order() {
    // SI3/SI4: both seams fire EXACTLY ONCE, in order
    // (resolve → switch — the leg-log witness).
    let log = Log::new(Vec::new());
    switch_if_needed(
        42,
        |_| {
            log.borrow_mut().push("resolve".to_string());
            Some(7)
        },
        |_| {
            log.borrow_mut().push("switch".to_string());
        },
    );
    assert_eq!(*log.borrow(), vec!["resolve", "switch"]);
}

#[test]
fn unit_null_tab_forwarded_as_is() {
    // SI6 (QUIRK 1): a NULL tab (None) is forwarded AS-IS — the
    // guard lives INSIDE switchTabIfNeeded (Q2787), not here.
    let seen = RefCell::new(Vec::new());
    switch_if_needed(42, |_| None, |tab| seen.borrow_mut().push(tab));
    assert_eq!(*seen.borrow(), vec![None]);
}

#[test]
fn unit_zero_browser_forwarded() {
    // SI1b: the handle domain includes 0 — forwarded verbatim.
    let log = Log::new(Vec::new());
    switch_if_needed(
        0,
        |browser| {
            log.borrow_mut().push(format!("resolve:{browser}"));
            None
        },
        |_| {},
    );
    assert_eq!(*log.borrow(), vec!["resolve:0"]);
}

#[test]
fn unit_answer_discarded_no_return_value() {
    // SI7 (QUIRK 2): the port returns NOTHING — the JS has no
    // return statement; the switchTabIfNeeded answer is discarded.
    // (Compile-level witness: the call below yields ().)
    let log = Log::new(Vec::new());
    switch_if_needed(
        42,
        |_| Some(7),
        |_| {
            log.borrow_mut().push("switch".to_string());
        },
    );
    assert_eq!(*log.borrow(), vec!["switch"]);
}

#[test]
fn unit_purity_repeated_calls_stable() {
    // Purity: two identical calls → identical leg logs (the port is
    // a pure dispatcher — the seams are deterministic).
    let log1 = Log::new(Vec::new());
    let log2 = Log::new(Vec::new());
    for log in [&log1, &log2] {
        switch_if_needed(
            42,
            |_| {
                log.borrow_mut().push("resolve".to_string());
                Some(7)
            },
            |_| {
                log.borrow_mut().push("switch".to_string());
            },
        );
    }
    assert_eq!(*log1.borrow(), *log2.borrow());
    assert_eq!(*log1.borrow(), vec!["resolve", "switch"]);
}

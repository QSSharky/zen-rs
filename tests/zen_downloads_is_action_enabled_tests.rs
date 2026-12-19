// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#isActionEnabled(action, download)` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:501`
// (Q1571 — size 24): the eight-case action-enabled gate. Citation:
// ZenLibraryDownloadsSection.mjs:501 — the queue row Q1571 (own
// line, exact, no range). Pins from probe b334_probe.js 50/50
// (Node v24 host-language reimplementation; NOT original-code
// runs). SIBLING: is_action_shown (Q1570 — downloads_lifecycle.rs).
use rewritten_rust::zen::library::sections::downloads::{
    is_action_enabled, DownloadSourceUriState, DownloadsActionEnabledState,
};
use std::cell::RefCell;

fn state(
    has_partial_data: bool,
    error: bool,
    stopped: bool,
    cleared: bool,
) -> DownloadsActionEnabledState {
    DownloadsActionEnabledState {
        has_partial_data,
        error,
        stopped,
        source: DownloadSourceUriState {
            is_data_uri_cleared: cleared,
        },
    }
}

// E1: pause — the && conjunction truth table (t/f → true; f/any →
// false; t/t → false).
#[test]
fn gate_pause_conjunction() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    assert!(is_action_enabled(
        "pause",
        77,
        state(true, false, true, false),
        |d| {
            order.borrow_mut().push(format!("hasFile:{d}"));
            true
        },
        |d| {
            order.borrow_mut().push(format!("isBlocked:{d}"));
            true
        },
    ));
    assert!(!is_action_enabled(
        "pause",
        77,
        state(false, true, true, false),
        |d| {
            order.borrow_mut().push(format!("hasFile:{d}"));
            true
        },
        |d| {
            order.borrow_mut().push(format!("isBlocked:{d}"));
            true
        },
    ));
    assert!(order.borrow().is_empty()); // the pause branch fires NO legs
}

// E2: resume — the negated error only.
#[test]
fn gate_resume_negated_error() {
    assert!(is_action_enabled(
        "resume",
        77,
        state(false, false, true, false),
        no_leg,
        no_leg
    ));
    assert!(!is_action_enabled(
        "resume",
        77,
        state(true, true, true, false),
        no_leg,
        no_leg
    ));
}

fn no_leg(_d: u64) -> bool {
    false
}

// E3: the open/copy/show fall-through group — ONE shared body,
// the hasFile leg ONCE.
#[test]
fn gate_fallthrough_group() {
    for action in ["open", "copy", "show"] {
        let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
        let out = is_action_enabled(
            action,
            77,
            state(false, false, true, false),
            |d| {
                order.borrow_mut().push(format!("hasFile:{d}"));
                true
            },
            |d| {
                order.borrow_mut().push(format!("isBlocked:{d}"));
                true
            },
        );
        assert!(out);
        assert_eq!(order.borrow().clone(), vec!["hasFile:77".to_string()]);
    }
}

// E4: copy-link — the negated nested member; hasFile NEVER fires.
#[test]
fn gate_copy_link_nested_member() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    assert!(is_action_enabled(
        "copy-link",
        77,
        state(false, false, true, false),
        |d| {
            order.borrow_mut().push(format!("hasFile:{d}"));
            true
        },
        no_leg,
    ));
    assert!(!is_action_enabled(
        "copy-link",
        77,
        state(false, false, true, true),
        |d| {
            order.borrow_mut().push(format!("hasFile:{d}"));
            true
        },
        no_leg,
    ));
    assert!(order.borrow().is_empty());
}

// E5: unblock — the isBlocked leg ONLY (hasFile silent).
#[test]
fn gate_unblock_leg() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let out = is_action_enabled(
        "unblock",
        77,
        state(false, false, true, false),
        |d| {
            order.borrow_mut().push(format!("hasFile:{d}"));
            true
        },
        |d| {
            order.borrow_mut().push(format!("isBlocked:{d}"));
            true
        },
    );
    assert!(out);
    assert_eq!(order.borrow().clone(), vec!["isBlocked:77".to_string()]);
}

// E6: delete — the || chain; hasFile fires FIRST (left-to-right).
#[test]
fn gate_delete_or_chain() {
    // hasFile true → the chain short-circuits (true).
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    assert!(is_action_enabled(
        "delete",
        77,
        state(false, false, true, false),
        |d| {
            order.borrow_mut().push(format!("hasFile:{d}"));
            true
        },
        no_leg,
    ));
    assert_eq!(order.borrow().clone(), vec!["hasFile:77".to_string()]);
    // hasFile false + stopped false → true (the second operand).
    let order2: RefCell<Vec<String>> = RefCell::new(Vec::new());
    assert!(is_action_enabled(
        "delete",
        77,
        state(false, false, false, false),
        |d| {
            order2.borrow_mut().push(format!("hasFile:{d}"));
            false
        },
        no_leg,
    ));
    assert_eq!(order2.borrow().clone(), vec!["hasFile:77".to_string()]);
}

// E7: the DEFAULT — unknown/empty action answers TRUE, zero legs.
#[test]
fn gate_default_true_silent() {
    for action in ["", "nope", "OPEN"] {
        let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
        assert!(is_action_enabled(
            action,
            77,
            state(false, false, true, false),
            |d| {
                order.borrow_mut().push(format!("hasFile:{d}"));
                true
            },
            |d| {
                order.borrow_mut().push(format!("isBlocked:{d}"));
                true
            },
        ));
        assert!(order.borrow().is_empty());
    }
}

// E8: the hasFile leg fires ONLY on open/copy/show/delete —
// pause/resume/copy-link/unblock stay silent (witnessed inline in
// E1/E2/E4/E5; the positive witnesses pinned here).
#[test]
fn gate_leg_scope() {
    let order: RefCell<Vec<String>> = RefCell::new(Vec::new());
    is_action_enabled(
        "delete",
        5,
        state(true, false, true, false),
        |d| {
            order.borrow_mut().push(format!("hasFile:{d}"));
            true
        },
        no_leg,
    );
    assert_eq!(order.borrow().clone(), vec!["hasFile:5".to_string()]);
}

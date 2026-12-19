// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B358 (2026-12-19): backs queue Q3210 isSelectableText — original
// src/zen/window-drag/actors/ZenWindowDragChild.sys.mjs:264. Ground
// truth: probe b358_probe.js 23/23 (pins I1-I10). The screen-point
// sibling (Q3202) is name-only (the B348 self-citation discipline).
#![forbid(unsafe_code)]

use rewritten_rust::zen::window_drag::actors::child::is_selectable_text;
use std::cell::RefCell;

#[test]
fn behavioral_null_short_circuit() {
    // I1 — the short-circuit: parent None -> true, seam ZERO calls
    // (the JS `!parent || ...` leg — getComputedStyle never runs).
    let calls = RefCell::new(0usize);
    let out = is_selectable_text(None, |_| {
        *calls.borrow_mut() += 1;
        "auto".to_string()
    });
    assert!(out);
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_auto_true() {
    // I2 — the Some path: seam runs, "auto" -> true.
    let calls = RefCell::new(0usize);
    let out = is_selectable_text(Some(7), |_| {
        *calls.borrow_mut() += 1;
        "auto".to_string()
    });
    assert!(out);
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn unit_none_false() {
    // I3 — the "none" leg: false (the VERBATIM lowercase id).
    assert!(!is_selectable_text(Some(7), |_| "none".to_string()));
}

#[test]
fn unit_text_true() {
    // I4 — the "text" leg: true.
    assert!(is_selectable_text(Some(7), |_| "text".to_string()));
}

#[test]
fn unit_case_sensitive() {
    // I5 — VERBATIM case-sensitivity: "None" !== "none" -> true
    // (the STRICT comparison — a case-folding rewrite would
    // DIVERGE from the JS ===).
    assert!(is_selectable_text(Some(7), |_| "None".to_string()));
}

#[test]
fn behavioral_handle_capture() {
    // I6 — the seam RECEIVES the handle (capture proves WHICH —
    // the host can ask getComputedStyle for the RIGHT parent).
    let captured: RefCell<Option<u64>> = RefCell::new(None);
    let _ = is_selectable_text(Some(42), |handle| {
        *captured.borrow_mut() = Some(handle);
        "auto".to_string()
    });
    let got = captured.borrow().clone();
    assert_eq!(got.expect("handle"), 42);
}

#[test]
fn purity_deterministic() {
    // I7 — identical inputs, identical outputs (x2).
    let run = || is_selectable_text(Some(7), |_| "none".to_string());
    assert!(!run());
    assert_eq!(run(), run());
}

#[test]
fn behavioral_single_call() {
    // I8 — single call on the Some path (the seam runs EXACTLY
    // once — no double getComputedStyle).
    let calls = RefCell::new(0usize);
    let _ = is_selectable_text(Some(7), |_| {
        *calls.borrow_mut() += 1;
        "auto".to_string()
    });
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn edge_empty_string() {
    // I9 — the empty-string edge: "" !== "none" -> true.
    assert!(is_selectable_text(Some(7), |_| String::new()));
}

#[test]
fn behavioral_zero_handle() {
    // I10 — Some(0) is a REAL handle: the seam runs with 0 (the
    // port never confuses the handle 0 with None — the JS node is
    // always truthy; recorded).
    let captured: RefCell<Option<u64>> = RefCell::new(None);
    let out = is_selectable_text(Some(0), |handle| {
        *captured.borrow_mut() = Some(handle);
        "auto".to_string()
    });
    assert!(out);
    let got = captured.borrow().clone();
    assert_eq!(got.expect("handle"), 0);
}

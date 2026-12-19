// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B356 (2026-12-19): backs queue Q1789 failureText — original
// src/zen/little-window/ZenLittleWindowChrome.mjs:245. Ground
// truth: probe b356_probe.js 25/25 (pins F1-F11). The sibling
// shortener (Q1817) is name-only (the B348 lesson).
#![forbid(unsafe_code)]

use rewritten_rust::zen::little_window::failure_text;
use std::cell::RefCell;

const PARENTAL_ID: &str = "downloads-state-blocked-parental-controls";
const CANCELED_ID: &str = "downloads-state-canceled";
const FAILED_ID: &str = "downloads-state-failed";

/// Runs the non-blocked path with the given canceled flag;
/// captures the id the closure receives (probe F11).
fn capture_default_id(canceled: bool) -> String {
    let captured: RefCell<Option<String>> = RefCell::new(None);
    let _ = failure_text(false, "b".to_string(), false, canceled, |id| {
        *captured.borrow_mut() = Some(id.to_string());
        "localized".to_string()
    });
    let out = captured.borrow().clone();
    out.expect("id captured")
}

#[test]
fn behavioral_blocked_leg_wins() {
    // F1/F5 — the blocked leg: is_blocked true BEATS parental +
    // canceled; the host-precomputed text returns; download_string
    // NOT called (zero calls — F8).
    let calls = RefCell::new(0usize);
    let out = failure_text(true, "blocked!".to_string(), true, true, |id| {
        *calls.borrow_mut() += 1;
        format!("L({id})")
    });
    assert_eq!(out, "blocked!");
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_parental_id() {
    // F2 — the parental leg: the VERBATIM id travels to the
    // closure.
    assert_eq!(capture_parental_id(), PARENTAL_ID);
}

fn capture_parental_id() -> String {
    let captured: RefCell<Option<String>> = RefCell::new(None);
    let _ = failure_text(false, "b".to_string(), true, false, |id| {
        *captured.borrow_mut() = Some(id.to_string());
        "localized".to_string()
    });
    let out = captured.borrow().clone();
    out.expect("id captured")
}

#[test]
fn unit_canceled_id() {
    // F3 — the canceled leg: canceled true → the canceled id.
    assert_eq!(capture_default_id(true), CANCELED_ID);
}

#[test]
fn unit_failed_id() {
    // F4 — the default leg: canceled false → the failed id.
    assert_eq!(capture_default_id(false), FAILED_ID);
}

#[test]
fn behavioral_order_blocked_over_parental() {
    // F5 — ORDER: is_blocked beats parental (both true → the
    // blocked text; the closure stays untouched).
    let calls = RefCell::new(0usize);
    let out = failure_text(true, "BT".to_string(), true, false, |id| {
        *calls.borrow_mut() += 1;
        format!("L({id})")
    });
    assert_eq!(out, "BT");
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn behavioral_order_parental_over_canceled() {
    // F6 — ORDER: parental beats canceled (both true → the
    // parental id).
    let captured: RefCell<Option<String>> = RefCell::new(None);
    let _ = failure_text(false, "b".to_string(), true, true, |id| {
        *captured.borrow_mut() = Some(id.to_string());
        "localized".to_string()
    });
    let got = captured.borrow().clone();
    assert_eq!(got.expect("id"), PARENTAL_ID);
}

#[test]
fn behavioral_single_call() {
    // F7 — call count: the non-blocked path calls download_string
    // EXACTLY ONCE (each branch returns after its call).
    let calls = RefCell::new(0usize);
    let _ = failure_text(false, "b".to_string(), false, true, |id| {
        *calls.borrow_mut() += 1;
        format!("L({id})")
    });
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn edge_blocked_all_false_zero_calls() {
    // F8 — the blocked path with everything else false: still
    // ZERO closure calls (leg 1 short-circuits).
    let calls = RefCell::new(0usize);
    let out = failure_text(true, "BT".to_string(), false, false, |id| {
        *calls.borrow_mut() += 1;
        format!("L({id})")
    });
    assert_eq!(out, "BT");
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn purity_deterministic() {
    // F9 — identical inputs, identical outputs (x2).
    let run = || {
        failure_text(false, "b".to_string(), false, false, |id| {
            format!("L({id})")
        })
    };
    assert_eq!(run(), format!("L({FAILED_ID})"));
    assert_eq!(run(), run());
}

#[test]
fn behavioral_ids_verbatim() {
    // F10 — the VERBATIM ids: the three exact l10n id strings
    // (the port owns them; a typo would diverge from the JS
    // literals — the capture pins all three in one test).
    assert_eq!(PARENTAL_ID, "downloads-state-blocked-parental-controls");
    assert_eq!(CANCELED_ID, "downloads-state-canceled");
    assert_eq!(FAILED_ID, "downloads-state-failed");
    // The closure RECEIVES the literals (not the constants'
    // names) — the captured ids equal them:
    let captured = RefCell::new(Vec::new());
    let _ = failure_text(false, "b".to_string(), true, false, |id| {
        captured.borrow_mut().push(id.to_string());
        "L".to_string()
    });
    let _ = failure_text(false, "b".to_string(), false, true, |id| {
        captured.borrow_mut().push(id.to_string());
        "L".to_string()
    });
    let _ = failure_text(false, "b".to_string(), false, false, |id| {
        captured.borrow_mut().push(id.to_string());
        "L".to_string()
    });
    assert_eq!(
        *captured.borrow(),
        vec![
            PARENTAL_ID.to_string(),
            CANCELED_ID.to_string(),
            FAILED_ID.to_string()
        ]
    );
}

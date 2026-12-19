// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B357 (2026-12-19): backs queue Q1449 blockedText — original
// src/zen/library/ZenLibraryUtils.sys.mjs:189. Ground truth: probe
// b357_probe.js 29/29 (pins B1-B12). The transfer sibling (Q1459)
// is name-only (the B348 self-citation discipline); the downloadString
// Q1104 sibling is cited by name/Q-id only.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::zen_library_utils::blocked_text;
use std::cell::RefCell;

const UNCOMMON_ID: &str = "downloads-blocked-uncommon";
const INSECURE_ID: &str = "downloads-blocked-potentially-insecure";
const UNWANTED_ID: &str = "downloads-blocked-potentially-unwanted";
const MALWARE_ID: &str = "downloads-blocked-malware";

// The host-injected Gecko constant stand-ins (the port never
// hardcodes the real values — probe B12).
const CU: u32 = 1;
const CI: u32 = 2;
const CW: u32 = 3;

/// Runs the selector capturing the id the closure receives.
fn capture_id(verdict: Option<u32>) -> String {
    let captured: RefCell<Option<String>> = RefCell::new(None);
    let _ = blocked_text(verdict, CU, CI, CW, |id| {
        *captured.borrow_mut() = Some(id.to_string());
        "localized".to_string()
    });
    let got = captured.borrow().clone();
    got.expect("id captured")
}

#[test]
fn unit_uncommon_leg() {
    // B1 — the uncommon leg: the VERBATIM id.
    assert_eq!(capture_id(Some(CU)), UNCOMMON_ID);
}

#[test]
fn unit_insecure_leg() {
    // B2 — the insecure leg.
    assert_eq!(capture_id(Some(CI)), INSECURE_ID);
}

#[test]
fn unit_unwanted_leg() {
    // B3 — the potentially-unwanted leg.
    assert_eq!(capture_id(Some(CW)), UNWANTED_ID);
}

#[test]
fn unit_default_nonmatching() {
    // B4 — the default leg: a NON-matching verdict value.
    assert_eq!(capture_id(Some(999)), MALWARE_ID);
}

#[test]
fn unit_default_nullish() {
    // B5 — the default leg: verdict nullish (the error?. hop —
    // None NEVER equals a u32 constant).
    assert_eq!(capture_id(None), MALWARE_ID);
}

#[test]
fn behavioral_order_first_wins() {
    // B6 — ORDER: ALL three constants equal the verdict — the
    // FIRST case wins (JS switch top-to-bottom).
    let captured: RefCell<Option<String>> = RefCell::new(None);
    let _ = blocked_text(Some(7), 7, 7, 7, |id| {
        *captured.borrow_mut() = Some(id.to_string());
        "localized".to_string()
    });
    let got = captured.borrow().clone();
    assert_eq!(got.expect("id"), UNCOMMON_ID);
}

#[test]
fn behavioral_single_call() {
    // B7 — call count: EXACTLY ONE closure call per branch.
    let calls = RefCell::new(0usize);
    let _ = blocked_text(Some(CI), CU, CI, CW, |id| {
        *calls.borrow_mut() += 1;
        format!("L({id})")
    });
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn unit_ids_verbatim() {
    // B8 — the VERBATIM ids: the four exact l10n id strings (the
    // port owns them; a typo would diverge from the JS literals).
    assert_eq!(UNCOMMON_ID, "downloads-blocked-uncommon");
    assert_eq!(INSECURE_ID, "downloads-blocked-potentially-insecure");
    assert_eq!(UNWANTED_ID, "downloads-blocked-potentially-unwanted");
    assert_eq!(MALWARE_ID, "downloads-blocked-malware");
}

#[test]
fn purity_deterministic() {
    // B9 — identical inputs, identical outputs (x2).
    assert_eq!(capture_id(Some(CW)), capture_id(Some(CW)));
}

#[test]
fn edge_default_convergence() {
    // B10 — None and Some(other) BOTH answer the default id (the
    // two nullish-ish legs converge; distinguishable inputs, one
    // output).
    assert_eq!(capture_id(None), capture_id(Some(42)));
    assert_eq!(capture_id(None), MALWARE_ID);
}

#[test]
fn behavioral_capture_order() {
    // B11 — the closure RECEIVES the id (capture proves WHICH id):
    // three legs in call order.
    let seen: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let run = |verdict: Option<u32>| {
        let _ = blocked_text(verdict, CU, CI, CW, |id| {
            seen.borrow_mut().push(id.to_string());
            "localized".to_string()
        });
    };
    run(Some(CU));
    run(Some(CW));
    run(None);
    assert_eq!(
        *seen.borrow(),
        vec![
            UNCOMMON_ID.to_string(),
            UNWANTED_ID.to_string(),
            MALWARE_ID.to_string()
        ]
    );
}

#[test]
fn behavioral_injected_constants() {
    // B12 — the constants are HOST-INJECTED: re-pointing the
    // insecure constant at the verdict re-routes the branch (the
    // port never hardcodes the Gecko values).
    let captured: RefCell<Option<String>> = RefCell::new(None);
    let _ = blocked_text(Some(5), CU, 5, CW, |id| {
        *captured.borrow_mut() = Some(id.to_string());
        "localized".to_string()
    });
    let got = captured.borrow().clone();
    assert_eq!(got.expect("id"), INSECURE_ID);
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `all_used_browsers` —
// zen/spaces/manager_getters.rs (B405); original
// src/zen/spaces/ZenSpaceManager.mjs:3575-3587 (Q2783). Pins from
// probe b405_probe.js 53/53 (AB1-AB8; Node v24 host-language
// reimplementation; NOT original-code runs). The NOT-initialized
// gate returns gBrowser.browsers; the initialized leg collects the
// TRUTHY linkedBrowser values over allStoredTabs. QUIRKS (recorded,
// NOT fixed): (1) the IDENTITY leg folds to a CLONE (the observed
// consumers only iterate — the B118 fold precedent); (2) the stored
// tabs collapse to their linkedBrowser values (None = falsy).
use rewritten_rust::zen::spaces::all_used_browsers;

#[test]
fn unit_not_initialized_returns_browser_list() {
    // AB1 (QUIRK 1 — the identity fold): the NOT-initialized gate →
    // the gBrowser.browsers CONTENT (the port clones — the observed
    // consumers only iterate).
    let browsers = vec![10, 20];
    let result = all_used_browsers(false, &browsers, &[]);
    assert_eq!(result, vec![10, 20]);
}

#[test]
fn unit_initialized_collects_truthy() {
    // AB2: the initialized leg → the truthy linkedBrowser values.
    let result = all_used_browsers(true, &[], &[Some(1), Some(2)]);
    assert_eq!(result, vec![1, 2]);
}

#[test]
fn unit_initialized_skips_falsy() {
    // AB3 (QUIRK 2): the falsy (None) linkedBrowser values SKIP.
    let result = all_used_browsers(true, &[], &[Some(1), None, None, Some(2)]);
    assert_eq!(result, vec![1, 2]);
}

#[test]
fn unit_initialized_preserves_order() {
    // AB4: the source ORDER is preserved.
    let result = all_used_browsers(true, &[], &[Some(3), Some(1), Some(2)]);
    assert_eq!(result, vec![3, 1, 2]);
}

#[test]
fn unit_initialized_empty_stored_empty_result() {
    // AB5: empty allStoredTabs → [].
    let result = all_used_browsers(true, &[], &[]);
    assert!(result.is_empty());
}

#[test]
fn unit_initialized_all_falsy_empty_result() {
    // AB6: all falsy → [].
    let result = all_used_browsers(true, &[], &[None, None]);
    assert!(result.is_empty());
}

#[test]
fn unit_not_initialized_empty_browsers_empty_result() {
    // AB8: the gate leg with an empty browser list → [].
    let result = all_used_browsers(false, &[], &[Some(1)]);
    assert!(result.is_empty());
}

#[test]
fn unit_gate_ignores_stored_tabs() {
    // AB1b: the NOT-initialized gate returns the browser list —
    // the stored tabs are NEVER read (the seam inputs prove it).
    let result = all_used_browsers(false, &[], &[Some(99)]);
    assert!(result.is_empty());
    let result2 = all_used_browsers(false, &[7], &[Some(99)]);
    assert_eq!(result2, vec![7]);
}

#[test]
fn unit_purity_repeated_calls_stable() {
    // Purity: two identical calls → identical results (the port is
    // a pure function of its inputs).
    let first = all_used_browsers(true, &[5], &[Some(1), None, Some(2)]);
    let second = all_used_browsers(true, &[5], &[Some(1), None, Some(2)]);
    assert_eq!(first, second);
    let first_gate = all_used_browsers(false, &[5, 6], &[]);
    let second_gate = all_used_browsers(false, &[5, 6], &[]);
    assert_eq!(first_gate, second_gate);
}

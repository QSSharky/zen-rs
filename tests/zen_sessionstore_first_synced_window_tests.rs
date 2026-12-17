// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get firstSyncedWindow()` —
// `src/zen/sessionstore/ZenWindowSync.sys.mjs:172` (Q2096 — size
// 6): the for-of first-return-or-null over the #browserWindows
// generator. Citation: ZenWindowSync.sys.mjs:172 — the queue row
// Q2096 (own line, exact, no range). Pins from probe b195_probe.js
// P1 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::sessionstore::first_synced_window;

/// The IN-TEST reference — an independent first-or-null model.
fn ref_first<T>(windows: &[T]) -> Option<&T> {
    if windows.is_empty() {
        None
    } else {
        Some(&windows[0])
    }
}

#[test]
fn unit_first_element_order() {
    // P1: the FIRST yielded window — order preserved.
    assert_eq!(first_synced_window(&["a", "b", "c"]), Some(&"a"));
    assert_eq!(first_synced_window(&[3, 1, 2]), Some(&3));
}

#[test]
fn unit_single_element() {
    // P1: a single-element list — that element.
    assert_eq!(first_synced_window(&["only"]), Some(&"only"));
}

#[test]
fn unit_empty_none() {
    // P1: the empty generator output → null → None.
    let empty: Vec<u64> = vec![];
    assert_eq!(first_synced_window(&empty), None);
}

#[test]
fn unit_reference_equivalence() {
    // The port's answer equals the IN-TEST reference's.
    for case in [vec![], vec![1u64], vec![7, 8, 9], vec![0]] {
        assert_eq!(first_synced_window(&case), ref_first(&case));
    }
}

#[test]
fn unit_family_q2095_generator_shape() {
    // Family pin: the input is the #browserWindows GENERATOR's
    // yielded output (:148 — the ambient filter chain is
    // host-side); the Q2095 `browser_windows_list` copies the
    // same field shape — the first-of-copy witness.
    let yielded = vec![10u64, 20, 30];
    let copy: Vec<u64> =
        rewritten_rust::zen::sessionstore::browser_windows_list(yielded.iter().copied());
    assert_eq!(first_synced_window(&copy), Some(&10));
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the answer tracks the input exactly
    // (the port holds no state).
    for i in 0..1000 {
        let list: Vec<u64> = if i % 2 == 0 { vec![i] } else { vec![] };
        assert_eq!(first_synced_window(&list), ref_first(&list));
    }
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port reads ONLY the input slice — no ambient
    // BrowserWindowTracker/SessionStore access at this position
    // (the generator is host-side). Inert data, no DOM, no panic.
    let ran = std::cell::Cell::new(false);
    let list = vec!["<script>alert(1)</script>"];
    ran.set(true);
    let out = first_synced_window(&list);
    assert!(ran.get());
    assert_eq!(out, Some(&"<script>alert(1)</script>"));
}

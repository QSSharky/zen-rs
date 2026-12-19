// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room ATTRIBUTION unit: `get #libraryOnRight()` —
// `src/zen/library/ZenLibrary.mjs:304-306` (Q1349 — size 3):
// the private pref-read getter. Citation: ZenLibrary.mjs:304 —
// the queue row Q1349 (own line, exact, no range). The row is
// NOT re-ported (the B322 FUTURE-NOTE shared-body watch): the
// attribution rides the SHARED add_swipe::library_on_right port
// (Q2569 — the PURE pass-through mirror of the #libraryOnRight
// resolution; the delegation chain Q1349 <- Q1339 <- Q2569 is
// documented in the port docstring; the B321 Q1555 precedent —
// the citation vehicle must carry the row's OWN canonical name
// as an import segment, so the tabs_on_right twin (the
// verbatim Q2567 body) is NOT the vehicle). Pins from probe
// b323_probe.js (54/54 — Node v24 host-language
// reimplementation).
use rewritten_rust::zen::spaces::add_swipe::library_on_right;

// The IN-TEST reference — an independent pass-through model.
fn ref_library_on_right(library_on_right: bool) -> bool {
    // JS: return gZenVerticalTabsManager._prefsRightSide;
    library_on_right
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_true_passthrough() {
    // LR1: true passes through.
    assert!(library_on_right(true));
}

#[test]
fn unit_false_passthrough() {
    // LR1b: false passes through.
    assert!(!library_on_right(false));
}

#[test]
fn unit_reference_model() {
    // LR1 chain: the port matches the independent reference.
    for value in [true, false] {
        assert_eq!(library_on_right(value), ref_library_on_right(value));
    }
}

#[test]
fn unit_repeat_stable() {
    // LR1 chain: repeated reads are STABLE (pure).
    assert!(library_on_right(true));
    assert!(library_on_right(true));
}

#[test]
fn unit_alternating_domain() {
    // LR1 chain: the bool domain is EXHAUSTIVE (true/false).
    assert!(library_on_right(true));
    assert!(!library_on_right(false));
    assert!(library_on_right(true));
}

#[test]
fn unit_no_side_channel() {
    // LR1 chain: the port is a BARE pass-through — no leg, no state.
    let first = library_on_right(false);
    let second = library_on_right(false);
    assert_eq!(first, second);
}

#[test]
fn unit_purity_x1000() {
    // LR2: the getter is PURE — 1000 runs.
    for _ in 0..1000 {
        assert!(library_on_right(true));
    }
}

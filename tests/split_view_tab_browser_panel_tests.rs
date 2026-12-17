// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: the `tabBrowserPanel` getter —
// `src/zen/split-view/ZenViewSplitter.mjs:1235` (Q2842 —
// size 3): the ambient tab-panel element passes VERBATIM
// through the seam (the host reads gBrowser.tabpanels; no
// wrapping, NO falsy quirk — handle 0 passes as-is). Pins
// from probe b144_probe.js P1a/P1b (Node v24 host-language
// reimplementation; NOT original-code runs). The accessor-
// cluster siblings (splitViewActive, canSplit,
// splitViewBrowsers) are NAME-ONLY per the B138 lesson.
// Citation: ZenViewSplitter.mjs:1235 — the queue row Q2842
// (exact line, no ranges).
use rewritten_rust::zen::split_view::ZenViewSplitter;

fn splitter() -> ZenViewSplitter {
    ZenViewSplitter::new()
}

/// Independent reference: the getter IS the identity on the
/// seam value (no wrapping, no transformation, no state).
fn reference(handle: u64) -> u64 {
    handle
}

#[test]
fn unit_handle_passthrough_verbatim() {
    // P1a: the handle travels VERBATIM (42 → 42).
    let s = splitter();
    assert_eq!(s.tab_browser_panel(|| 42_u64), 42_u64);
}

#[test]
fn unit_falsy_zero_handle_verbatim() {
    // P1b: handle 0 passes AS-IS — there is no falsy/undefined
    // quirk in the port (the JS getter returns the element
    // whatever it is).
    let s = splitter();
    assert_eq!(s.tab_browser_panel(|| 0_u64), 0_u64);
}

#[test]
fn unit_seam_called_exactly_once() {
    // The seam fires ONCE per getter call (no repeat reads).
    use std::cell::RefCell;
    use std::rc::Rc;
    let calls = Rc::new(RefCell::new(0_u32));
    let c = Rc::clone(&calls);
    let s = splitter();
    let got = s.tab_browser_panel(move || {
        *c.borrow_mut() += 1;
        7_u64
    });
    assert_eq!(got, 7_u64);
    assert_eq!(*calls.borrow(), 1_u32);
}

#[test]
fn unit_opaque_u64_max_handle() {
    // The handle is OPAQUE — u64::MAX travels verbatim.
    let s = splitter();
    assert_eq!(s.tab_browser_panel(|| u64::MAX), u64::MAX);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The handle matrix against the independent reference
    // (identity).
    for handle in [0_u64, 1, 42, u64::MAX] {
        let s = splitter();
        assert_eq!(
            s.tab_browser_panel(|| handle),
            reference(handle),
            "handle={handle}"
        );
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result each time (the port
    // reads ONLY the seam; no hidden state).
    let s = splitter();
    for i in 0..1000 {
        assert_eq!(s.tab_browser_panel(|| 42_u64), reference(42), "i={i}");
    }
}

#[test]
fn security_struct_state_untouched_and_seam_only_source() {
    // The result comes ONLY from the seam: a splitter with
    // DISTINCTIVE state yields the seam value unchanged, and
    // the state survives the call untouched.
    let mut s = ZenViewSplitter::new();
    s.current_view = 3;
    s.can_split = false;
    s.max_tabs = 9;
    assert_eq!(s.tab_browser_panel(|| 42_u64), 42_u64);
    assert_eq!(s.current_view, 3);
    assert!(!s.can_split);
    assert_eq!(s.max_tabs, 9);
}

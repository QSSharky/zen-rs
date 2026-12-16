// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onFocus()` —
// `src/zen/media/ZenMediaController.sys.mjs:326` (Q1920): the
// focus handler with the two-tier guard. Pins from probe
// b113_probe.js P2 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::media::on_focus;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_controller_focuses_no_lookup() {
    // P2a: the controller branch focuses and NEVER looks up the tab
    // (the lookup is sharing-branch-only — the order witness).
    let h = Harness::default();
    on_focus(
        Some(7),
        |c| h.log.borrow_mut().push(format!("focus:{c}")),
        || panic!("tab lookup on controller branch"),
        |_| panic!("switch on controller branch"),
    );
    assert_eq!(*h.log.borrow(), vec!["focus:7".to_string()]);
}

#[test]
fn unit_sharing_tab_found_switches() {
    // P2b: no controller → tab lookup → tab FOUND → switch.
    let h = Harness::default();
    let mut lookups = 0;
    on_focus(
        None,
        |_| panic!("focus on sharing branch"),
        || {
            lookups += 1;
            Some(42)
        },
        |tab| h.log.borrow_mut().push(format!("switch:{tab}")),
    );
    assert_eq!(*h.log.borrow(), vec!["switch:42".to_string()]);
    assert_eq!(lookups, 1);
}

#[test]
fn unit_sharing_no_tab_nothing() {
    // P2c: no controller, tab lookup finds NOTHING → the switch is
    // skipped (the `if (tab)` guard) — zero side effects.
    let h = Harness::default();
    on_focus(
        None,
        |_| panic!("focus on sharing branch"),
        || None,
        |_| panic!("switch with no tab"),
    );
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_branches_exclusive() {
    // The branch witness: focus appears ONLY with a controller;
    // lookup+switch ONLY without (never mixed).
    let h = Harness::default();
    on_focus(
        Some(1),
        |c| h.log.borrow_mut().push(format!("focus:{c}")),
        || Some(9),
        |t| h.log.borrow_mut().push(format!("switch:{t}")),
    );
    let log = h.log.borrow();
    assert_eq!(log.len(), 1); // controller branch: focus only
    assert!(log[0].starts_with("focus:"));
}

#[test]
fn unit_seam_counts_exactly_once() {
    // Each fired seam runs EXACTLY once per call.
    let mut focuses = 0;
    let mut lookups = 0;
    let mut switches = 0;
    on_focus(
        None,
        |_| focuses += 1,
        || {
            lookups += 1;
            Some(3)
        },
        |_| switches += 1,
    );
    assert_eq!(focuses, 0);
    assert_eq!(lookups, 1);
    assert_eq!(switches, 1);
}

#[test]
fn family_on_mute_lookup_twin() {
    // The family pin: onMute (Q1921) shares the tab-lookup shape —
    // BOTH handlers guard on `if (tab)` after getTabForBrowser;
    // onFocus additionally has the controller tier.
    let h = Harness::default();
    on_focus(
        None,
        |_| {},
        || Some(5),
        |t| h.log.borrow_mut().push(format!("switch:{t}")),
    );
    assert_eq!(*h.log.borrow(), vec!["switch:5".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs.
    let h = Harness::default();
    let run = || {
        on_focus(
            None,
            |_| {},
            || Some(8),
            |t| h.log.borrow_mut().push(format!("switch:{t}")),
        );
    };
    run();
    run();
    assert_eq!(h.log.borrow().len(), 2);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[1]);
}

#[test]
fn security_no_surface() {
    // The domain is Option<u64> + three seams: the tab handle is
    // caller-side data; no injection surface; the body is total.
    let h = Harness::default();
    on_focus(
        None,
        |_| {},
        || Some(u64::MAX),
        |t| {
            assert_eq!(t, u64::MAX);
            h.log.borrow_mut().push("switched".to_string())
        },
    );
    assert_eq!(*h.log.borrow(), vec!["switched".to_string()]);
}

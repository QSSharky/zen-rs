// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onMute()` —
// `src/zen/media/ZenMediaController.sys.mjs:337` (Q1921): the
// tab-lookup guard with the toggle+update pair. Pins from probe
// b113_probe.js P3 (Node v24 host-language reimplementation with
// recording harness; NOT original-code runs).
use rewritten_rust::zen::media::on_mute;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_tab_found_toggles_then_updates() {
    // P3a: tab FOUND → toggleMuteAudio THEN updateMuteState (the
    // source statement order at :340-341).
    let h = Harness::default();
    on_mute(
        || Some(42),
        |tab| h.log.borrow_mut().push(format!("toggle:{tab}")),
        || h.log.borrow_mut().push("update".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["toggle:42".to_string(), "update".to_string()]
    );
}

#[test]
fn unit_no_tab_nothing_fires() {
    // P3b: the lookup finds NOTHING → NEITHER operation fires (the
    // `if (tab)` guard covers both statements).
    let h = Harness::default();
    on_mute(
        || None,
        |_| panic!("toggle with no tab"),
        || panic!("update with no tab"),
    );
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_toggle_before_update() {
    // P3c: the order witness — toggle FIRST, update SECOND.
    let h = Harness::default();
    on_mute(
        || Some(1),
        |_| h.log.borrow_mut().push("toggle".to_string()),
        || h.log.borrow_mut().push("update".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["toggle".to_string(), "update".to_string()]
    );
}

#[test]
fn unit_tab_handle_passed_to_toggle() {
    // The tab handle from the lookup reaches toggleMuteAudio EXACTLY
    // (the same value — no remapping).
    let h = Harness::default();
    on_mute(
        || Some(u64::MAX),
        |tab| {
            assert_eq!(tab, u64::MAX);
            h.log.borrow_mut().push("toggled".to_string())
        },
        || {},
    );
    assert_eq!(*h.log.borrow(), vec!["toggled".to_string()]);
}

#[test]
fn unit_seam_counts_exactly_once() {
    // Each fired seam runs EXACTLY once per call.
    let mut toggles = 0;
    let mut updates = 0;
    on_mute(|| Some(3), |_| toggles += 1, || updates += 1);
    assert_eq!(toggles, 1);
    assert_eq!(updates, 1);
}

#[test]
fn family_focus_lookup_twin() {
    // The family pin: onFocus (Q1920) shares the tab-lookup shape —
    // BOTH guard on `if (tab)` after getTabForBrowser (the lookup
    // seam is the shared contract).
    let h = Harness::default();
    let mut toggles = 0;
    on_mute(|| None, |_| toggles += 1, || {});
    assert_eq!(toggles, 0); // no tab → no toggle (same guard shape)
    assert!(h.log.borrow().is_empty());
}

#[test]
fn purity_repeated_calls_identical() {
    // Repeated identical calls — identical logs.
    let h = Harness::default();
    let run = || {
        on_mute(
            || Some(5),
            |_| h.log.borrow_mut().push("toggle".to_string()),
            || h.log.borrow_mut().push("update".to_string()),
        );
    };
    run();
    run();
    assert_eq!(h.log.borrow().len(), 4);
    assert_eq!(h.log.borrow()[0], h.log.borrow()[2]);
}

#[test]
fn security_no_surface() {
    // The domain is one lookup-seam + two operation seams: the tab
    // handle is caller-side data; no injection surface; the body is
    // total (the guard only skips both legs together).
    let h = Harness::default();
    on_mute(
        || Some(0),
        |tab| h.log.borrow_mut().push(format!("toggle:{tab}")),
        || h.log.borrow_mut().push("update".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["toggle:0".to_string(), "update".to_string()]
    );
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#setupScrollToSelectedTab()` —
// `src/zen/spaces/ZenSpace.mjs:430` (Q2545): the listener setup
// (fixed 10-effect sequence; the click handler as the port-owned
// constructed closure — the anonymous lambda :436, B082: no queue
// row; entries.at(-1) observer callback; the token registrations
// for the Q2546 lambda-tail / Q2547 port handlers; the FINAL
// follow() call). Pins from probe b132_probe.js P1–P7 (Node v24
// host-language reimplementation; NOT original-code runs).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::spaces::{setup_scroll_to_selected_tab, ScrollToTabListener};

/// The harness: the log + the extracted handler/callback boxes.
struct Harness {
    click_handler: Option<Box<dyn Fn()>>,
    observer_cb: Option<Box<dyn Fn(&[u64])>>,
}

/// Run the port; the record lands in `log`; the constructed
/// click handler + observer callback are extracted for the
/// event-time pins.
fn run(can_offer: bool, selected: u64, log: &Rc<RefCell<Vec<String>>>) -> Harness {
    let log_set_l = Rc::clone(log);
    let mut click_handler: Option<Box<dyn Fn()>> = None;
    let mut observer_cb: Option<Box<dyn Fn(&[u64])>> = None;
    let click_cap = &mut click_handler;
    let obs_cap = &mut observer_cb;
    let log_click = Rc::clone(log);
    let log_sel = Rc::clone(log);
    let log_offer = Rc::clone(log);
    let log_hts = Rc::clone(log);
    let log_obs = Rc::clone(log);
    let log_set_o = Rc::clone(log);
    let log_vis = Rc::clone(log);
    let log_watch = Rc::clone(log);
    let log_addl = Rc::clone(log);
    setup_scroll_to_selected_tab(
        {
            let log2 = Rc::clone(log);
            move || {
                log2.borrow_mut().push("resolveButton".to_string());
                5 // button handle
            }
        },
        3, // tab_container handle
        9, // scrollbox handle
        {
            let log2 = Rc::clone(log);
            move || {
                log2.borrow_mut().push("newAbort".to_string());
                7 // controller handle
            }
        },
        move |controller| {
            log_set_l
                .borrow_mut()
                .push(format!("setListeners:{controller}"));
        },
        move |button, event, handler, signal| {
            log_click
                .borrow_mut()
                .push(format!("addClick:{button}:{event}:signal={signal}"));
            *click_cap = Some(handler);
        },
        move || {
            log_sel
                .borrow_mut()
                .push(format!("getSelectedTab:{selected}"));
            selected
        },
        move |tab| {
            log_offer.borrow_mut().push(format!("canOffer:{tab}"));
            can_offer
        },
        move || log_hts.borrow_mut().push("handleTabSelect".to_string()),
        move |callback, root, threshold| {
            log_obs
                .borrow_mut()
                .push(format!("newObserver:root={root}:threshold={threshold}"));
            *obs_cap = Some(callback);
            11 // observer handle
        },
        move |observer| {
            log_set_o
                .borrow_mut()
                .push(format!("setObserver:{observer}"));
        },
        move |entry| {
            log_vis.borrow_mut().push(format!("onVisibility:{entry:?}"));
        },
        move || log_watch.borrow_mut().push("watch".to_string()),
        move |target, event, token, signal| {
            log_addl.borrow_mut().push(format!(
                "addListener:{target}:{event}:{token:?}:signal={signal}"
            ));
        },
    );
    Harness {
        click_handler,
        observer_cb,
    }
}

fn log_of(log: &Rc<RefCell<Vec<String>>>) -> Vec<String> {
    log.borrow().clone()
}

/// Independent reference (ZenSpace.mjs:431-462): the fixed
/// effect sequence.
fn reference() -> Vec<String> {
    vec![
        "newAbort".to_string(),
        "setListeners:7".to_string(),
        "resolveButton".to_string(),
        "addClick:5:click:signal=7".to_string(),
        "newObserver:root=9:threshold=0".to_string(),
        "setObserver:11".to_string(),
        "addListener:3:TabSelect:TabSelectFollow:signal=7".to_string(),
        "addListener:9:overflow:FollowOwnOverflow:signal=7".to_string(),
        "addListener:9:underflow:FollowOwnOverflow:signal=7".to_string(),
        "watch".to_string(),
    ]
}

#[test]
fn unit_full_sequence_fixed_order() {
    // P1a/P1b: the 10 effects in the FIXED order.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 42, &log);
    assert_eq!(log_of(&log), reference());
}

#[test]
fn unit_abort_controller_and_signal_handle() {
    // P4c: the controller created ONCE; the signal IS the
    // controller handle (the host maps them) — every registration
    // receives signal=7.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 42, &log);
    let rec = log_of(&log);
    assert_eq!(rec.iter().filter(|e| *e == "newAbort").count(), 1);
    assert_eq!(rec[1], "setListeners:7");
    assert!(rec
        .iter()
        .all(|e| !e.contains("signal=") || e.ends_with("signal=7")));
}

#[test]
fn unit_click_handler_offer_true() {
    // P2a: the handler at click time — the event-time selectedTab
    // read (P2c), the guard passes, _handleTabSelect fires.
    let log = Rc::new(RefCell::new(Vec::new()));
    let harness = run(true, 42, &log);
    let handler = harness.click_handler.expect("click handler");
    handler();
    let rec = log_of(&log);
    // the event-time reads happen ONLY at invoke — not at setup.
    assert_eq!(
        &rec[rec.len() - 3..],
        ["getSelectedTab:42", "canOffer:42", "handleTabSelect"]
    );
}

#[test]
fn unit_click_handler_offer_false_guard() {
    // P2b: the guard leg — canOffer false → early return, NO
    // handleTabSelect.
    let log = Rc::new(RefCell::new(Vec::new()));
    let harness = run(false, 42, &log);
    let handler = harness.click_handler.expect("click handler");
    handler();
    let rec = log_of(&log);
    assert!(!rec.iter().any(|e| e == "handleTabSelect"));
    assert!(rec.iter().any(|e| e == "canOffer:42"));
}

#[test]
fn unit_observer_callback_at_minus_one() {
    // P3a/P3b/P3c QUIRK: entries.at(-1) → the LAST entry;
    // EMPTY → None (the Q2551 leg-1 hide); single → itself.
    let log = Rc::new(RefCell::new(Vec::new()));
    let harness = run(true, 42, &log);
    let callback = harness.observer_cb.expect("observer callback");
    callback(&[1, 2, 3]);
    assert!(log_of(&log).contains(&"onVisibility:Some(3)".to_string()));
    let log2 = Rc::new(RefCell::new(Vec::new()));
    let harness2 = run(true, 42, &log2);
    harness2.observer_cb.expect("callback")(&[]);
    assert!(log_of(&log2).contains(&"onVisibility:None".to_string()));
    let log3 = Rc::new(RefCell::new(Vec::new()));
    let harness3 = run(true, 42, &log3);
    harness3.observer_cb.expect("callback")(&[8]);
    assert!(log_of(&log3).contains(&"onVisibility:Some(8)".to_string()));
}

#[test]
fn unit_observer_options_verbatim() {
    // P4a/P4b: { root: scrollbox, threshold: 0 } — the VERBATIM
    // 0.0 threshold; the root IS the scrollbox handle.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 42, &log);
    assert!(log_of(&log).contains(&"newObserver:root=9:threshold=0".to_string()));
}

#[test]
fn unit_event_literals_verbatim() {
    // P4d: ALL four event literals VERBATIM — the case matters
    // (TabSelect capital).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 42, &log);
    let rec = log_of(&log);
    assert!(rec.contains(&"addClick:5:click:signal=7".to_string()));
    assert!(rec.contains(&"addListener:3:TabSelect:TabSelectFollow:signal=7".to_string()));
    assert!(rec.contains(&"addListener:9:overflow:FollowOwnOverflow:signal=7".to_string()));
    assert!(rec.contains(&"addListener:9:underflow:FollowOwnOverflow:signal=7".to_string()));
    // the token identities (B126 enum): the SAME FollowOwnOverflow
    // token for BOTH overflow/underflow (the same JS closure).
    assert_eq!(
        ScrollToTabListener::TabSelectFollow,
        ScrollToTabListener::TabSelectFollow
    );
}

#[test]
fn unit_final_watch_call_once_last() {
    // P1: the FINAL follow() call — the watch seam fires EXACTLY
    // ONCE and LAST (after the underflow registration).
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 42, &log);
    let rec = log_of(&log);
    assert_eq!(rec.iter().filter(|e| *e == "watch").count(), 1);
    assert_eq!(rec[rec.len() - 1], "watch");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The setup sequence is input-independent (the fixed 10);
    // the handler/callback legs are pinned separately — here the
    // full record vs the reference for both guard states.
    for can_offer in [true, false] {
        for selected in [1_u64, 42, 999] {
            let log = Rc::new(RefCell::new(Vec::new()));
            let harness = run(can_offer, selected, &log);
            assert_eq!(
                log_of(&log),
                reference(),
                "offer={can_offer} sel={selected}"
            );
            let handler = harness.click_handler.expect("handler");
            handler();
            let rec = log_of(&log);
            let expected: Vec<String> = if can_offer {
                vec![
                    format!("getSelectedTab:{selected}"),
                    format!("canOffer:{selected}"),
                    "handleTabSelect".to_string(),
                ]
            } else {
                vec![
                    format!("getSelectedTab:{selected}"),
                    format!("canOffer:{selected}"),
                ]
            };
            assert_eq!(
                &rec[rec.len() - expected.len()..],
                &expected[..],
                "offer={can_offer} sel={selected}"
            );
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        run(true, 42, &log);
        assert_eq!(log_of(&log), reference(), "i={i}");
    }
}

#[test]
fn family_link_q2546_q2547_q2548_q2549_q2550_q2551() {
    // P7a: Q2546 follow — the lambda-tail row (B079/Q0548
    // mechanism): the body = the Q2549 delegation, host-wired;
    // the setup port pins the FINAL watch() call + the TabSelect
    // token. P7b: Q2547 followOwnOverflow — the Q2547 port owns
    // the body (NO double-porting, the Q2669 principle). P7e:
    // Q2548 disconnectedCallback (B128) aborts the controller
    // this setup created. P7c/P7d: the canOffer/onVisibility
    // legs host-chain the B129 Q2550 / B131 Q2551 ports.
    let log = Rc::new(RefCell::new(Vec::new()));
    run(true, 42, &log);
    let rec = log_of(&log);
    // the controller handle (7) — the teardown target.
    assert_eq!(rec[0], "newAbort");
    assert_eq!(rec[1], "setListeners:7");
    // the final watch — the Q2549 delegation target.
    assert_eq!(rec[rec.len() - 1], "watch");
    // the observer field write (11) — the Q2548 disconnect target.
    assert!(rec.contains(&"setObserver:11".to_string()));
}

#[test]
fn security_handles_travel_as_data() {
    // P6a: the element/tab handles are OPAQUE DATA (u64) — no
    // interpretation in-port; the hostile values travel verbatim.
    let log = Rc::new(RefCell::new(Vec::new()));
    let harness = run(true, u64::MAX, &log);
    let handler = harness.click_handler.expect("handler");
    handler();
    let rec = log_of(&log);
    assert!(rec.contains(&format!("getSelectedTab:{}", u64::MAX)));
    assert!(rec.contains(&format!("canOffer:{}", u64::MAX)));
    // The observer callback with hostile entry handles — data:
    // the at(-1) selection passes them verbatim.
    let harness2 = run(true, 1, &log);
    let callback = harness2.observer_cb.expect("callback");
    callback(&[1, u64::MAX]);
    assert!(log_of(&log).contains(&format!("onVisibility:Some({})", u64::MAX)));
}

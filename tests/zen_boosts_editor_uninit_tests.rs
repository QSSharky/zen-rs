// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `uninit` —
// `src/zen/boosts/ZenBoostsEditor.mjs:188` (Q0453 — size 8, SYNC,
// dom-flag NO): the editor teardown — the TWO DONE sisters in the
// source order + the OBSERVERS.forEach removal loop (the Q0454
// lambda-tail SKIP §8 — covered by the parent port). Pins from probe
// b295_probe.js H1-H8 (11/11; Node v24 host-language reimplementation
// with deterministic mocks). Citation: ZenBoostsEditor.mjs:188 — the
// queue row Q0453.
//
// The CHAIN-WITNESS is STRUCTURAL: the harness wires the REAL
// uninit_color_picker (Q0483 DONE — the FOUR removeListener + the
// FOUR null-writes) and the REAL remove_picker_observer (Q0479 DONE —
// the mirror guard + the «selector-picker-picked» topic) into the
// seams — the B285 callee-seam convention. The log is a plain RefCell
// (all the seams are NON-'static Fn/FnOnce — the B290 pattern).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::editor_ops::{
    remove_picker_observer, uninit, uninit_color_picker,
};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронные швы — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

// The SIX observer topics — VERBATIM (the OBSERVERS const :15-22 —
// the port-side pins; the probe H2 ground truth).
const TOPICS: [&str; 6] = [
    "zen-boosts-kill-editor",
    "zap-list-update",
    "zap-state-update",
    "selector-picker-state-update",
    "zen-boosts-active-change",
    "zen-theme-change",
];

/// The MOCKED run — the two sisters log their call legs (the probe
/// mirror); the removeObserver seam logs the handle + the topic.
fn run_uninit_mocked(log: &RefCell<Vec<String>>, self_handle: u64) {
    uninit(
        self_handle,
        || log.borrow_mut().push("uninit-color-picker".to_string()),
        || log.borrow_mut().push("remove-picker-observer".to_string()),
        |h, topic| {
            log.borrow_mut()
                .push(format!("remove-observer:{}:{}", h, topic));
        },
    );
}

/// The WITNESS run — the REAL uninit_color_picker (Q0483) inside the
/// FIRST seam (the fixture handles 50-55 + the logging closures); the
/// second seam stays mocked.
fn run_uninit_witness_color_picker(log: &RefCell<Vec<String>>) {
    uninit(
        77,
        || {
            uninit_color_picker(
                50, // doc
                51, // theme_picker
                52, // mouse_move
                53, // mouse_up
                54, // mouse_down
                55, // theme_picker_click
                |target, event, handler| {
                    log.borrow_mut()
                        .push(format!("remove-listener:{}:{}:{}", target, event, handler));
                },
                || log.borrow_mut().push("null-theme-picker-click".to_string()),
                || log.borrow_mut().push("null-mouse-move".to_string()),
                || log.borrow_mut().push("null-mouse-up".to_string()),
                || log.borrow_mut().push("null-mouse-down".to_string()),
            );
        },
        || log.borrow_mut().push("remove-picker-observer".to_string()),
        |h, topic| {
            log.borrow_mut()
                .push(format!("remove-observer:{}:{}", h, topic));
        },
    );
}

/// The WITNESS run — the REAL remove_picker_observer (Q0479) inside
/// the SECOND seam (the `added` flag drives the mirror guard); the
/// first seam stays mocked.
fn run_uninit_witness_picker_observer(log: &RefCell<Vec<String>>, added: bool) {
    uninit(
        77,
        || log.borrow_mut().push("uninit-color-picker".to_string()),
        || {
            remove_picker_observer(
                added,
                |topic| log.borrow_mut().push(format!("remove-obs:{}", topic)),
                || log.borrow_mut().push("picker-observer-removed".to_string()),
            );
        },
        |h, topic| {
            log.borrow_mut()
                .push(format!("remove-observer:{}:{}", h, topic));
        },
    );
}

// The 6 observer legs in the const order (the shared suffix).
fn observer_legs(handle: u64) -> Vec<String> {
    TOPICS
        .iter()
        .map(|t| format!("remove-observer:{}:{}", handle, t))
        .collect()
}

// H1 — the FULL leg chain: the 2 sister legs + the 6 observer legs
// (the exact order — the probe H1 ground truth).
#[test]
fn unit_leg_order_full_chain() {
    let log = new_leg_log();
    run_uninit_mocked(&log, 77);
    let mut expected = vec![
        "uninit-color-picker".to_string(),
        "remove-picker-observer".to_string(),
    ];
    expected.extend(observer_legs(77));
    assert_legs(
        &log,
        &expected.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
    );
}

// H2 — the OBSERVERS topics VERBATIM in source order (kill-editor
// FIRST, theme-change LAST — the :16-22 pins).
#[test]
fn behavioral_observers_verbatim_order() {
    let log = new_leg_log();
    run_uninit_mocked(&log, 77);
    let legs = log.borrow();
    let topics: Vec<&str> = legs[2..]
        .iter()
        .map(|l| l.split(':').nth(2).expect("topic field"))
        .collect();
    assert_eq!(topics, TOPICS.to_vec());
}

// H3 — the self-handle rides ALL 6 observer legs (the probe H3).
#[test]
fn behavioral_self_handle_passthrough() {
    let log = new_leg_log();
    run_uninit_mocked(&log, 42);
    let legs = log.borrow();
    let handles: Vec<&str> = legs[2..]
        .iter()
        .map(|l| l.split(':').nth(1).expect("handle field"))
        .collect();
    assert!(handles.iter().all(|h| *h == "42"), "handles: {:?}", handles);
}

// H4+H6 (CHAIN-WITNESS 1) — the REAL uninit_color_picker (Q0483) in
// the first seam: the EIGHT internal legs (the FOUR removeListener in
// the init registration order + the FOUR null-writes in the DIFFERENT
// order — themePickerClick FIRST) then the mocked picker-observer leg
// + the 6 observer legs — 15 legs total.
#[test]
fn chain_witness_real_color_picker() {
    let log = new_leg_log();
    run_uninit_witness_color_picker(&log);
    let mut expected = vec![
        "remove-listener:50:mousemove:52".to_string(),
        "remove-listener:50:mouseup:53".to_string(),
        "remove-listener:51:mousedown:54".to_string(),
        "remove-listener:51:click:55".to_string(),
        "null-theme-picker-click".to_string(),
        "null-mouse-move".to_string(),
        "null-mouse-up".to_string(),
        "null-mouse-down".to_string(),
        "remove-picker-observer".to_string(),
    ];
    expected.extend(observer_legs(77));
    assert_eq!(expected.len(), 15);
    assert_legs(
        &log,
        &expected.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
    );
}

// H4+H6 (CHAIN-WITNESS 2) — the REAL remove_picker_observer (Q0479,
// added=TRUE) in the second seam: the mocked color-picker leg then
// the TWO internal legs (the «selector-picker-picked» topic VERBATIM
// + the flag write) + the 6 observer legs — 9 legs total.
#[test]
fn chain_witness_real_picker_observer() {
    let log = new_leg_log();
    run_uninit_witness_picker_observer(&log, true);
    let mut expected = vec![
        "uninit-color-picker".to_string(),
        "remove-obs:selector-picker-picked".to_string(),
        "picker-observer-removed".to_string(),
    ];
    expected.extend(observer_legs(77));
    assert_eq!(expected.len(), 9);
    assert_legs(
        &log,
        &expected.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
    );
}

// EDGE — the REAL remove_picker_observer with added=FALSE: the mirror
// guard EARLY-RETURNS — ZERO internal legs; the chain is the mocked
// color-picker leg + the 6 observer legs (7 total — the guard witness
// of the Q0479 add/remove symmetry).
#[test]
fn edge_picker_observer_not_added() {
    let log = new_leg_log();
    run_uninit_witness_picker_observer(&log, false);
    let mut expected = vec!["uninit-color-picker".to_string()];
    expected.extend(observer_legs(77));
    assert_eq!(expected.len(), 7);
    assert_legs(
        &log,
        &expected.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
    );
    let legs = log.borrow();
    assert!(
        !legs.iter().any(|l| l.starts_with("remove-obs:")),
        "the guard let the topic leg through"
    );
    assert!(
        !legs.iter().any(|l| l == "picker-observer-removed"),
        "the guard let the flag write through"
    );
}

// H6 — the ORDER: BOTH sister legs BEFORE all observer legs (the
// source order :189/:190/:192 — the probe H6).
#[test]
fn unit_sister_order_source() {
    let log = new_leg_log();
    run_uninit_mocked(&log, 77);
    let legs = log.borrow();
    let cp = legs
        .iter()
        .position(|l| l == "uninit-color-picker")
        .expect("cp leg");
    let po = legs
        .iter()
        .position(|l| l == "remove-picker-observer")
        .expect("po leg");
    let first_obs = legs
        .iter()
        .position(|l| l.starts_with("remove-observer:"))
        .expect("observer leg");
    assert!(
        cp < po && po < first_obs,
        "order: cp {} po {} obs {}",
        cp,
        po,
        first_obs
    );
}

// H5+H7 — the PURITY: the FULL sequence ×1000 — identical 8-leg chain.
#[test]
fn purity_1000_full_sequence() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        run_uninit_mocked(&log, 77);
        log.into_inner()
    });
    assert_eq!(legs.len(), 8);
    assert_eq!(legs[0], "uninit-color-picker");
    assert_eq!(legs[1], "remove-picker-observer");
    assert_eq!(legs[7], "remove-observer:77:zen-theme-change");
}

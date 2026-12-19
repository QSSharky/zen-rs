// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `observe` — tracker_ops.rs.
// `src/zen/sync/ZenSpacesSync.sys.mjs:105` (Q2905): the
// application-observer method — the host-extracted ignoreAll guard,
// the topic-STRICT invalidate leg, the try/catch pending leg with
// the score bump. Probe b352_probe.js O1-O12 + K1. The
// SCORE_INCREMENT_XLARGE ambient constant (services-sync) rides the
// witness value 777.0 (the real value is host-resolved — FINDINGS
// record); the caught object `e` and the syncDebug gate ride
// host-side inside the seams.
use rewritten_rust::zen::sync::tracker_ops::{observe, SIDEBAR_COLLECTED_TOPIC};
use std::cell::{Cell, RefCell};

#[allow(clippy::too_many_arguments)]
fn run_observe(
    ignore_all: bool,
    topic: &str,
    score: &mut f64,
    score_increment: f64,
    invalidate_calls: &Cell<usize>,
    sync_log_messages: &RefCell<Vec<String>>,
    log_error_messages: &RefCell<Vec<String>>,
    pending: Result<bool, ()>,
) {
    observe(
        ignore_all,
        topic,
        score,
        score_increment,
        || invalidate_calls.set(invalidate_calls.get() + 1),
        || pending,
        |message| sync_log_messages.borrow_mut().push(message),
        |message| log_error_messages.borrow_mut().push(message),
    );
}

fn pending_true() -> Result<bool, ()> {
    Ok(true)
}

fn pending_false() -> Result<bool, ()> {
    Ok(false)
}

fn pending_throws() -> Result<bool, ()> {
    Err(())
}

#[test]
fn unit_constant_verbatim() {
    // K1 — the VERBATIM topic constant (ZenSpacesSyncModel.sys.mjs:45).
    assert_eq!(SIDEBAR_COLLECTED_TOPIC, "zen-sidebar-data-collected");
}

#[test]
fn unit_ignore_all_early_return() {
    // O1 — ignoreAll=true: NOTHING fires (no invalidate, no log, no
    // error, score untouched).
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 10.0;
    run_observe(
        true,
        "other-topic",
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_true(),
    );
    assert_eq!(invalidate.get(), 0);
    assert!(logs.borrow().is_empty());
    assert!(errors.borrow().is_empty());
    assert_eq!(score, 10.0);
}

#[test]
fn unit_topic_equal_no_invalidate() {
    // O2 — topic EQUALS the constant: the invalidate leg is skipped;
    // pending=false keeps the score.
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 0.0;
    run_observe(
        false,
        SIDEBAR_COLLECTED_TOPIC,
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_false(),
    );
    assert_eq!(invalidate.get(), 0);
    assert!(logs.borrow().is_empty());
    assert_eq!(score, 0.0);
}

#[test]
fn unit_topic_differs_invalidates() {
    // O3 — topic DIFFERS: invalidate fires exactly once.
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 0.0;
    run_observe(
        false,
        "contextual-identity-created",
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_false(),
    );
    assert_eq!(invalidate.get(), 1);
    assert_eq!(score, 0.0);
}

#[test]
fn behavioral_topic_comparison_is_strict() {
    // O4 — `!==` is STRICT: a case-differing topic counts as differs.
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 0.0;
    run_observe(
        false,
        "Zen-Sidebar-Data-Collected",
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_false(),
    );
    assert_eq!(invalidate.get(), 1);
}

#[test]
fn behavioral_pending_true_bumps_score() {
    // O5 — pending=true: syncLog once + the score bump.
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 100.0;
    run_observe(
        false,
        "t1",
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_true(),
    );
    assert_eq!(logs.borrow().len(), 1);
    assert_eq!(score, 100.0 + 777.0);
}

#[test]
fn behavioral_pending_false_is_quiet() {
    // O6 — pending=false: no log, no bump.
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 42.0;
    run_observe(
        false,
        "t1",
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_false(),
    );
    assert!(logs.borrow().is_empty());
    assert_eq!(score, 42.0);
}

#[test]
fn edge_throw_routes_to_error_leg() {
    // O7 — the pending throw: the error log fires, syncLog does NOT,
    // the score is untouched.
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 42.0;
    run_observe(
        false,
        "t1",
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_throws(),
    );
    assert!(logs.borrow().is_empty());
    assert_eq!(errors.borrow().len(), 1);
    assert_eq!(score, 42.0);
}

#[test]
fn edge_score_accumulates() {
    // O8 — `+=` keeps the prior value (1000 + witness increment).
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 1000.0;
    run_observe(
        false,
        "t1",
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_true(),
    );
    assert_eq!(score, 1000.0 + 777.0);
}

#[test]
fn unit_invalidate_fires_before_try() {
    // O9 — the ORDER: the invalidate leg runs BEFORE the pending leg
    // (the throw path keeps the invalidate).
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 0.0;
    run_observe(
        false,
        "other",
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_throws(),
    );
    assert_eq!(invalidate.get(), 1);
    assert_eq!(errors.borrow().len(), 1);
}

#[test]
fn family_sync_log_message_verbatim() {
    // O10 — the syncLog template with the topic interpolation.
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 0.0;
    run_observe(
        false,
        "my-topic",
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_true(),
    );
    let messages = logs.borrow();
    assert_eq!(messages.len(), 1);
    assert_eq!(
        messages[0],
        "tracker: pending changes after my-topic, requesting sync"
    );
}

#[test]
fn family_error_message_verbatim() {
    // O11 — the console.error message (the caught object rides
    // host-side).
    let invalidate = Cell::new(0);
    let logs = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<String>::new());
    let mut score = 0.0;
    run_observe(
        false,
        "t1",
        &mut score,
        777.0,
        &invalidate,
        &logs,
        &errors,
        pending_throws(),
    );
    let messages = errors.borrow();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0], "ZenSpacesSync: change detection failed:");
}

#[test]
fn purity_deterministic_1000_runs() {
    // O12 — identical inputs give identical trajectories (x1000).
    for i in 0..1000u32 {
        let invalidate = Cell::new(0);
        let logs = RefCell::new(Vec::<String>::new());
        let errors = RefCell::new(Vec::<String>::new());
        let mut score = i as f64;
        run_observe(
            i % 2 == 0,
            "t",
            &mut score,
            777.0,
            &invalidate,
            &logs,
            &errors,
            pending_false(),
        );
        // pending=false: the score never moves (both guard legs keep it).
        assert_eq!(score, i as f64);
    }
}

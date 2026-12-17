// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `notify()` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:495` (Q0550 — size 3):
// the boosts-data update broadcast. Citation: ZenBoostsManager.
// sys.mjs:495 — the queue row Q0550 (exact line, no range). Pins
// from probe b170_probe.js N1–N3, P-N (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only —
// the B169 audit lesson: foreign file:line comments are competing
// FIRST citation edges): `kill_other_editor_instances` (Q0455 —
// the B169 broadcast shape), `browsers` (Q0728), `current_browser`
// (Q0729).
use rewritten_rust::zen::boosts::manager_ops::notify;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The PORT-OWNED topic literal — pinned EXACTLY here (the
/// «update» topic; the B169 kill sibling carries «kill-editor»).
const UPDATE_TOPIC: &str = "zen-boosts-update";

/// The IN-TEST reference — the broadcast as an explicit two-argument
/// call over the CONSTANT pair; distinct code path from the unit
/// (the `is_moving_tab` test template precedent).
fn ref_broadcast(log: &Log) {
    let l = log.clone();
    let notify_observers = move |subject: Option<u64>, topic: &str| {
        rec(
            &l,
            &format!(
                "obs:notify({}, {})",
                subject.map_or("null".to_string(), |s| s.to_string()),
                topic
            ),
        );
    };
    notify_observers(None, "zen-boosts-update");
}

/// Run the port with a logging seam.
fn run_notify(log: &Log) {
    let l = log.clone();
    notify(move |subject, topic| {
        rec(&l, &format!("{subject:?}|{topic}"));
    });
}

#[test]
fn unit_topic_literal_verbatim() {
    // N1: the seam receives EXACTLY the topic literal
    // «zen-boosts-update» — the «update» suffix VERBATIM (the
    // B169 kill sibling's «kill-editor» topic never leaks in).
    let log = new_log();
    run_notify(&log);
    assert_eq!(log.borrow().clone(), vec![format!("None|{UPDATE_TOPIC}")]);
}

#[test]
fn unit_subject_literal_null() {
    // N1 — THE NULL PIN: the subject is the literal NULL — the
    // port passes `None`; a `Some(fabricated)` subject port would
    // fail this pin (the undefined-vs-null differential).
    let log = new_log();
    let l = log.clone();
    notify(move |subject, _| rec(&l, &format!("{subject:?}")));
    assert_eq!(log.borrow().clone(), vec!["None".to_string()]);
}

#[test]
fn unit_single_hop_no_return() {
    // N3: ONE call → EXACTLY ONE hop; the unit returns NOTHING
    // (the JS undefined — the port's `()` mirrors it).
    let log = new_log();
    run_notify(&log);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_reference_equivalence() {
    // The port's logged argument pair equals the IN-TEST reference
    // encoding over the same log shape.
    let log_port = new_log();
    let l = log_port.clone();
    notify(move |subject, topic| {
        rec(
            &l,
            &format!(
                "obs:notify({}, {})",
                subject.map_or("null".to_string(), |s| s.to_string()),
                topic
            ),
        );
    });
    let log_ref = new_log();
    ref_broadcast(&log_ref);
    assert_eq!(log_port.borrow().clone(), log_ref.borrow().clone());
    assert_eq!(log_ref.borrow()[0], "obs:notify(null, zen-boosts-update)");
}

#[test]
fn unit_repeated_calls_identical_hops() {
    // N3/K4-shape: N calls → N IDENTICAL hops (no dedup — the
    // «data updated» signal fires per call).
    let log = new_log();
    let l = log.clone();
    let seam = move || {
        let l2 = l.clone();
        notify(move |subject, topic| rec(&l2, &format!("{subject:?}|{topic}")));
    };
    for _ in 0..5 {
        seam();
    }
    let tags = log.borrow().clone();
    assert_eq!(tags.len(), 5);
    assert!(tags.iter().all(|t| t == &format!("None|{UPDATE_TOPIC}")));
}

#[test]
fn unit_purity_x1000() {
    // P-N: 1000 calls — EXACTLY one hop per call, always the same
    // constant pair (the unit holds no state).
    let log = new_log();
    for i in 0..1000 {
        let l = log.clone();
        notify(move |subject, topic| rec(&l, &format!("{subject:?}|{topic}")));
        assert_eq!(log.borrow().len(), i + 1);
        assert_eq!(log.borrow()[i], format!("None|{UPDATE_TOPIC}"));
    }
}

#[test]
fn unit_security_zero_input_surface() {
    // N3 — SECURITY: the unit has NO input surface — the seam
    // receives ONLY the constant pair (null subject + literal
    // topic). Inert payloads are INCONCEIVABLE as inputs here.
    let log = new_log();
    run_notify(&log);
    let tags = log.borrow().clone();
    assert_eq!(tags, vec![format!("None|{UPDATE_TOPIC}")]);
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `kill_other_editor_instances` (Q0455 — the B169
    // broadcast shape, its own binary) and the multi-window pair
    // `browsers`/`current_browser` (Q0728/Q0729 — their own
    // binaries): the units share NO state — an adversarial
    // interleaving never cross-wires the TOPICS (probe P-T2).
    let log = new_log();
    let (l1, l2) = (log.clone(), log.clone());
    notify(move |_, topic| rec(&l1, topic));
    rewritten_rust::zen::boosts::editor_ops::kill_other_editor_instances(move |_, topic| {
        rec(&l2, topic);
    });
    assert_eq!(
        log.borrow().clone(),
        vec![
            UPDATE_TOPIC.to_string(),
            "zen-boosts-kill-editor".to_string(),
        ]
    );
    // the two broadcast topics are DIFFERENT constants — the
    // differential pin (probe N2).
    assert_ne!(UPDATE_TOPIC, "zen-boosts-kill-editor");
}

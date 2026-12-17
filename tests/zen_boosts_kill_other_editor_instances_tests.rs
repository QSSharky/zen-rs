// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `killOtherEditorInstances()` —
// `src/zen/boosts/ZenBoostsEditor.mjs:201` (Q0455 — size 3): the
// one-shot editor-kill broadcast. Citation: ZenBoostsEditor.mjs:201
// — the queue row Q0455 (exact line, no range). Pins from probe
// b169_probe.js K1–K4, P-K (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only):
// `are_tabs_on_right_side` (Q0573), `get_element_by_id` (Q0578/
// Q0641 pair).
use rewritten_rust::zen::boosts::editor_ops::kill_other_editor_instances;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The IN-TEST reference — the broadcast as an explicit two-argument
/// call over the CONSTANT pair; distinct code path from the unit
/// (the `is_moving_tab` test template precedent).
fn ref_broadcast(log: &Log) {
    let l = log.clone();
    let notify = move |subject: Option<u64>, topic: &str| {
        rec(
            &l,
            &format!(
                "obs:notify({}, {})",
                subject.map_or("null".to_string(), |s| s.to_string()),
                topic
            ),
        );
    };
    notify(None, "zen-boosts-kill-editor");
}

#[test]
fn unit_topic_literal_verbatim() {
    // K1+K2: the seam receives EXACTLY the topic literal
    // «zen-boosts-kill-editor» — the «kill-editor» suffix VERBATIM
    // (no camelCase variant, no drift).
    let log = new_log();
    let l = log.clone();
    kill_other_editor_instances(move |_, topic| rec(&l, topic));
    assert_eq!(
        log.borrow().clone(),
        vec!["zen-boosts-kill-editor".to_string()]
    );
}

#[test]
fn unit_subject_literal_null() {
    // K1 — THE NULL PIN: the subject is the literal NULL — the
    // port passes `None`; a `Some(fabricated)` subject port would
    // fail this pin (undefined-vs-null differential).
    let log = new_log();
    let l = log.clone();
    kill_other_editor_instances(move |subject, _| {
        rec(&l, &format!("{subject:?}"));
    });
    assert_eq!(log.borrow().clone(), vec!["None".to_string()]);
}

#[test]
fn unit_single_hop_no_return() {
    // K3: ONE call → EXACTLY ONE hop; the unit returns NOTHING
    // (the JS undefined — the port's `()` mirrors it).
    let log = new_log();
    let l = log.clone();
    kill_other_editor_instances(move |_, _| rec(&l, "hop"));
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_repeated_calls_identical_hops() {
    // K4: N calls → N IDENTICAL hops — the unit deduplicates
    // nothing (the «only one editor instance» policy lives
    // OUTSIDE this unit).
    let log = new_log();
    let l = log.clone();
    let seam = move || {
        let l2 = l.clone();
        kill_other_editor_instances(move |_, topic| rec(&l2, topic));
    };
    for _ in 0..5 {
        seam();
    }
    let tags = log.borrow().clone();
    assert_eq!(tags.len(), 5);
    assert!(tags.iter().all(|t| t == "zen-boosts-kill-editor"));
}

#[test]
fn unit_reference_equivalence() {
    // The port's logged argument pair equals the IN-TEST
    // reference encoding over the same log shape.
    let log_port = new_log();
    let l = log_port.clone();
    kill_other_editor_instances(move |subject, topic| {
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
    assert_eq!(
        log_ref.borrow()[0],
        "obs:notify(null, zen-boosts-kill-editor)"
    );
}

#[test]
fn unit_purity_x1000() {
    // P-K: 1000 calls — EXACTLY one hop per call, always the same
    // constant pair (the unit holds no state).
    let log = new_log();
    for i in 0..1000 {
        let l = log.clone();
        kill_other_editor_instances(move |subject, topic| {
            rec(&l, &format!("{subject:?}|{topic}"));
        });
        assert_eq!(log.borrow().len(), i + 1);
        assert_eq!(log.borrow()[i], "None|zen-boosts-kill-editor");
    }
}

#[test]
fn unit_security_zero_input_surface() {
    // K3 — SECURITY: the unit has NO input surface — the seam
    // receives ONLY the constant pair (null subject + literal
    // topic). Inert payloads are INCONCEIVABLE as inputs here;
    // nothing caller-controlled ever reaches the observer side.
    let log = new_log();
    let l = log.clone();
    kill_other_editor_instances(move |subject, topic| {
        rec(&l, &format!("{subject:?}|{topic}"));
    });
    let tags = log.borrow().clone();
    assert_eq!(tags, vec!["None|zen-boosts-kill-editor".to_string()]);
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `areTabsOnRightSide` (Q0573 in its own binary)
    // and the `getElementById` pair (Q0578/Q0641 in their own
    // binaries): the units share NO state — an adversarial
    // interleaving never cross-wires. (Sibling rows are referenced
    // BY NAME ONLY — the B169 audit lesson: a foreign file:line in
    // a comment creates a competing FIRST citation edge that can
    // hijack a colliding-name row's attribution.)
    let log = new_log();
    let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
    kill_other_editor_instances(move |_, topic| rec(&l1, topic));
    rewritten_rust::zen::boosts::manager_ops::are_tabs_on_right_side(move |key| {
        rec(&l2, key);
        true
    });
    let pair_hit = rewritten_rust::zen::boosts::selector_ops::get_element_by_id("sel", move |id| {
        rec(&l3, id);
        Some(41)
    });
    assert_eq!(pair_hit, Some(41));
    assert_eq!(
        log.borrow().clone(),
        vec![
            "zen-boosts-kill-editor".to_string(),
            "zen.tabs.vertical.right-side".to_string(),
            "sel".to_string(),
        ]
    );
}

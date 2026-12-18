// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `observe(subject, topic)` — the boost-dialog
// kill observer. TWO queue rows, ONE port (the identical-body pair; the
// clamp Q0598/Q1770/Q1812/Q1968 multi-attribution precedent):
// Citation: ZenBoostReceiveDialog.mjs:92 (queue row Q0418) AND
// ZenBoostShareDialog.mjs:121 (queue row Q0424) — each queue row's OWN
// line, exact, no range. The two dialogs carry the IDENTICAL body
// (`if (topic === KILL_TOPIC) { this.win.close(); }`) and the IDENTICAL
// KILL_TOPIC literal (ReceiveDialog:11, ShareDialog:17). NAME COLLISION:
// the canonical `observe` is flat-exported by zen::mods (and carried by
// zen::boosts::manager_ops — Q0524); this binary imports the FULL module
// path (the store_path / glance-observe precedent). Pins from probe
// b245_probe.js O1–O5 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::boosts::share_dialog::observe;
use std::cell::RefCell;

/// The port-side runner: records each `win.close()` leg.
fn run_observe(order: &RefCell<Vec<String>>, subject: u64, topic: &str) {
    observe(subject, topic, || {
        order.borrow_mut().push("close".to_string());
    });
}

/// Independent test reference for the original bodies
/// (ZenBoostReceiveDialog.mjs:92-96 / ZenBoostShareDialog.mjs:121-125):
/// the STRICT equality on the kill topic; the dead subject never read.
fn reference_observe(order: &RefCell<Vec<String>>, subject: u64, topic: &str) {
    let kill_topic = "zen-boosts-kill-share";
    if topic == kill_topic {
        order.borrow_mut().push("close".to_string());
    }
    let _ = subject;
}

#[test]
fn unit_kill_topic_closes_once() {
    // Probe O1: the exact kill topic fires the close leg exactly once.
    let port = RefCell::new(Vec::new());
    run_observe(&port, 0, "zen-boosts-kill-share");
    assert_eq!(*port.borrow(), vec!["close".to_string()]);
}

#[test]
fn unit_other_topic_silent() {
    // Probe O2: a different topic (the Q0550 update broadcast) is silent.
    let port = RefCell::new(Vec::new());
    run_observe(&port, 0, "zen-boosts-update");
    assert!(port.borrow().is_empty());
}

#[test]
fn unit_case_sensitive() {
    // Probe O3: `===` is strict — a case-differing topic does NOT match.
    let port = RefCell::new(Vec::new());
    run_observe(&port, 0, "ZEN-BOOSTS-KILL-SHARE");
    assert!(port.borrow().is_empty());
}

#[test]
fn unit_family_differential() {
    // Probe O4: the near-miss family — the three one-liner topics never
    // share a literal (kill-editor Q0455 / update Q0550 / suffix variants).
    let port = RefCell::new(Vec::new());
    run_observe(&port, 0, "zen-boosts-kill-editor");
    run_observe(&port, 0, "zen-boosts-kill-sharex");
    run_observe(&port, 0, "zen-boosts-disable-zap");
    run_observe(&port, 0, "zen-boosts-kill");
    assert!(port.borrow().is_empty());
}

#[test]
fn unit_empty_topic_silent() {
    // The empty string is a distinct value — no leg.
    let port = RefCell::new(Vec::new());
    run_observe(&port, 0, "");
    assert!(port.borrow().is_empty());
}

#[test]
fn unit_dead_subject_parameter() {
    // Probe O5: the subject is DEAD (the body never reads it — the B226
    // dead-param carry `_subject`); any value yields the same result.
    let port = RefCell::new(Vec::new());
    run_observe(&port, 0, "zen-boosts-kill-share");
    run_observe(&port, 42, "zen-boosts-kill-share");
    run_observe(&port, u64::MAX, "zen-boosts-kill-share");
    assert_eq!(port.borrow().len(), 3);
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference over the topic
    // matrix: kill topic + near-misses + empty + the differential family.
    let cases: [(&str, u64); 8] = [
        ("zen-boosts-kill-share", 0),
        ("zen-boosts-kill-share", 42),
        ("ZEN-BOOSTS-KILL-SHARE", 0),
        ("zen-boosts-update", 7),
        ("zen-boosts-kill-editor", 0),
        ("zen-boosts-kill-sharex", 0),
        ("", 0),
        ("zen-boosts-kill-share ", 0),
    ];
    for (topic, subject) in cases {
        let port = RefCell::new(Vec::new());
        let reference = RefCell::new(Vec::new());
        run_observe(&port, subject, topic);
        reference_observe(&reference, subject, topic);
        assert_eq!(*port.borrow(), *reference.borrow(), "topic {topic:?}");
    }
}

#[test]
fn unit_repeated_calls_independent() {
    // Two consecutive kill-topic invocations: each fires its own leg
    // (the observer may be notified repeatedly — the port holds no state).
    let port = RefCell::new(Vec::new());
    run_observe(&port, 0, "zen-boosts-kill-share");
    run_observe(&port, 0, "zen-boosts-kill-share");
    assert_eq!(port.borrow().len(), 2);
}

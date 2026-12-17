// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `_isOwner(closeSeq)` —
// `src/zen/common/modules/ZenUIManager.mjs:622` (Q0812 — size 3):
// the urlbar ownership delegation. Citation: ZenUIManager.mjs:622 —
// the queue row Q0812 (exact line, no range). Pins from probe
// b171_probe.js I1–I4, P-I (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only —
// the B169 audit lesson: foreign file:line comments are competing
// FIRST citation edges): `generateUuidv4` (Q0819 — its own binary),
// `update` (Q0823 — its own binary).
use rewritten_rust::zen::common::urlbar_delegates::is_owner;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The IN-TEST reference — the delegation as an explicit one-argument
/// call; distinct code path from the unit (the `is_moving_tab` test
/// template precedent).
fn ref_is_owner(close_seq: u32, answer: bool, log: &Log) -> bool {
    let l = log.clone();
    let is_owner_seam = move |seq: u32| {
        rec(&l, &format!("urlbar:isOwner({seq})"));
        answer
    };
    is_owner_seam(close_seq)
}

/// Run the port with a logging seam over the given answer.
fn run_is_owner(close_seq: u32, answer: bool, log: &Log) -> bool {
    let l = log.clone();
    is_owner(close_seq, move |seq| {
        rec(&l, &format!("urlbar:isOwner({seq})"));
        answer
    })
}

#[test]
fn unit_close_seq_forwarded_verbatim() {
    // I1: the seam receives EXACTLY the close_seq — no coercion, no
    // offset; the boundary values (0, u32::MAX) forward too (I2).
    let log = new_log();
    run_is_owner(7, true, &log);
    assert_eq!(log.borrow().clone(), vec!["urlbar:isOwner(7)".to_string()]);
    let log2 = new_log();
    run_is_owner(0, true, &log2);
    run_is_owner(u32::MAX, false, &log2);
    assert_eq!(
        log2.borrow().clone(),
        vec![
            "urlbar:isOwner(0)".to_string(),
            "urlbar:isOwner(4294967295)".to_string(),
        ]
    );
}

#[test]
fn unit_answer_passes_verbatim_both_polarities() {
    // I2: true/false answers pass back VERBATIM — the delegation
    // never coerces, never inverts.
    let log = new_log();
    assert!(run_is_owner(1, true, &log));
    let log2 = new_log();
    assert!(!run_is_owner(2, false, &log2));
}

#[test]
fn unit_seam_called_exactly_once_no_cache() {
    // I3: ONE call → EXACTLY ONE hop; identical repeated calls
    // produce IDENTICAL hops (nothing cached, nothing deduped).
    let log = new_log();
    run_is_owner(3, true, &log);
    run_is_owner(3, true, &log);
    assert_eq!(log.borrow().clone(), vec!["urlbar:isOwner(3)"; 2]);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 4 cells (close_seq × answer) × the reference:
    // the port equals the IN-TEST reference (return AND logged tag)
    // on EVERY cell.
    for &close_seq in &[7u32, 0, u32::MAX, 42] {
        for &answer in &[true, false] {
            let log_port = new_log();
            let got = run_is_owner(close_seq, answer, &log_port);
            let log_ref = new_log();
            let want = ref_is_owner(close_seq, answer, &log_ref);
            assert_eq!(got, want, "seq={close_seq} answer={answer}");
            assert_eq!(log_port.borrow().clone(), log_ref.borrow().clone());
        }
    }
}

#[test]
fn unit_purity_x1000() {
    // P-I: 1000 alternating calls — one hop each, the answer
    // follows the injected value (the unit holds no state).
    let log = new_log();
    for i in 0..1000u32 {
        let answer = i % 2 == 0;
        let l = log.clone();
        let got = is_owner(i, move |seq| {
            rec(&l, &format!("urlbar:isOwner({seq})"));
            answer
        });
        assert_eq!(got, answer, "i={i}");
        assert_eq!(log.borrow()[i as usize], format!("urlbar:isOwner({i})"));
    }
}

#[test]
fn unit_security_inert_payloads_never_reach_seam() {
    // SECURITY: the ONLY caller-controlled value is close_seq — an
    // inert payload (0 / u32::MAX) forwards as a NUMBER; no string
    // surface exists at all (the parameter is u32, not &str), so no
    // injection-shaped input is even expressible.
    let log = new_log();
    run_is_owner(0, true, &log);
    run_is_owner(u32::MAX, true, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "urlbar:isOwner(0)".to_string(),
            "urlbar:isOwner(4294967295)".to_string(),
        ]
    );
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `generateUuidv4` (Q0819 — its own binary) and
    // `update` (Q0823 — its own binary): the units share NO state —
    // an adversarial interleaving never cross-wires the seams
    // (probe P-T2 shape; siblings by NAME ONLY).
    let log = new_log();
    let (l1, l2) = (log.clone(), log.clone());
    is_owner(5, move |seq| {
        rec(&l1, &format!("isOwner({seq})"));
        true
    });
    rewritten_rust::zen::common::urlbar_delegates::update(true, move |attr, visible| {
        rec(&l2, &format!("{attr}|{visible}"));
    });
    assert_eq!(
        log.borrow().clone(),
        vec![
            "isOwner(5)".to_string(),
            "zen-has-bookmarks|true".to_string(),
        ]
    );
}

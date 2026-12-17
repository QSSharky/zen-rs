// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `generateUuidv4()` —
// `src/zen/common/modules/ZenUIManager.mjs:653` (Q0819 — size 3):
// the two-hop Services.uuid chain. Citation: ZenUIManager.mjs:653 —
// the queue row Q0819 (exact line, no range). Pins from probe
// b171_probe.js G1–G4, P-G (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only —
// the B169 audit lesson: foreign file:line comments are competing
// FIRST citation edges): `_isOwner` (Q0812 — its own binary),
// `update` (Q0823 — its own binary).
use rewritten_rust::zen::common::urlbar_delegates::generate_uuidv4;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The PORT-OWNED uuid-string literal — pinned EXACTLY here (the
/// answer shape the host's toString() produces; the port NEVER
/// fabricates its own).
const UUID_STR: &str = "a1b2c3d4-e5f6-4a7b-8c9d-0e1f2a3b4c5d";

/// The IN-TEST reference — the chain as an explicit two-seam call;
/// distinct code path from the unit (the `is_moving_tab` test
/// template precedent).
fn ref_chain(handle: u64, answer: String, log: &Log) -> String {
    let l = log.clone();
    let generate_uuid = move || {
        rec(&l, "uuid:generateUUID()");
        handle
    };
    let l2 = log.clone();
    let uuid_to_string = move |h: u64| {
        rec(&l2, &format!("uuid:toString({h})"));
        answer
    };
    uuid_to_string(generate_uuid())
}

/// Run the port with logging seams over the handle + answer.
fn run_chain(handle: u64, answer: String, log: &Log) -> String {
    let l = log.clone();
    let generate_uuid = move || {
        rec(&l, "uuid:generateUUID()");
        handle
    };
    let l2 = log.clone();
    let uuid_to_string = move |h: u64| {
        rec(&l2, &format!("uuid:toString({h})"));
        answer
    };
    generate_uuidv4(generate_uuid, uuid_to_string)
}

#[test]
fn unit_hop_order_generate_before_tostring() {
    // G1 — THE ORDER PIN: hop 1 generateUUID FIRST, hop 2 toString
    // SECOND; a swapped chain would fabricate (toString of nothing).
    let log = new_log();
    run_chain(11, UUID_STR.to_string(), &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "uuid:generateUUID()".to_string(),
            "uuid:toString(11)".to_string(),
        ]
    );
}

#[test]
fn unit_handle_forwarded_verbatim() {
    // G2: toString receives EXACTLY the handle generateUUID
    // returned — no second generation, no swap, no re-query.
    let log = new_log();
    run_chain(77, UUID_STR.to_string(), &log);
    let tags = log.borrow().clone();
    assert_eq!(tags[1], "uuid:toString(77)");
    assert_eq!(
        tags.iter()
            .filter(|t| t.starts_with("uuid:generateUUID"))
            .count(),
        1
    );
}

#[test]
fn unit_answer_verbatim_never_fabricated() {
    // G3: the toString result passes back AS-IS — the canonical
    // literal AND the empty string (the port never builds its own
    // uuid text).
    let log = new_log();
    assert_eq!(run_chain(1, UUID_STR.to_string(), &log), UUID_STR);
    let log2 = new_log();
    assert_eq!(run_chain(2, String::new(), &log2), "");
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 3 handles × 2 answers × the reference: the port
    // equals the IN-TEST reference (return AND logged tags) on
    // EVERY cell.
    for &handle in &[11u64, 0, u64::MAX] {
        for answer in [UUID_STR.to_string(), String::new()] {
            let log_port = new_log();
            let got = run_chain(handle, answer.clone(), &log_port);
            let log_ref = new_log();
            let want = ref_chain(handle, answer.clone(), &log_ref);
            assert_eq!(got, want, "handle={handle}");
            assert_eq!(log_port.borrow().clone(), log_ref.borrow().clone());
        }
    }
}

#[test]
fn unit_purity_x1000() {
    // P-G: 1000 calls — EXACTLY two hops per call, order stable,
    // handle follows the injected value (the unit holds no state).
    let log = new_log();
    for i in 0..1000u64 {
        let l = log.clone();
        let l2 = log.clone();
        let got = generate_uuidv4(
            move || {
                rec(&l, "uuid:generateUUID()");
                i
            },
            move |h| {
                rec(&l2, &format!("uuid:toString({h})"));
                UUID_STR.to_string()
            },
        );
        assert_eq!(got, UUID_STR, "i={i}");
        assert_eq!(log.borrow()[2 * i as usize], "uuid:generateUUID()");
        assert_eq!(
            log.borrow()[2 * i as usize + 1],
            format!("uuid:toString({i})")
        );
    }
}

#[test]
fn unit_security_zero_input_surface() {
    // G4 — SECURITY: the unit has NO input surface — the seams are
    // called with NOTHING caller-controlled; inert payloads are
    // INCONCEIVABLE as inputs here.
    let log = new_log();
    run_chain(3, UUID_STR.to_string(), &log);
    let tags = log.borrow().clone();
    assert_eq!(tags.len(), 2);
    assert_eq!(tags[0], "uuid:generateUUID()");
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `_isOwner` (Q0812 — its own binary) and `update`
    // (Q0823 — its own binary): the units share NO state — an
    // adversarial interleaving never cross-wires the seams (probe
    // P-T2 shape; siblings by NAME ONLY).
    let log = new_log();
    let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
    rewritten_rust::zen::common::urlbar_delegates::is_owner(9, move |seq| {
        rec(&l1, &format!("isOwner({seq})"));
        true
    });
    generate_uuidv4(
        move || {
            rec(&l2, "gen");
            4
        },
        move |h| {
            rec(&l3, &format!("str({h})"));
            UUID_STR.to_string()
        },
    );
    assert_eq!(
        log.borrow().clone(),
        vec![
            "isOwner(9)".to_string(),
            "gen".to_string(),
            "str(4)".to_string()
        ]
    );
}

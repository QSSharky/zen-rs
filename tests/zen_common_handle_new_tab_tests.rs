// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `handleNewTab(...args)` —
// `src/zen/common/modules/ZenUIManager.mjs:576` (Q0808 — size 3):
// the rest-args delegation over the urlbar host. Citation:
// ZenUIManager.mjs:576 — the queue row Q0808 (exact line, no
// range). Pins from probe b172_probe.js H1–H4, P-H (Node v24
// host-language reimplementation; NOT original-code runs).
// Siblings (name-only — the B169 audit lesson: foreign file:line
// comments are competing FIRST citation edges): `is_owner` (Q0812 —
// its own binary), `update` (Q0823 — its own binary).
use rewritten_rust::zen::common::urlbar_delegates::{handle_new_tab, NewTabArgs};

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The IN-TEST reference — the delegation as an explicit carrier
/// hand-off; distinct code path from the unit (the `is_moving_tab`
/// test template precedent).
fn ref_handle_new_tab(answer: bool, log: &Log) -> bool {
    let l = log.clone();
    let args = NewTabArgs;
    let handle_new_tab_seam = move |carrier: &NewTabArgs| {
        let _ = carrier;
        rec(&l, "urlbar:handleNewTab");
        answer
    };
    handle_new_tab_seam(&args)
}

/// Run the port with a logging seam over the given answer.
fn run_handle_new_tab(answer: bool, log: &Log) -> bool {
    let l = log.clone();
    let args = NewTabArgs;
    handle_new_tab(&args, move |carrier| {
        let _ = carrier;
        rec(&l, "urlbar:handleNewTab");
        answer
    })
}

#[test]
fn unit_seam_receives_carrier_exactly_once() {
    // H1: the delegation hands the carrier to the seam EXACTLY
    // ONCE per call — no duplicate dispatch, no skip (the rest-args
    // shape is opaque at this boundary; the ZST carrier makes
    // identity/value pins degenerate by construction — the call
    // count is the observable pin, the B169 degenerate-reference
    // lesson applied).
    let calls = Rc::new(RefCell::new(0usize));
    let c = calls.clone();
    let args = NewTabArgs;
    handle_new_tab(&args, move |carrier| {
        let _ = carrier;
        *c.borrow_mut() += 1;
        true
    });
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn unit_answer_verbatim_both_polarities() {
    // H2: the boolean answer passes back VERBATIM — the delegation
    // never coerces, never inverts (the controller's {boolean}
    // return, observed shape).
    let log = new_log();
    assert!(run_handle_new_tab(true, &log));
    let log2 = new_log();
    assert!(!run_handle_new_tab(false, &log2));
}

#[test]
fn unit_single_hop_no_cache() {
    // H4: ONE call → EXACTLY ONE hop; identical repeated calls
    // produce IDENTICAL hops (nothing cached, nothing deduped).
    let log = new_log();
    run_handle_new_tab(true, &log);
    run_handle_new_tab(true, &log);
    assert_eq!(log.borrow().clone(), vec!["urlbar:handleNewTab"; 2]);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — both answer polarities × the reference: the
    // port equals the IN-TEST reference (return AND logged tag) on
    // EVERY cell.
    for &answer in &[true, false] {
        let log_port = new_log();
        let got = run_handle_new_tab(answer, &log_port);
        let log_ref = new_log();
        let want = ref_handle_new_tab(answer, &log_ref);
        assert_eq!(got, want, "answer={answer}");
        assert_eq!(log_port.borrow().clone(), log_ref.borrow().clone());
    }
}

#[test]
fn unit_purity_x1000() {
    // P-H: 1000 calls — the answer follows the injected host value
    // (the unit holds no state).
    let log = new_log();
    for i in 0..1000u32 {
        let answer = i % 2 == 0;
        let l = log.clone();
        let got = handle_new_tab(&NewTabArgs, move |_| {
            rec(&l, "urlbar:handleNewTab");
            answer
        });
        assert_eq!(got, answer, "i={i}");
    }
    assert_eq!(log.borrow().len(), 1000);
}

#[test]
fn unit_security_inert_payloads_never_reach_seam() {
    // SECURITY: the ONLY surface is the opaque carrier — no string
    // or numeric value exists at this boundary, so no
    // injection-shaped input is even expressible; the seam receives
    // the carrier and nothing else.
    let log = new_log();
    run_handle_new_tab(true, &log);
    let tags = log.borrow().clone();
    assert_eq!(tags, vec!["urlbar:handleNewTab".to_string()]);
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `is_owner` (Q0812 — its own binary) and `update`
    // (Q0823 — its own binary): the units share NO state — an
    // adversarial interleaving never cross-wires the seams (probe
    // P-T2 shape; siblings by NAME ONLY).
    let log = new_log();
    let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
    handle_new_tab(&NewTabArgs, move |_| {
        rec(&l1, "newtab");
        true
    });
    rewritten_rust::zen::common::urlbar_delegates::is_owner(4, move |seq| {
        rec(&l2, &format!("isOwner({seq})"));
        true
    });
    rewritten_rust::zen::common::urlbar_delegates::update(false, move |attr, v| {
        rec(&l3, &format!("{attr}|{v}"));
    });
    assert_eq!(
        log.borrow().clone(),
        vec![
            "newtab".to_string(),
            "isOwner(4)".to_string(),
            "zen-has-bookmarks|false".to_string(),
        ]
    );
}

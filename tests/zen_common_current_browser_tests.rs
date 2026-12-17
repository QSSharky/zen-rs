// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `static get currentBrowser()` —
// `src/zen/common/modules/ZenCommonUtils.mjs:35` (Q0729 — size 3):
// the most-recent-window getter. Citation: ZenCommonUtils.mjs:35 —
// the queue row Q0729 (exact line, no range). Pins from probe
// b170_probe.js B2–B5, P-B (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only —
// the B169 audit lesson: foreign file:line comments are competing
// FIRST citation edges): `browsers` (Q0728 — its own binary),
// `notify` (Q0550).
use rewritten_rust::zen::common::multi_window::{browsers, current_browser};

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The PORT-OWNED aURL literal — pinned EXACTLY here (SHARED with
/// the Q0728 sibling — the B4 pin; ONE literal, two getters).
const AURL: &str = "navigator:browser";

/// The IN-TEST reference — the getter as an explicit one-argument
/// call with the aURL written out; distinct code path from the
/// unit (the `is_moving_tab` test template precedent).
fn ref_current_browser(answer: Option<u64>, log: &Log) -> Option<u64> {
    let l = log.clone();
    let get_most_recent_window = move |aurl: &str| {
        rec(&l, aurl);
        answer
    };
    get_most_recent_window("navigator:browser")
}

/// Run the port with a logging seam over the given answer.
fn run_current_browser(answer: Option<u64>, log: &Log) -> Option<u64> {
    let l = log.clone();
    current_browser(move |aurl| {
        rec(&l, aurl);
        answer
    })
}

#[test]
fn unit_aurl_literal_verbatim() {
    // B2: the seam receives EXACTLY «navigator:browser» — the
    // colon-scheme aURL VERBATIM; the same literal the Q0728
    // sibling forwards (B4 shared-literal pin).
    let log = new_log();
    run_current_browser(Some(62), &log);
    assert_eq!(log.borrow().clone(), vec![AURL.to_string()]);
}

#[test]
fn unit_present_window_passes_verbatim() {
    // B2: the PRESENT window answer passes back VERBATIM — 62,
    // the boundary Some(0) and the u64 extreme (the API MAY
    // answer null — the return is `Option<u64>`, NOT `u64`: the
    // nullability differential vs the Q0728 enumerator).
    let log = new_log();
    assert_eq!(run_current_browser(Some(62), &log), Some(62));
    assert_eq!(run_current_browser(Some(0), &log), Some(0));
    assert_eq!(run_current_browser(Some(u64::MAX), &log), Some(u64::MAX));
}

#[test]
fn unit_null_answer_verbatim_never_fabricated() {
    // B3 — THE NULL PIN: getMostRecentWindow MAY answer null (no
    // matching window) — the getter returns NULL VERBATIM (the
    // port NEVER fabricates a window); Some(0) must NOT be
    // confused with None here (differential pin).
    let log = new_log();
    assert_eq!(run_current_browser(None, &log), None);
    assert_eq!(log.borrow().clone(), vec![AURL.to_string()]);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 4 answers (Some(62)/Some(0)/Some(MAX)/None) ×
    // the reference: the port equals the IN-TEST reference (return
    // AND logged aURL) on EVERY cell.
    for &answer in &[Some(62u64), Some(0), Some(u64::MAX), None] {
        let log_port = new_log();
        let got = run_current_browser(answer, &log_port);
        let log_ref = new_log();
        let want = ref_current_browser(answer, &log_ref);
        assert_eq!(got, want, "answer={answer:?}");
        assert_eq!(log_port.borrow().clone(), log_ref.borrow().clone());
    }
}

#[test]
fn unit_purity_x1000() {
    // P-B: 1000 calls — EXACTLY one hop per call, always the same
    // aURL literal (the unit holds no state).
    let log = new_log();
    for i in 0..1000 {
        let l = log.clone();
        current_browser(move |aurl| {
            rec(&l, aurl);
            Some(62)
        });
        assert_eq!(log.borrow().len(), i + 1);
        assert_eq!(log.borrow()[i], AURL);
    }
}

#[test]
fn unit_security_zero_input_surface() {
    // SECURITY: the getter has NO input surface — the aURL is the
    // CONSTANT literal; nothing caller-controlled ever reaches the
    // window-manager seam. Inert payloads are INCONCEIVABLE here.
    let log = new_log();
    run_current_browser(Some(62), &log);
    let tags = log.borrow().clone();
    assert_eq!(tags, vec![AURL.to_string()]);
}

#[test]
fn unit_no_cross_hop_with_sibling_seam() {
    // B5 — THE SEAM-KIND PIN: `current_browser` calls ONLY
    // getMostRecentWindow; the sibling `browsers` (Q0728) calls
    // ONLY getEnumerator — under interleaving neither getter swaps
    // into the other's seam kind (both forward the SAME aURL —
    // the shared literal — but the answers stay on their own
    // seams).
    let log = new_log();
    let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
    current_browser(move |aurl| {
        rec(&l1, aurl);
        Some(62)
    });
    browsers(move |aurl| {
        rec(&l2, aurl);
        51
    });
    current_browser(move |aurl| {
        rec(&l3, aurl);
        None
    });
    let tags = log.borrow().clone();
    assert_eq!(tags, vec![AURL.to_string(); 3]);
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `browsers` (Q0728 — its own binary) and
    // `notify` (Q0550 — its own binary): the units share NO state
    // — an adversarial interleaving never cross-wires (probe
    // P-T2 shape).
    let log = new_log();
    let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
    current_browser(move |aurl| {
        rec(&l1, aurl);
        Some(62)
    });
    browsers(move |aurl| {
        rec(&l2, aurl);
        51
    });
    rewritten_rust::zen::boosts::manager_ops::notify(move |_, topic| {
        rec(&l3, topic);
    });
    assert_eq!(
        log.borrow().clone(),
        vec![
            AURL.to_string(),
            AURL.to_string(),
            "zen-boosts-update".to_string(),
        ]
    );
}

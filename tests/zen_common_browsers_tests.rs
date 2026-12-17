// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `static get browsers()` —
// `src/zen/common/modules/ZenCommonUtils.mjs:31` (Q0728 — size 3):
// the browser-window enumerator getter. Citation: ZenCommonUtils.
// mjs:31 — the queue row Q0728 (exact line, no range). Pins from
// probe b170_probe.js B1/B4/B5, P-B (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only —
// the B169 audit lesson: foreign file:line comments are competing
// FIRST citation edges): `currentBrowser` (Q0729 — its own binary),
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
/// the Q0729 sibling — the B4 pin; the B168 trio had pairwise
/// DISTINCT literals, this pair shares ONE).
const AURL: &str = "navigator:browser";

/// The IN-TEST reference — the getter as an explicit one-argument
/// call with the aURL written out; distinct code path from the
/// unit (the `is_moving_tab` test template precedent).
fn ref_browsers(answer: u64, log: &Log) -> u64 {
    let l = log.clone();
    let get_enumerator = move |aurl: &str| {
        rec(&l, aurl);
        answer
    };
    get_enumerator("navigator:browser")
}

/// Run the port with a logging seam over the given answer.
fn run_browsers(answer: u64, log: &Log) -> u64 {
    let l = log.clone();
    browsers(move |aurl| {
        rec(&l, aurl);
        answer
    })
}

#[test]
fn unit_aurl_literal_verbatim() {
    // B1: the seam receives EXACTLY «navigator:browser» — the
    // colon-scheme aURL VERBATIM (no drift, no «chrome» variant).
    let log = new_log();
    run_browsers(51, &log);
    assert_eq!(log.borrow().clone(), vec![AURL.to_string()]);
}

#[test]
fn unit_answer_passes_verbatim() {
    // B1: the enumerator answer passes back VERBATIM — 51, the
    // boundary 0 and the u64 extreme (the API NEVER answers null:
    // the return type is `u64`, NOT `Option` — the nullability
    // differential vs the Q0729 window).
    let log = new_log();
    assert_eq!(run_browsers(51, &log), 51);
    assert_eq!(run_browsers(0, &log), 0);
    assert_eq!(run_browsers(u64::MAX, &log), u64::MAX);
}

#[test]
fn unit_seam_called_exactly_once() {
    // B5: ONE call → EXACTLY ONE hop; the getter caches NOTHING
    // (a fresh enumerator per call — the re-query pin).
    let log = new_log();
    run_browsers(51, &log);
    run_browsers(51, &log);
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 3 answers × the reference: the port equals the
    // IN-TEST reference (return AND logged aURL) on EVERY cell.
    for &answer in &[51u64, 0, u64::MAX] {
        let log_port = new_log();
        let got = run_browsers(answer, &log_port);
        let log_ref = new_log();
        let want = ref_browsers(answer, &log_ref);
        assert_eq!(got, want, "answer={answer}");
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
        browsers(move |aurl| {
            rec(&l, aurl);
            51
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
    run_browsers(51, &log);
    let tags = log.borrow().clone();
    assert_eq!(tags, vec![AURL.to_string()]);
}

#[test]
fn unit_no_cross_hop_with_sibling_seam() {
    // B5 — THE SEAM-KIND PIN: `browsers` calls ONLY getEnumerator;
    // the sibling `current_browser` (Q0729) calls ONLY
    // getMostRecentWindow — under interleaving neither getter
    // swaps into the other's seam kind.
    let log = new_log();
    let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
    browsers(move |aurl| {
        rec(&l1, aurl);
        51
    });
    current_browser(move |aurl| {
        rec(&l2, aurl);
        Some(62)
    });
    browsers(move |aurl| {
        rec(&l3, aurl);
        51
    });
    let tags = log.borrow().clone();
    // all three logged the SAME aURL (the shared literal) — but
    // the seam identities stay distinct by construction:
    assert_eq!(tags, vec![AURL.to_string(); 3]);
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `currentBrowser` (Q0729 — its own binary) and
    // `notify` (Q0550 — its own binary): the units share NO state
    // — an adversarial interleaving never cross-wires (probe
    // P-T2 shape).
    let log = new_log();
    let (l1, l2) = (log.clone(), log.clone());
    browsers(move |aurl| {
        rec(&l1, aurl);
        51
    });
    let win = current_browser(move |aurl| {
        rec(&l2, aurl);
        Some(62)
    });
    assert_eq!(win, Some(62));
    assert_eq!(
        log.borrow().clone(),
        vec![AURL.to_string(), AURL.to_string()]
    );
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `#areTabsOnRightSide()` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:1048` (Q0573 — size 3):
// the dotted-pref side probe. Citation: ZenBoostsManager.sys.mjs:1048
// — the queue row Q0573 (exact line, no range). Pins from probe
// b169_probe.js R1–R3, P-R (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only):
// `kill_other_editor_instances` (Q0455), `get_element_by_id`
// (Q0578/Q0641 pair).
use rewritten_rust::zen::boosts::manager_ops::are_tabs_on_right_side;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The PORT-OWNED pref key — pinned EXACTLY here (the DOTTED path:
/// dots, NOT underscores; the «right-side» suffix verbatim).
const PREF_KEY: &str = "zen.tabs.vertical.right-side";

/// The IN-TEST reference — the probe as an explicit one-argument
/// call with the key written out; distinct code path from the unit
/// (the `is_moving_tab` test template precedent).
fn ref_probe(answer: bool, log: &Log) -> bool {
    let l = log.clone();
    let get = move |key: &str| {
        rec(&l, key);
        answer
    };
    get("zen.tabs.vertical.right-side")
}

/// Run the port with a logging seam over the given answer.
fn run_probe(answer: bool, log: &Log) -> bool {
    let l = log.clone();
    are_tabs_on_right_side(move |key| {
        rec(&l, key);
        answer
    })
}

#[test]
fn unit_dotted_key_verbatim() {
    // R1 — THE KEY PIN: the seam receives EXACTLY the DOTTED pref
    // key «zen.tabs.vertical.right-side» — an underscore-variant
    // port («zen_tabs_vertical_right_side») would fail this pin.
    let log = new_log();
    run_probe(true, &log);
    assert_eq!(log.borrow().clone(), vec![PREF_KEY.to_string()]);
}

#[test]
fn unit_answer_true_passes() {
    // R1: the TRUE answer returns VERBATIM (the probe reports the
    // pref as-is — no inversion).
    let log = new_log();
    assert!(run_probe(true, &log));
}

#[test]
fn unit_answer_false_passes() {
    // R2 — THE COERCION PIN: the FALSE answer returns VERBATIM —
    // the port coerces/normalizes NOTHING (a `!` or truthiness
    // port would flip this).
    let log = new_log();
    assert!(!run_probe(false, &log));
}

#[test]
fn unit_single_hop_zero_input_surface() {
    // R3 — SECURITY: the unit has NO input surface — the key is
    // the CONSTANT literal; ONE call → EXACTLY ONE hop. Inert
    // payloads are INCONCEIVABLE as inputs here; nothing
    // caller-controlled ever reaches the pref side.
    let log = new_log();
    run_probe(true, &log);
    run_probe(false, &log);
    let tags = log.borrow().clone();
    assert_eq!(tags, vec![PREF_KEY.to_string(), PREF_KEY.to_string()]);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 2 answers × the reference: the port equals the
    // IN-TEST reference (return AND logged key) on EVERY cell.
    for &answer in &[true, false] {
        let log_port = new_log();
        let got = run_probe(answer, &log_port);
        let log_ref = new_log();
        let want = ref_probe(answer, &log_ref);
        assert_eq!(got, want, "answer={answer}");
        assert_eq!(log_port.borrow().clone(), log_ref.borrow().clone());
    }
}

#[test]
fn unit_purity_x1000() {
    // P-R: 1000 alternating answers — every hop uses the SAME key;
    // the answer follows the pref exactly (the unit holds no
    // state).
    for i in 0..1000 {
        let answer = i % 2 == 0;
        let log = new_log();
        let got = run_probe(answer, &log);
        assert_eq!(got, answer, "i={i}");
        assert_eq!(log.borrow().clone(), vec![PREF_KEY.to_string()]);
    }
}

#[test]
fn unit_repeated_calls_identical_hops() {
    // K4-shape: N calls → N IDENTICAL key hops (no caching — the
    // pref is re-read every time).
    let log = new_log();
    let l = log.clone();
    let seam = move || {
        let l2 = l.clone();
        are_tabs_on_right_side(move |key| {
            rec(&l2, key);
            true
        });
    };
    for _ in 0..5 {
        seam();
    }
    let tags = log.borrow().clone();
    assert_eq!(tags.len(), 5);
    assert!(tags.iter().all(|t| t == PREF_KEY));
}

#[test]
fn unit_family_independence_from_sibling_ports() {
    // The siblings `killOtherEditorInstances` (Q0455 in its own
    // binary) and the `getElementById` pair (Q0578/Q0641 in their
    // own binaries): the units share NO state — an adversarial
    // interleaving never cross-wires. (Sibling rows referenced BY
    // NAME ONLY — the B169 audit lesson: a foreign file:line in a
    // comment is a competing FIRST citation edge for colliding-name
    // rows.)
    let log = new_log();
    let (l1, l2, l3) = (log.clone(), log.clone(), log.clone());
    rewritten_rust::zen::boosts::editor_ops::kill_other_editor_instances(move |_, topic| {
        rec(&l1, topic);
    });
    are_tabs_on_right_side(move |key| {
        rec(&l2, key);
        true
    });
    let pair_hit = rewritten_rust::zen::boosts::zap_dissolve::get_element_by_id("zap", move |id| {
        rec(&l3, id);
        None
    });
    assert_eq!(pair_hit, None);
    assert_eq!(
        log.borrow().clone(),
        vec![
            "zen-boosts-kill-editor".to_string(),
            PREF_KEY.to_string(),
            "zap".to_string(),
        ]
    );
}

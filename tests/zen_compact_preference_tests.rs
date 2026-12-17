// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `get preference()` —
// `src/zen/compact-mode/ZenCompactMode.mjs:158` (Q0958 — size 3):
// the compact-mode preference getter. Citation: ZenCompactMode.mjs:
// 158 — the queue row Q0958 (own line, exact, no range). Pins from
// probe b173_probe.js C1–C4, P-C (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only —
// the B169 audit lesson: foreign file:line comments are competing
// FIRST citation edges): the `_migrationVersion` get/set pair
// (Q0916/Q0917 — their own binary).
use rewritten_rust::zen::compact_mode::compact_state::preference;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The PORT-OWNED attribute literal — pinned EXACTLY here (dashes
/// NOT underscores).
const COMPACT_ATTR: &str = "zen-compact-mode";

/// The IN-TEST reference — the getter as an explicit comparison;
/// distinct code path from the unit (the `is_moving_tab` test
/// template precedent).
fn ref_pref(answer: Option<&str>, log: &Log) -> bool {
    let l = log.clone();
    let get_attribute = move |attr: &str| {
        rec(&l, &format!("doc:getAttribute({attr})"));
        answer.map(str::to_string)
    };
    get_attribute("zen-compact-mode") == Some("true".to_string())
}

/// Run the port with a logging seam over the given answer.
fn run_pref(answer: Option<&str>, log: &Log) -> bool {
    let l = log.clone();
    preference(move |attr| {
        rec(&l, &format!("doc:getAttribute({attr})"));
        answer.map(str::to_string)
    })
}

#[test]
fn unit_attribute_literal_verbatim() {
    // C1 — THE LITERAL PIN: the seam receives EXACTLY
    // «zen-compact-mode» — dashes, NOT underscores (the
    // «zen_compact_mode» variant would fail this pin).
    let log = new_log();
    run_pref(Some("true"), &log);
    assert_eq!(
        log.borrow().clone(),
        vec![format!("doc:getAttribute({COMPACT_ATTR})")]
    );
}

#[test]
fn unit_strict_comparison_matrix() {
    // C2 — the === «true» comparison: ONLY the exact string yields
    // true — «True»/«TRUE»/«1»/«false»/«» all false (case-sensitive
    // strict equality — the truthy-string trap never fires).
    let log = new_log();
    assert!(run_pref(Some("true"), &log));
    for &answer in &[
        Some("True"),
        Some("TRUE"),
        Some("1"),
        Some("false"),
        Some(""),
    ] {
        let l = new_log();
        assert!(!run_pref(answer, &l), "answer={answer:?}");
    }
}

#[test]
fn unit_null_answer_is_false_never_presence() {
    // C3 — THE NULL PIN: a MISSING attribute (getAttribute → None)
    // compares === «true» → FALSE — absence is NEVER presence (the
    // JS null === "true" differential).
    let log = new_log();
    assert!(!run_pref(None, &log));
    assert_eq!(
        log.borrow().clone(),
        vec![format!("doc:getAttribute({COMPACT_ATTR})")]
    );
}

#[test]
fn unit_single_hop_bool_return() {
    // C4: ONE call → EXACTLY ONE hop; the return is the boolean
    // (the JS strict-equality result).
    let log = new_log();
    let r = run_pref(Some("true"), &log);
    assert!(r);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 6 answers × the reference: the port equals the
    // IN-TEST reference (return AND logged tag) on EVERY cell.
    for &answer in &[
        Some("true"),
        Some("True"),
        Some("1"),
        Some("false"),
        Some(""),
        None,
    ] {
        let log_port = new_log();
        let got = run_pref(answer, &log_port);
        let log_ref = new_log();
        let want = ref_pref(answer, &log_ref);
        assert_eq!(got, want, "answer={answer:?}");
        assert_eq!(log_port.borrow().clone(), log_ref.borrow().clone());
    }
}

#[test]
fn unit_purity_x1000() {
    // P-C: 1000 calls — EXACTLY one hop per call, always the same
    // literal (the unit holds no state).
    let log = new_log();
    for i in 0..1000 {
        let l = log.clone();
        let got = preference(move |attr| {
            rec(&l, &format!("doc:getAttribute({attr})"));
            Some("true".to_string())
        });
        assert!(got, "i={i}");
        assert_eq!(log.borrow().len(), i + 1);
        assert_eq!(log.borrow()[i], format!("doc:getAttribute({COMPACT_ATTR})"));
    }
}

#[test]
fn unit_security_zero_input_surface_and_family() {
    // SECURITY: the getter has NO input surface — the seam receives
    // ONLY the constant literal; inert payloads are INCONCEIVABLE.
    // FAMILY: the `_migrationVersion` pair (Q0916/Q0917 — their own
    // binary, name-only) shares NO state — the adversarial
    // interleaving never cross-wires (probe P-T2 shape).
    let log = new_log();
    let (l1, l2) = (log.clone(), log.clone());
    run_pref(Some("true"), &l1);
    rewritten_rust::zen::common::ui_migration::migration_version(move |name, def| {
        rec(&l2, &format!("get({name},{def})"));
        def
    });
    let tags = log.borrow().clone();
    assert_eq!(tags.len(), 2);
    assert_eq!(tags[0], format!("doc:getAttribute({COMPACT_ATTR})"));
    assert!(tags[1].starts_with("get(zen.ui.migration.version,"));
}

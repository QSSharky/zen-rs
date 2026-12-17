// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `get _migrationVersion()` —
// `src/zen/common/sys/ZenUIMigration.sys.mjs:37` (Q0916 — size 3):
// the migration-version getter. Citation: ZenUIMigration.sys.mjs:37
// — the queue row Q0916 (own line, exact, no range). Pins from
// probe b173_probe.js M1–M5, P-M (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only —
// the B169 audit lesson: foreign file:line comments are competing
// FIRST citation edges): the `set _migrationVersion` setter (Q0917
// — its own binary, the SAME canonical name in the `ui_migration_set`
// module — reached there via a full-path call), `preference` (Q0958
// — its own binary). The setter is NOT imported here — the two
// directions share the canonical name and importing both would
// collide (the B169 colliding-name precedent).
use rewritten_rust::zen::common::ui_migration::migration_version;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The PORT-OWNED dotted pref key — pinned EXACTLY here (dots NOT
/// underscores; shared with the setter direction — the M4 pin; the
/// setter module IMPORTS the literal from the getter module — one
/// source of truth).
const PREF_NAME: &str = "zen.ui.migration.version";

/// The IN-TEST reference — the getter as an explicit two-argument
/// call; distinct code path from the unit (the `is_moving_tab` test
/// template precedent).
fn ref_get(answer: i32, log: &Log) -> i32 {
    let l = log.clone();
    let get_int_pref = move |name: &str, def: i32| {
        rec(&l, &format!("prefs:getIntPref({name},{def})"));
        answer
    };
    get_int_pref("zen.ui.migration.version", 0)
}

/// Run the port with a logging seam over the given answer.
fn run_get(answer: i32, log: &Log) -> i32 {
    let l = log.clone();
    migration_version(move |name, def| {
        rec(&l, &format!("prefs:getIntPref({name},{def})"));
        answer
    })
}

#[test]
fn unit_seam_pair_literal_verbatim() {
    // M1 — THE PAIR PIN: the seam receives EXACTLY (PREF_NAME, 0) —
    // the dotted key with DOTS (the underscore-variant «zen_ui_
    // migration_version» would fail this pin) and the default 0.
    let log = new_log();
    run_get(9, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![format!("prefs:getIntPref({PREF_NAME},0)")]
    );
}

#[test]
fn unit_answer_passes_verbatim_boundaries() {
    // M2: the answer passes back VERBATIM — 9, the boundary 0, the
    // negative -1 and the i32 extreme (no coercion, no clamping).
    let log = new_log();
    assert_eq!(run_get(9, &log), 9);
    let log2 = new_log();
    assert_eq!(run_get(0, &log2), 0);
    let log3 = new_log();
    assert_eq!(run_get(-1, &log3), -1);
    let log4 = new_log();
    assert_eq!(run_get(i32::MAX, &log4), i32::MAX);
}

#[test]
fn unit_seam_called_exactly_once_no_cache() {
    // The re-query pin: ONE call → EXACTLY ONE hop; repeated calls
    // re-query (nothing cached between calls).
    let log = new_log();
    run_get(9, &log);
    run_get(9, &log);
    assert_eq!(log.borrow().len(), 2);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 4 answers × the reference: the port equals the
    // IN-TEST reference (return AND logged pair) on EVERY cell.
    for &answer in &[9i32, 0, -1, i32::MAX] {
        let log_port = new_log();
        let got = run_get(answer, &log_port);
        let log_ref = new_log();
        let want = ref_get(answer, &log_ref);
        assert_eq!(got, want, "answer={answer}");
        assert_eq!(log_port.borrow().clone(), log_ref.borrow().clone());
    }
}

#[test]
fn unit_purity_x1000() {
    // P-M: 1000 calls — EXACTLY one hop per call, always the same
    // literal pair (the unit holds no state).
    let log = new_log();
    for i in 0..1000 {
        let l = log.clone();
        let _ = migration_version(move |name, def| {
            rec(&l, &format!("prefs:getIntPref({name},{def})"));
            2
        });
        assert_eq!(log.borrow().len(), i + 1);
        assert_eq!(log.borrow()[i], format!("prefs:getIntPref({PREF_NAME},0)"));
    }
}

#[test]
fn unit_security_zero_input_surface() {
    // SECURITY: the getter has NO input surface — the seam receives
    // ONLY the constant pair (key + default 0). Inert payloads are
    // INCONCEIVABLE as inputs here.
    let log = new_log();
    run_get(9, &log);
    let tags = log.borrow().clone();
    assert_eq!(tags, vec![format!("prefs:getIntPref({PREF_NAME},0)")]);
}

#[test]
fn unit_family_round_trip_with_setter_direction() {
    // M4+M5 — the shared-key pair: BOTH accessor directions address
    // the SAME dotted PREF_NAME. The setter direction (Q0917 — its
    // own binary, SAME canonical name in the `ui_migration_set`
    // module) is invoked via a FULL-PATH call — the two directions
    // never collide at the import level (the B169 precedent); a
    // fake host slot round-trips set(7) → get(7) with both seams
    // logging the identical key.
    let log = new_log();
    let slot = Rc::new(RefCell::new(None::<i32>));
    let (l, s) = (log.clone(), slot.clone());
    rewritten_rust::zen::common::ui_migration_set::migration_version(7, move |name, value| {
        rec(&l, &format!("set({name},{value})"));
        *s.borrow_mut() = Some(value);
    });
    let (l2, s2) = (log.clone(), slot.clone());
    let got = migration_version(move |name, def| {
        rec(&l2, &format!("get({name},{def})"));
        s2.borrow().unwrap_or(def)
    });
    assert_eq!(got, 7);
    assert_eq!(
        log.borrow().clone(),
        vec![format!("set({PREF_NAME},7)"), format!("get({PREF_NAME},0)"),]
    );
}

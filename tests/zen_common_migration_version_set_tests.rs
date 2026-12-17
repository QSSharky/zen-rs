// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::RefCell;
use std::rc::Rc;

// Clean-room unit under test: `set _migrationVersion(value)` —
// `src/zen/common/sys/ZenUIMigration.sys.mjs:41` (Q0917 — size 3):
// the migration-version setter. Citation: ZenUIMigration.sys.mjs:41
// — the queue row Q0917 (own line, exact, no range). Pins from
// probe b173_probe.js M3–M5, P-M (Node v24 host-language
// reimplementation; NOT original-code runs). Siblings (name-only —
// the B169 audit lesson: foreign file:line comments are competing
// FIRST citation edges): the `get _migrationVersion` getter (Q0916
// — its own binary, the SAME canonical name in the `ui_migration`
// module — reached there via a full-path call), `preference` (Q0958
// — its own binary). The getter is NOT imported here — the two
// directions share the canonical name and importing both would
// collide (the B169 precedent).
use rewritten_rust::zen::common::ui_migration_set::migration_version;

/// The shared operation log — every seam call appends its tag; the
/// GLOBAL order is the pin (the probe SEQ model).
type Log = Rc<RefCell<Vec<String>>>;

fn new_log() -> Log {
    Rc::new(RefCell::new(Vec::new()))
}

fn rec(log: &Log, tag: &str) {
    log.borrow_mut().push(tag.to_string());
}

/// The PORT-OWNED dotted pref key — pinned EXACTLY here (SHARED
/// with the getter direction — the M4 pin; the setter module
/// IMPORTS the literal from the getter module — one source of
/// truth).
const PREF_NAME: &str = "zen.ui.migration.version";

/// The IN-TEST reference — the setter as an explicit two-argument
/// call; distinct code path from the unit (the `is_moving_tab` test
/// template precedent).
fn ref_set(value: i32, log: &Log) {
    let l = log.clone();
    let set_int_pref = move |name: &str, v: i32| {
        rec(&l, &format!("prefs:setIntPref({name},{v})"));
    };
    set_int_pref("zen.ui.migration.version", value);
}

/// Run the port with a logging seam.
fn run_set(value: i32, log: &Log) {
    let l = log.clone();
    migration_version(value, move |name, v| {
        rec(&l, &format!("prefs:setIntPref({name},{v})"));
    });
}

#[test]
fn unit_seam_pair_literal_and_value_verbatim() {
    // M3 — THE PAIR PIN: the seam receives EXACTLY (PREF_NAME,
    // value) — the dotted key (dots NOT underscores) and the value
    // VERBATIM (5 — no coercion).
    let log = new_log();
    run_set(5, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![format!("prefs:setIntPref({PREF_NAME},5)")]
    );
}

#[test]
fn unit_value_polarities_verbatim() {
    // M3: the value passes VERBATIM across polarities — 0, the
    // negative -3 and the i32 extreme (the setter never coerces,
    // never clamps).
    let log = new_log();
    run_set(0, &log);
    run_set(-3, &log);
    run_set(i32::MAX, &log);
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("prefs:setIntPref({PREF_NAME},0)"),
            format!("prefs:setIntPref({PREF_NAME},-3)"),
            format!("prefs:setIntPref({PREF_NAME},{})", i32::MAX),
        ]
    );
}

#[test]
fn unit_single_hop_no_return() {
    // ONE call → EXACTLY ONE hop; the unit returns NOTHING (the JS
    // undefined — the port's `()` mirrors it).
    let log = new_log();
    run_set(5, &log);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn unit_matrix_port_vs_reference() {
    // The MATRIX — 4 values × the reference: the port equals the
    // IN-TEST reference on the logged tag of EVERY cell.
    for &value in &[5i32, 0, -3, i32::MAX] {
        let log_port = new_log();
        run_set(value, &log_port);
        let log_ref = new_log();
        ref_set(value, &log_ref);
        assert_eq!(
            log_port.borrow().clone(),
            log_ref.borrow().clone(),
            "value={value}"
        );
    }
}

#[test]
fn unit_purity_x1000() {
    // P-M: 1000 calls — EXACTLY one hop per call, always the same
    // key literal (the unit holds no state).
    let log = new_log();
    for i in 0..1000i32 {
        let l = log.clone();
        migration_version(i, move |name, v| {
            rec(&l, &format!("prefs:setIntPref({name},{v})"));
        });
        assert_eq!(log.borrow().len(), (i + 1) as usize);
        assert_eq!(
            log.borrow()[i as usize],
            format!("prefs:setIntPref({PREF_NAME},{i})")
        );
    }
}

#[test]
fn unit_shared_key_literal_with_getter_direction() {
    // M4 — THE SHARED-LITERAL PIN: BOTH accessor directions use the
    // SAME dotted PREF_NAME — the getter direction (Q0916 — its own
    // binary, SAME canonical name in the `ui_migration` module,
    // invoked via a FULL-PATH call — the B169 precedent) and this
    // setter log the identical key string.
    let log = new_log();
    let l = log.clone();
    migration_version(1, move |name, v| {
        rec(&l, &format!("set({name},{v})"));
    });
    let l2 = log.clone();
    let _ = rewritten_rust::zen::common::ui_migration::migration_version(move |name, def| {
        rec(&l2, &format!("get({name},{def})"));
        0
    });
    let tags = log.borrow().clone();
    let set_key = tags[0]
        .split('(')
        .nth(1)
        .unwrap()
        .split(',')
        .next()
        .unwrap();
    let get_key = tags[1]
        .split('(')
        .nth(1)
        .unwrap()
        .split(',')
        .next()
        .unwrap();
    assert_eq!(set_key, PREF_NAME);
    assert_eq!(get_key, PREF_NAME);
}

#[test]
fn unit_family_round_trip_and_independence() {
    // M5 — round-trip through a fake host slot: set(7) then get(7)
    // — the two directions address the SAME pref slot; the sibling
    // `preference` (Q0958 — its own binary) shares NO state.
    let log = new_log();
    let slot = Rc::new(RefCell::new(None::<i32>));
    let (l, s) = (log.clone(), slot.clone());
    migration_version(7, move |name, value| {
        rec(&l, &format!("set({name},{value})"));
        *s.borrow_mut() = Some(value);
    });
    let (l2, s2) = (log.clone(), slot.clone());
    let got = rewritten_rust::zen::common::ui_migration::migration_version(move |name, def| {
        rec(&l2, &format!("get({name},{def})"));
        s2.borrow().unwrap_or(def)
    });
    assert_eq!(got, 7);
    // the sibling `preference` (Q0958 — its own binary) — a
    // DIFFERENT unit: its seam logs independently under the
    // adversarial interleaving (the name-only sibling reference).
    let l3 = log.clone();
    rewritten_rust::zen::compact_mode::compact_state::preference(move |_| {
        rec(&l3, "pref");
        Some("true".to_string())
    });
    assert_eq!(
        log.borrow().clone(),
        vec![
            format!("set({PREF_NAME},7)"),
            format!("get({PREF_NAME},0)"),
            "pref".to_string(),
        ]
    );
}

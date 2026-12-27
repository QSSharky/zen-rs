// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B259 (2026-12-27): backs queue Q2587 updateLastChangeTimestamp --
// original src/zen/spaces/ZenSpaceBookmarksStorage.js:135-145 (size 11,
// dom=no ffi=no). Date.now() is ambient time -- HOST-EXTRACTED as the
// `now` parameter (the B394 ??-defaults-in-port class inverted: the
// AMBIENT leg leaves the port). The `await this.promiseInitialized`
// ordering is HOST-SIDE (the B133 async linearization -- the sync
// port + seam = the await point). The :now named binding is host-side;
// the port passes the i64 positionally to the seam.
#![forbid(unsafe_code)]
use rewritten_rust::zen::spaces::bookmarks_storage::update_last_change_timestamp;
use std::cell::RefCell;
use std::rc::Rc;

// The VERBATIM template literal (:139-142).
const LAST_CHANGE_SQL: &str = "\n      INSERT OR REPLACE INTO moz_meta (key, value)\n      VALUES ('zen_bookmarks_workspaces_last_change', :now)\n    ";

struct Witness {
    sqls: Vec<String>,
    nows: Vec<i64>,
}

fn run_port(w: &Rc<RefCell<Witness>>, now: i64) {
    let w_sql = Rc::clone(w);
    update_last_change_timestamp(
        move |sql, now| {
            w_sql.borrow_mut().sqls.push(sql.to_string());
            w_sql.borrow_mut().nows.push(now);
        },
        now,
    );
}

fn witness() -> Rc<RefCell<Witness>> {
    Rc::new(RefCell::new(Witness {
        sqls: Vec::new(),
        nows: Vec::new(),
    }))
}

#[test]
fn t1_unit_insert_executed() {
    // P2.1: the seam fires EXACTLY ONCE with the VERBATIM SQL and the
    // passed now value (the INSERT OR REPLACE moz_meta write).
    let w = witness();
    run_port(&w, 1_703_689_677_123);
    let log = w.borrow();
    assert_eq!(log.sqls.len(), 1, "db_exec must fire exactly once");
    assert_eq!(log.sqls[0], LAST_CHANGE_SQL, "SQL must be VERBATIM");
    assert_eq!(log.nows[0], 1_703_689_677_123, "now must pass through");
}

#[test]
fn t2_behavioral_now_passthrough() {
    // P2.2: the now parameter reaches the seam UNCHANGED (the port
    // performs NO arithmetic on it -- the JS binds { now } verbatim).
    let w = witness();
    run_port(&w, 42);
    let log = w.borrow();
    assert_eq!(log.nows, vec![42], "now must reach the seam unchanged");
}

#[test]
fn t3_edge_i64_bounds() {
    // P2.3: the i64 domain edges pass through (Date.now() fits i64
    // comfortably; the port must NOT clamp or wrap).
    let w = witness();
    run_port(&w, i64::MIN);
    run_port(&w, i64::MAX);
    let log = w.borrow();
    assert_eq!(log.nows, vec![i64::MIN, i64::MAX], "bounds must pass");
}

#[test]
fn t4_edge_zero() {
    // P2.4: zero is a legitimate timestamp value (epoch) -- passed
    // through (the port has NO truthiness gate on now).
    let w = witness();
    run_port(&w, 0);
    let log = w.borrow();
    assert_eq!(log.nows, vec![0], "zero must pass through");
}

#[test]
fn t5_sql_verbatim_exact() {
    // P2.5: the SQL constant pins the EXACT template value -- the
    // key literal 'zen_bookmarks_workspaces_last_change' and the
    // :now placeholder appear VERBATIM (the B315 verbatim style).
    let w = witness();
    run_port(&w, 1);
    let log = w.borrow();
    assert!(
        log.sqls[0].contains("'zen_bookmarks_workspaces_last_change'"),
        "key literal must be VERBATIM"
    );
    assert!(log.sqls[0].contains(":now"), "placeholder must be VERBATIM");
    assert!(
        log.sqls[0].starts_with('\n'),
        "template newline must be preserved"
    );
}

#[test]
fn t6_purity_two_calls() {
    // P2.6: two independent calls (fresh seams -- FnOnce) produce the
    // SAME pair of effects (the port is STATELESS -- no carrier).
    let w = witness();
    run_port(&w, 7);
    run_port(&w, 7);
    let log = w.borrow();
    assert_eq!(log.sqls.len(), 2, "each call fires the seam once");
    assert_eq!(log.sqls[0], log.sqls[1], "same SQL both calls");
    assert_eq!(log.nows, vec![7, 7], "same now both calls");
}

#[test]
fn t7_security_no_panic_adversarial() {
    // P2.7: adversarial now values (bounds/zero/negative) never panic
    // -- the port does NO arithmetic, NO parsing, NO unwrap (the
    // discipline: expect + message; this body has neither).
    let w = witness();
    for now in [i64::MIN, i64::MAX, 0, -1, 1] {
        run_port(&w, now);
    }
    let log = w.borrow();
    assert_eq!(log.nows.len(), 5, "all adversarial values must pass");
}

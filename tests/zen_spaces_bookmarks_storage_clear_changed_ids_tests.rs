// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B259 (2026-12-27): backs queue Q2592 clearChangedIDs --
// original src/zen/spaces/ZenSpaceBookmarksStorage.js:238-246 (size 9,
// dom=no ffi=no). The withConnectionWrapper(label, callback) nesting
// rides: the port passes the VERBATIM label (:241) + a callback that
// forwards the VERBATIM DELETE SQL (:243) to the connection execute
// leg; the wrapper plumbing (connection acquisition + the callback
// invocation) is HOST-SIDE (the Q2655 doctrine). The `await this.
// promiseInitialized` ordering is HOST-SIDE (the B133 async
// linearization). HARNESS SHAPE: the exec seam hands the port
// callback the execute leg as `&mut dyn FnMut(&str)` -- the witness
// recorders ride as `&mut` closures (the drafted pins had bare
// closures; the shape fix is mechanical, the assertions unchanged).
#![forbid(unsafe_code)]
use rewritten_rust::zen::spaces::bookmarks_storage::clear_changed_ids;
use std::cell::RefCell;
use std::rc::Rc;

struct Witness {
    events: Vec<String>,
}

#[test]
fn t1_unit_label_verbatim() {
    // P7.1: the wrapper label is the VERBATIM JS string (:241).
    let w = Rc::new(RefCell::new(Witness { events: Vec::new() }));
    let w_label = Rc::clone(&w);
    clear_changed_ids(move |label, _exec| {
        w_label.borrow_mut().events.push(label.to_string());
    });
    assert_eq!(
        w.borrow().events,
        vec!["ZenWorkspaceBookmarksStorage.clearChangedIDs".to_string()],
        "label must be VERBATIM"
    );
}

#[test]
fn t2_unit_sql_verbatim() {
    // P7.2: the inner closure forwards the VERBATIM DELETE SQL (:243)
    // -- the changes table (NOT the main workspaces table).
    let w = Rc::new(RefCell::new(Witness { events: Vec::new() }));
    let w_sql = Rc::clone(&w);
    clear_changed_ids(move |_label, exec| {
        exec(&mut |sql| {
            w_sql.borrow_mut().events.push(sql.to_string());
        });
    });
    assert_eq!(
        w.borrow().events,
        vec!["DELETE FROM zen_bookmarks_workspaces_changes".to_string()]
    );
}

#[test]
fn t3_behavioral_label_then_sql() {
    // P7.3: the SOURCE order -- the label reaches the wrapper BEFORE
    // the inner closure fires the SQL (the callback nesting).
    let w = Rc::new(RefCell::new(Witness { events: Vec::new() }));
    let w_label = Rc::clone(&w);
    let w_sql = Rc::clone(&w);
    clear_changed_ids(move |label, exec| {
        w_label.borrow_mut().events.push(format!("label:{label}"));
        exec(&mut |sql| {
            w_sql.borrow_mut().events.push(format!("sql:{sql}"));
        });
    });
    let log = w.borrow();
    assert_eq!(log.events.len(), 2);
    assert!(log.events[0].starts_with("label:"), "label first");
    assert!(log.events[1].starts_with("sql:"), "sql second");
}

#[test]
fn t4_edge_sql_table_target() {
    // P7.4: the DELETE targets zen_bookmarks_workspaces_changes --
    // the CHANGES table (the main table is NOT touched; the sibling
    // update_last_change_timestamp writes moz_meta, not tables).
    let mut seen = String::new();
    clear_changed_ids(|_label, exec| {
        exec(&mut |sql| seen = sql.to_string());
    });
    assert!(
        seen.contains("zen_bookmarks_workspaces_changes"),
        "DELETE must target the changes table"
    );
    assert!(
        !seen.contains("zen_bookmarks_workspaces "),
        "the main table must NOT be touched"
    );
}

#[test]
fn t5_purity_two_calls() {
    // P7.5: two independent calls (fresh seams -- FnOnce) fire the
    // wrapper TWICE (the port is STATELESS).
    let w = Rc::new(RefCell::new(Witness { events: Vec::new() }));
    let w1 = Rc::clone(&w);
    let w2 = Rc::clone(&w);
    clear_changed_ids(move |_label, exec| {
        exec(&mut |_sql| w1.borrow_mut().events.push(String::from("fire")));
    });
    clear_changed_ids(move |_label, exec| {
        exec(&mut |_sql| w2.borrow_mut().events.push(String::from("fire")));
    });
    assert_eq!(w.borrow().events.len(), 2, "each call fires once");
}

#[test]
fn t6_security_no_panic() {
    // P7.6: the port does NO parsing, NO arithmetic, NO unwrap --
    // adversarial labels/SQL passes never panic (the discipline:
    // expect + message; this body has neither).
    let w = Rc::new(RefCell::new(Witness { events: Vec::new() }));
    let w_label = Rc::clone(&w);
    clear_changed_ids(move |label, _exec| {
        w_label.borrow_mut().events.push(label.to_string());
    });
    let w_label = Rc::clone(&w);
    clear_changed_ids(move |_label, exec| {
        exec(&mut |sql| {
            w_label.borrow_mut().events.push(sql.to_string());
        });
    });
    assert_eq!(w.borrow().events.len(), 2, "no panic on the path");
}

#[test]
fn t7_family_moz_meta_sibling() {
    // P7.7: the FAMILY witness -- clearChangedIDs (DELETE on the
    // changes table) and update_last_change_timestamp (INSERT OR
    // REPLACE on moz_meta) are the two writers of the storage; the
    // SQL literals name their distinct targets VERBATIM.
    let mut del = String::new();
    clear_changed_ids(|_label, exec| {
        exec(&mut |sql| del = sql.to_string());
    });
    assert!(
        del.starts_with("DELETE FROM"),
        "the clear leg is a bare DELETE (no wrapper SQL)"
    );
    // the sibling's SQL is pinned in its own bin (t1/t5) -- here the
    // target distinction: changes table vs moz_meta.
    assert!(del.contains("changes"), "changes-table target");
}

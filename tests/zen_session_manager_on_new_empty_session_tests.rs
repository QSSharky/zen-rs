// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Canonical path — flat re-export (B264: unique repo-wide, the B328
// precedent). Citations: `ZenSessionManager.sys.mjs:1062-1070` (Q2093
// onNewEmptySession). Goldens: probe b264_probe.js (23/23).
use rewritten_rust::zen::sessionstore::{on_new_empty_session, EmptySessionRestorePayload};
use std::cell::RefCell;
use std::rc::Rc;

#[test]
fn log_message_verbatim() {
    // :1063 — the log message VERBATIM ("Restoring empty session with
    // Zen session data"); the gShouldLog GATE is the host's at wiring
    // time (the Q2066/Q2075 log_call seam precedent); probe
    // `session:log-verbatim`.
    let msg = Rc::new(RefCell::new(String::new()));
    let m = Rc::clone(&msg);
    on_new_empty_session(
        move |text| {
            *m.borrow_mut() = text.to_string();
        },
        Some(vec![1]),
        |_| {},
        || {},
    );
    assert_eq!(
        *msg.borrow(),
        "Restoring empty session with Zen session data"
    );
}

#[test]
fn sequence_log_restore_restored() {
    // :1063-1069 — the order: log FIRST, then the restore call, then
    // onWindowRestored LAST (the :1067-1068 comment: "There is no
    // restore coming for this window..."); probe `session:sequence`.
    let seq = Rc::new(RefCell::new(Vec::<String>::new()));
    let s1 = Rc::clone(&seq);
    let s2 = Rc::clone(&seq);
    let s3 = Rc::clone(&seq);
    on_new_empty_session(
        move |_| s1.borrow_mut().push("log".to_string()),
        Some(vec![1]),
        move |_| s2.borrow_mut().push("restore".to_string()),
        move || s3.borrow_mut().push("restored".to_string()),
    );
    assert_eq!(
        *seq.borrow(),
        vec![
            "log".to_string(),
            "restore".to_string(),
            "restored".to_string()
        ]
    );
}

#[test]
fn spaces_some_passthrough() {
    // :1065 — a truthy spaces value passes through BY VALUE into the
    // payload; probe `session:spaces-pass`.
    let payload = Rc::new(RefCell::new(None::<EmptySessionRestorePayload>));
    let p = Rc::clone(&payload);
    on_new_empty_session(
        |_| {},
        Some(vec![5, 6]),
        move |d| {
            *p.borrow_mut() = Some(d);
        },
        || {},
    );
    let d = payload.borrow().as_ref().cloned().expect("payload");
    assert_eq!(d.spaces, vec![5, 6]);
}

#[test]
fn spaces_none_falsy_leg() {
    // :1065 — the `|| []` falsy leg: None (undefined spaces — the
    // realistic missing-key domain) answers the EMPTY vec; probe
    // `session:falsy-undefined`.
    let payload = Rc::new(RefCell::new(None::<EmptySessionRestorePayload>));
    let p = Rc::clone(&payload);
    on_new_empty_session(
        |_| {},
        None,
        move |d| {
            *p.borrow_mut() = Some(d);
        },
        || {},
    );
    let d = payload.borrow().as_ref().cloned().expect("payload");
    assert!(d.spaces.is_empty());
}

#[test]
fn none_and_empty_array_value_equal() {
    // :1065 — the `|| []` quirk: an EMPTY ARRAY is truthy (passes
    // through as itself) while None takes the falsy leg — the two legs
    // are VALUE-indistinguishable (both empty); recorded (probe
    // `session:empty-array-truthy` / `session:falsy-undefined`).
    let pa = Rc::new(RefCell::new(None::<EmptySessionRestorePayload>));
    let pb = Rc::new(RefCell::new(None::<EmptySessionRestorePayload>));
    let sa = Rc::clone(&pa);
    let sb = Rc::clone(&pb);
    on_new_empty_session(
        |_| {},
        None,
        move |d| {
            *sa.borrow_mut() = Some(d);
        },
        || {},
    );
    on_new_empty_session(
        |_| {},
        Some(vec![]),
        move |d| {
            *sb.borrow_mut() = Some(d);
        },
        || {},
    );
    let da = pa.borrow().as_ref().cloned().expect("a");
    let db = pb.borrow().as_ref().cloned().expect("b");
    assert_eq!(da.spaces, db.spaces);
    assert!(da.spaces.is_empty());
}

#[test]
fn on_window_restored_called_once() {
    // :1069 — onWindowRestored fires EXACTLY once, after the restore;
    // probe `session:sequence`.
    let n = Rc::new(RefCell::new(0u32));
    let counter = Rc::clone(&n);
    on_new_empty_session(
        |_| {},
        Some(vec![1]),
        |_| {},
        move || {
            *counter.borrow_mut() += 1;
        },
    );
    assert_eq!(*n.borrow(), 1);
}

#[test]
fn payload_single_spaces_field() {
    // :1064-1066 — the payload object carries the spaces leg (the single
    // observed key of the restoreWorkspacesFromSessionStore argument);
    // probe `session:payload-keys`.
    let payload = Rc::new(RefCell::new(None::<EmptySessionRestorePayload>));
    let p = Rc::clone(&payload);
    on_new_empty_session(
        |_| {},
        Some(vec![7, 8, 9]),
        move |d| {
            *p.borrow_mut() = Some(d);
        },
        || {},
    );
    let d = payload.borrow().as_ref().cloned().expect("payload");
    assert_eq!(d.spaces, vec![7, 8, 9]);
}

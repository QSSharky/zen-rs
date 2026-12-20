// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `change_workspace_from_command_line` —
// zen/spaces/manager_getters.rs (B404); original
// src/zen/spaces/ZenSpaceManager.mjs:1958-1982 (Q2725). Pins from
// probe b404_probe.js 78/78 (CLI1-CLI8; Node v24 host-language
// reimplementation; NOT original-code runs). The probe CORRECTED the
// initial pin: the movedEarly leg has PRIORITY — changeWorkspaceWithID
// fires ONLY via the re-resolve leg (early=null + differing uuid);
// with a non-null early the else-if compares the SAME value (no call).
use rewritten_rust::zen::spaces::change_workspace_from_command_line;
use rewritten_rust::zen::spaces::{CliWorkspaceCandidate, WorkspaceChangeOptions};
use std::cell::RefCell;

fn cand(uuid: &str) -> CliWorkspaceCandidate {
    CliWorkspaceCandidate {
        uuid: uuid.to_string(),
        name: None,
    }
}

#[test]
fn unit_moved_early_write_and_always_change() {
    // CLI1: early.uuid !== active → the early write + the
    // changeWorkspace({alwaysChange:true}) leg.
    let writes = RefCell::new(Vec::<String>::new());
    let cw = RefCell::new(Vec::<(Option<String>, Vec<WorkspaceChangeOptions>)>::new());
    change_workspace_from_command_line(
        "match",
        "ws-a",
        |_| Some(cand("ws-b")),
        |uuid| writes.borrow_mut().push(uuid.to_string()),
        |w, opts| {
            cw.borrow_mut().push((w.map(|c| c.uuid), opts.to_vec()));
        },
        |_| {},
    );
    assert_eq!(*writes.borrow(), vec!["ws-b".to_string()]);
    assert_eq!(cw.borrow().len(), 1);
    assert_eq!(cw.borrow()[0].0, Some("ws-b".to_string()));
}

#[test]
fn unit_options_always_change_verbatim() {
    // CLI1-расширение (тест-сайд): the options object built
    // VERBATIM — {alwaysChange:true}, the other two legs default
    // false (the probe pins the leg; the field-level shape is
    // test-side).
    let opts = RefCell::new(Vec::<WorkspaceChangeOptions>::new());
    change_workspace_from_command_line(
        "match",
        "ws-a",
        |_| Some(cand("ws-b")),
        |_| {},
        |_, o| *opts.borrow_mut() = o.to_vec(),
        |_| {},
    );
    assert_eq!(opts.borrow().len(), 1);
    let o = opts.borrow()[0];
    assert!(!o.on_init);
    assert!(o.always_change);
    assert!(!o.while_scrolling);
}

#[test]
fn unit_early_same_as_active_noop() {
    // CLI2: early.uuid === active → movedEarly=false → the else-if
    // compares the SAME value → no calls, no writes.
    let writes = RefCell::new(Vec::<String>::new());
    let calls = RefCell::new(0);
    change_workspace_from_command_line(
        "match",
        "ws-a",
        |_| Some(cand("ws-a")),
        |uuid| writes.borrow_mut().push(uuid.to_string()),
        |_, _| *calls.borrow_mut() += 1,
        |_| *calls.borrow_mut() += 1,
    );
    assert!(writes.borrow().is_empty());
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_early_null_resolve_twice_reresolve() {
    // CLI3: early=null → the SECOND resolve fires; its result drives
    // the else-if leg (uuid !== active → changeWorkspaceWithID).
    let writes = RefCell::new(Vec::<String>::new());
    let id_calls = RefCell::new(Vec::<String>::new());
    let resolves = RefCell::new(0);
    change_workspace_from_command_line(
        "match",
        "ws-a",
        |_| {
            let n = *resolves.borrow() + 1;
            *resolves.borrow_mut() = n;
            if n == 1 {
                None
            } else {
                Some(cand("ws-c"))
            }
        },
        |uuid| writes.borrow_mut().push(uuid.to_string()),
        |_, _| {},
        |id| id_calls.borrow_mut().push(id.to_string()),
    );
    assert_eq!(*resolves.borrow(), 2);
    assert!(writes.borrow().is_empty());
    assert_eq!(*id_calls.borrow(), vec!["ws-c".to_string()]);
}

#[test]
fn unit_both_null_no_calls() {
    // CLI4: early=null + the re-resolve null → the null gate, no calls.
    let calls = RefCell::new(0);
    change_workspace_from_command_line(
        "match",
        "ws-a",
        |_| None,
        |_| *calls.borrow_mut() += 1,
        |_, _| *calls.borrow_mut() += 1,
        |_| *calls.borrow_mut() += 1,
    );
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_early_present_resolve_once() {
    // CLI5: early present → the lazy `??` second resolve NEVER fires.
    let resolves = RefCell::new(0);
    let cw = RefCell::new(0);
    change_workspace_from_command_line(
        "match",
        "ws-other",
        |_| {
            *resolves.borrow_mut() += 1;
            Some(cand("ws-z"))
        },
        |_| {},
        |_, _| *cw.borrow_mut() += 1,
        |_| {},
    );
    assert_eq!(*resolves.borrow(), 1);
    assert_eq!(*cw.borrow(), 1); // the movedEarly leg.
}

#[test]
fn unit_moved_early_priority_over_else_if() {
    // CLI6 (probe-corrected): early.uuid !== active → the movedEarly
    // leg fires (write + changeWorkspace); changeWorkspaceWithID does
    // NOT fire even though the uuid differs from active.
    let writes = RefCell::new(Vec::<String>::new());
    let cw = RefCell::new(0);
    let id = RefCell::new(0);
    change_workspace_from_command_line(
        "match",
        "ws-a",
        |_| Some(cand("ws-b")),
        |uuid| writes.borrow_mut().push(uuid.to_string()),
        |_, _| *cw.borrow_mut() += 1,
        |_| *id.borrow_mut() += 1,
    );
    assert_eq!(*writes.borrow(), vec!["ws-b".to_string()]);
    assert_eq!(*cw.borrow(), 1);
    assert_eq!(*id.borrow(), 0);
}

#[test]
fn unit_reresolve_same_active_noop() {
    // CLI8: early=null + the re-resolve uuid === active → the else-if
    // is FALSE → no calls, no writes.
    let writes = RefCell::new(Vec::<String>::new());
    let calls = RefCell::new(0);
    let n = RefCell::new(0);
    change_workspace_from_command_line(
        "match",
        "ws-a",
        |_| {
            let k = *n.borrow() + 1;
            *n.borrow_mut() = k;
            if k == 1 {
                None
            } else {
                Some(cand("ws-a"))
            }
        },
        |uuid| writes.borrow_mut().push(uuid.to_string()),
        |_, _| *calls.borrow_mut() += 1,
        |_| *calls.borrow_mut() += 1,
    );
    assert!(writes.borrow().is_empty());
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_change_with_id_verbatim_id() {
    // CLI3-расширение (тест-сайд): the changeWorkspaceWithID leg
    // receives the uuid VERBATIM (whitespace included — no
    // trimming; the probe uses a plain uuid, the whitespace shape is
    // test-side).
    let id = RefCell::new(Vec::<String>::new());
    let n = RefCell::new(0);
    change_workspace_from_command_line(
        "match",
        "ws-a",
        |_| {
            *n.borrow_mut() += 1;
            if *n.borrow() == 1 {
                None
            } else {
                Some(cand("  ws-b  "))
            }
        },
        |_| {},
        |_, _| {},
        |s| id.borrow_mut().push(s.to_string()),
    );
    assert_eq!(*id.borrow(), vec!["  ws-b  ".to_string()]);
}

#[test]
fn behavioral_active_input_untouched_on_no_write_leg() {
    // The !movedEarly legs never write: set_active_workspace zero calls
    // (the read2 comparison uses the INPUT active_workspace).
    let writes = RefCell::new(Vec::<String>::new());
    change_workspace_from_command_line(
        "match",
        "ws-a",
        |_| Some(cand("ws-a")), // === active → no write
        |uuid| writes.borrow_mut().push(uuid.to_string()),
        |_, _| {},
        |_| {},
    );
    change_workspace_from_command_line(
        "match",
        "ws-a",
        |_| None, // early null, re-resolve === active → no write
        |uuid| writes.borrow_mut().push(uuid.to_string()),
        |_, _| {},
        |_| {},
    );
    assert!(writes.borrow().is_empty());
}

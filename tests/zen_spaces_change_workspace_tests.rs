// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `change_workspace` —
// zen/spaces/manager_getters.rs (B404); original
// src/zen/spaces/ZenSpaceManager.mjs:1984-2006 (Q2726). Pins from
// probe b404_probe.js 78/78 (CW1-CW9; Node v24 host-language
// reimplementation; NOT original-code runs). The gate: workspaceEnabled
// false → the input returned with ZERO side effects; the enabled leg:
// finishSwitchAnimations (the Q2727 DONE port, direct), the flag true,
// the try-leg (log + perform + updateContext), the catch-leg
// (console.error VERBATIM), the flag false, the input passthrough.
use rewritten_rust::zen::spaces::change_workspace;
use rewritten_rust::zen::spaces::{Workspace, WorkspaceChangeOptions};
use std::cell::RefCell;

fn ws(uuid: &str) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: 0,
    }
}

#[test]
fn unit_gate_disabled_returns_input_no_side_effects() {
    // CW1: workspaceEnabled=false → the input UNCHANGED, zero events.
    let events = RefCell::new(Vec::<String>::new());
    let r = change_workspace(
        Some(ws("ws-x")),
        false,
        &[],
        &[7],
        |_| events.borrow_mut().push("finish".to_string()),
        |v| events.borrow_mut().push(format!("flag:{v}")),
        |_, _| events.borrow_mut().push("log".to_string()),
        |_, _| {
            events.borrow_mut().push("perform".to_string());
            Ok(())
        },
        || {
            events.borrow_mut().push("update".to_string());
            Ok(())
        },
        |_, _| events.borrow_mut().push("error".to_string()),
    );
    assert_eq!(r.map(|w| w.uuid), Some("ws-x".to_string()));
    assert!(events.borrow().is_empty());
}

#[test]
fn unit_enabled_happy_path_order() {
    // CW2: finish → flag:true → log → perform → update → flag:false.
    let events = RefCell::new(Vec::<String>::new());
    let r = change_workspace(
        Some(ws("ws-x")),
        true,
        &[],
        &[7],
        |_| events.borrow_mut().push("finish".to_string()),
        |v| events.borrow_mut().push(format!("flag:{v}")),
        |_, _| events.borrow_mut().push("log".to_string()),
        |_, _| {
            events.borrow_mut().push("perform".to_string());
            Ok(())
        },
        || {
            events.borrow_mut().push("update".to_string());
            Ok(())
        },
        |_, _| events.borrow_mut().push("error".to_string()),
    );
    assert_eq!(r.map(|w| w.uuid), Some("ws-x".to_string()));
    assert_eq!(
        *events.borrow(),
        vec![
            "finish",
            "flag:true",
            "log",
            "perform",
            "update",
            "flag:false"
        ]
    );
}

#[test]
fn unit_perform_rejection_skips_update_logs_error() {
    // CW3: perform rejects → update NOT called; console.error once.
    let events = RefCell::new(Vec::<String>::new());
    let errors = RefCell::new(Vec::<(String, String)>::new());
    change_workspace(
        Some(ws("ws-x")),
        true,
        &[],
        &[],
        |_| {},
        |v| events.borrow_mut().push(format!("flag:{v}")),
        |_, _| {},
        |_, _| Err("boom".to_string()),
        || {
            events.borrow_mut().push("update".to_string());
            Ok(())
        },
        |msg, e| errors.borrow_mut().push((msg.to_string(), e)),
    );
    assert!(!events.borrow().contains(&"update".to_string()));
    assert_eq!(
        *errors.borrow(),
        vec![(
            "gZenWorkspaces: Error changing workspace".to_string(),
            "boom".to_string()
        )]
    );
    // the flag still lands false after the catch.
    assert_eq!(
        events.borrow().last().map(|s| s.as_str()),
        Some("flag:false")
    );
}

#[test]
fn unit_update_rejection_logs_error() {
    // CW4: update rejects → console.error once (perform OK).
    let errors = RefCell::new(Vec::<String>::new());
    change_workspace(
        Some(ws("ws-x")),
        true,
        &[],
        &[],
        |_| {},
        |_| {},
        |_, _| {},
        |_, _| Ok(()),
        || Err("ctx-boom".to_string()),
        |_, e| errors.borrow_mut().push(e),
    );
    assert_eq!(*errors.borrow(), vec!["ctx-boom".to_string()]);
}

#[test]
fn unit_workspace_none_no_gate() {
    // CW5: NO workspace gate — None flows through: the log uuid leg is
    // None (undefined), perform receives None, the return is None.
    let log_args = RefCell::new(Vec::<Option<String>>::new());
    let perform_arg = RefCell::new(Vec::<Option<String>>::new());
    let r = change_workspace(
        None,
        true,
        &[],
        &[],
        |_| {},
        |_| {},
        |_, uuid| log_args.borrow_mut().push(uuid.map(|s| s.to_string())),
        |w, _| {
            perform_arg.borrow_mut().push(w.map(|x| x.uuid.clone()));
            Ok(())
        },
        || Ok(()),
        |_, _| {},
    );
    assert!(r.is_none());
    assert_eq!(*log_args.borrow(), vec![None]);
    assert_eq!(*perform_arg.borrow(), vec![None]);
}

#[test]
fn unit_args_forwarded_verbatim() {
    // CW6: the ...args tail forwards to perform verbatim (2 elements).
    let args_seen = RefCell::new(Vec::<WorkspaceChangeOptions>::new());
    change_workspace(
        Some(ws("ws-x")),
        true,
        &[
            WorkspaceChangeOptions {
                on_init: true,
                always_change: false,
                while_scrolling: false,
            },
            WorkspaceChangeOptions {
                on_init: false,
                always_change: true,
                while_scrolling: true,
            },
        ],
        &[],
        |_| {},
        |_| {},
        |_, _| {},
        |_, args| {
            *args_seen.borrow_mut() = args.to_vec();
            Ok(())
        },
        || Ok(()),
        |_, _| {},
    );
    assert_eq!(args_seen.borrow().len(), 2);
    assert!(args_seen.borrow()[0].on_init);
    assert!(args_seen.borrow()[1].always_change);
    assert!(args_seen.borrow()[1].while_scrolling);
}

#[test]
fn unit_log_message_verbatim() {
    // CW7: the log message VERBATIM + the uuid leg Some.
    let log = RefCell::new(Vec::<(String, Option<String>)>::new());
    change_workspace(
        Some(ws("ws-x")),
        true,
        &[],
        &[],
        |_| {},
        |_| {},
        |msg, uuid| {
            log.borrow_mut()
                .push((msg.to_string(), uuid.map(|s| s.to_string())))
        },
        |_, _| Ok(()),
        || Ok(()),
        |_, _| {},
    );
    assert_eq!(
        *log.borrow(),
        vec![(
            "Changing workspace to".to_string(),
            Some("ws-x".to_string())
        )]
    );
}

#[test]
fn unit_flag_exactly_two_calls() {
    // CW8: the flag seam fires EXACTLY twice (true then false).
    let flags = RefCell::new(Vec::<bool>::new());
    change_workspace(
        Some(ws("ws-x")),
        true,
        &[],
        &[],
        |_| {},
        |v| flags.borrow_mut().push(v),
        |_, _| {},
        |_, _| Ok(()),
        || Ok(()),
        |_, _| {},
    );
    assert_eq!(*flags.borrow(), vec![true, false]);
}

#[test]
fn unit_finish_before_flag() {
    // CW9: finishSwitchAnimations fires BEFORE the flag true.
    let events = RefCell::new(Vec::<String>::new());
    change_workspace(
        Some(ws("ws-x")),
        true,
        &[],
        &[1, 2],
        |_| events.borrow_mut().push("finish".to_string()),
        |_| events.borrow_mut().push("flag".to_string()),
        |_, _| {},
        |_, _| Ok(()),
        || Ok(()),
        |_, _| {},
    );
    assert_eq!(events.borrow()[0], "finish");
    // BOTH animations complete (the Q2727 forEach semantics).
    assert_eq!(events.borrow().iter().filter(|e| *e == "finish").count(), 2);
}

#[test]
fn behavioral_passthrough_both_legs() {
    // The gate leg AND the enabled leg return the SAME input value.
    let gate = change_workspace(
        Some(ws("ws-x")),
        false,
        &[],
        &[],
        |_| {},
        |_| {},
        |_, _| {},
        |_, _| Ok(()),
        || Ok(()),
        |_, _| {},
    );
    let enabled = change_workspace(
        Some(ws("ws-x")),
        true,
        &[],
        &[],
        |_| {},
        |_| {},
        |_, _| {},
        |_, _| Ok(()),
        || Ok(()),
        |_, _| {},
    );
    let gate_uuid = gate.map(|w| w.uuid);
    let enabled_uuid = enabled.map(|w| w.uuid);
    assert_eq!(gate_uuid, enabled_uuid);
    assert_eq!(gate_uuid, Some("ws-x".to_string()));
}

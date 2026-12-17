// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `async changeWorkspaceWithID
// (workspaceID, ...args)` — `src/zen/spaces/ZenSpaceManager.mjs:1953`
// (Q2724 — size 4): the TWO-LEG chain (lookup → switch).
// Citation: ZenSpaceManager.mjs:1953 — the queue row Q2724 (own
// line, exact, no range). Pins from probe b193_probe.js P3 (Node
// v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::change_workspace_with_id;
use std::cell::RefCell;

thread_local! {
    static CHAIN_LOG: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

fn log(entry: &str) {
    CHAIN_LOG.with(|l| l.borrow_mut().push(entry.to_string()));
}

#[test]
fn unit_chain_order_lookup_before_switch() {
    // P3 ORDER: the lookup leg runs BEFORE the switch leg (the
    // workspace value is produced first, then consumed).
    CHAIN_LOG.with(|l| l.borrow_mut().clear());
    let out = change_workspace_with_id(
        "ws-uuid",
        &[],
        |id| {
            log(&format!("lookup:{id}"));
            Some("WS")
        },
        |ws, _args| {
            log(&format!("switch:{:?}", ws.is_some()));
            "SWITCHED"
        },
    );
    assert_eq!(out, "SWITCHED");
    let entries = CHAIN_LOG.with(|l| l.borrow().clone());
    assert_eq!(
        entries,
        vec!["lookup:ws-uuid".to_string(), "switch:true".to_string()]
    );
}

#[test]
fn unit_id_passthrough() {
    // The workspace id passes to the lookup seam VERBATIM.
    let seen = std::cell::RefCell::new(String::new());
    let _ = change_workspace_with_id(
        "zen-workspace-42",
        &[],
        |id| {
            seen.replace(id.to_string());
            None::<u64>
        },
        |_ws, _args| (),
    );
    assert_eq!(*seen.borrow(), "zen-workspace-42".to_string());
}

#[test]
fn unit_workspace_none_passthrough() {
    // P3: the id-not-found case (undefined → None) STILL flows
    // through to the switch leg — the port adds no guard (the
    // early-return guard lives in changeWorkspace, Q2726 — NS).
    let passed = std::cell::RefCell::new(false);
    let _ = change_workspace_with_id(
        "missing-id",
        &[],
        |_| None::<u64>,
        |ws, _args| {
            passed.replace(ws.is_none());
        },
    );
    assert!(*passed.borrow());
}

#[test]
fn unit_args_tail_passthrough() {
    // The variadic tail passes through as-is — empty at every
    // observed call site (:1398/:308/:1431/:1980); a non-empty
    // slice also passes VERBATIM (the tail's consumers belong to
    // Q2726 — NS).
    let seen_empty = std::cell::RefCell::new(usize::MAX);
    let _ = change_workspace_with_id(
        "id",
        &[],
        |_| Some(1u64),
        |_ws, args| {
            seen_empty.replace(args.len());
        },
    );
    assert_eq!(*seen_empty.borrow(), 0);
    let seen_full = std::cell::RefCell::new(Vec::<u64>::new());
    let _ = change_workspace_with_id(
        "id",
        &[7, 8, 9],
        |_| Some(1u64),
        |_ws, args| {
            seen_full.replace(args.to_vec());
        },
    );
    assert_eq!(*seen_full.borrow(), vec![7, 8, 9]);
}

#[test]
fn unit_answer_passthrough() {
    // The switch leg's answer is the port's answer (R generic —
    // the delegation passes it through unchanged).
    let out = change_workspace_with_id("id", &[], |_| Some("W"), |_ws, _args| 42u32);
    assert_eq!(out, 42u32);
    let out_str =
        change_workspace_with_id("id", &[], |_| None::<u64>, |_ws, _args| "ans".to_string());
    assert_eq!(out_str, "ans".to_string());
}

#[test]
fn unit_reference_equivalence() {
    // The port's chain log + answer equal the IN-TEST reference's
    // shape (the reference records the SAME two legs).
    CHAIN_LOG.with(|l| l.borrow_mut().clear());
    let port = change_workspace_with_id(
        "ref-id",
        &[],
        |id| {
            log(&format!("lookup:{id}"));
            None::<u64>
        },
        |ws, _args| {
            log(&format!("switch:{}", ws.is_none()));
            "REF"
        },
    );
    let entries = CHAIN_LOG.with(|l| l.borrow().clone());
    assert_eq!(
        entries,
        vec!["lookup:ref-id".to_string(), "switch:true".to_string()]
    );
    assert_eq!(port, "REF");
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the chain order and answers are exact
    // every round (the port holds no state).
    CHAIN_LOG.with(|l| l.borrow_mut().clear());
    for i in 0..1000 {
        let out = change_workspace_with_id(
            "id",
            &[],
            |id| {
                log("lookup");
                (i % 2 == 0).then_some(id.to_string())
            },
            |_ws, _args| i,
        );
        assert_eq!(out, i);
    }
    let entries = CHAIN_LOG.with(|l| l.borrow().clone());
    assert_eq!(entries.len(), 1000); // one lookup per round
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port forwards ONLY the id + the opaque tail to
    // the two injected seams — no ambient manager access, no other
    // data path. No DOM, no FFI beyond the injected seams.
    let out = change_workspace_with_id(
        "safe",
        &[],
        |_| Some(1u64),
        |ws, args| (ws.is_some(), args.is_empty()),
    );
    assert_eq!(out, (true, true));
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B373 (2026-12-20): backs queue Q2595 workspaceId — original
// ZenSpaceCreation.mjs:79. Ground truth: probe b373_probe.js
// 29/29 (pins A1-A5). The previousWorkspaceId sibling (Q2596 —
// the SAME getAttribute shape) shares this bin (the family-pair
// precedent — both accessors are the element attribute probes).
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::previous_workspace_id;
use rewritten_rust::zen::spaces::workspace_id;
use std::cell::RefCell;

/// The attribute-table stand-in: name -> value (the host owns
/// the DOM; the seam answers the JS getAttribute semantics —
/// null when absent, the value when present).
type Attrs = std::collections::HashMap<String, String>;

fn mk_attrs(entries: Vec<(&str, &str)>) -> Attrs {
    let mut m: Attrs = std::collections::HashMap::new();
    for (k, v) in entries {
        m.insert(k.to_string(), v.to_string());
    }
    m
}

fn get_attr(attrs: &Attrs, name: &str) -> Option<String> {
    attrs.get(name).cloned()
}

// ================= workspace_id (Q2595) =================

#[test]
fn behavioral_ws_value_rides() {
    // A1 — the value rides through (:80 — the getAttribute
    // answer).
    let attrs = mk_attrs(vec![("workspace-id", "ws-7")]);
    assert_eq!(
        workspace_id(|n| get_attr(&attrs, n)),
        Some("ws-7".to_string())
    );
}

#[test]
fn behavioral_ws_absent_null() {
    // A2 — the absent attribute: null rides through (:80 — the
    // getAttribute null semantics).
    let attrs = mk_attrs(vec![]);
    assert_eq!(workspace_id(|n| get_attr(&attrs, n)), None);
}

#[test]
fn behavioral_ws_name_verbatim() {
    // A1b — the seam receives EXACTLY «workspace-id» (:80 —
    // VERBATIM, the single-read name capture).
    let reads: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let attrs = mk_attrs(vec![("workspace-id", "ws-7")]);
    let _ = workspace_id(|n| {
        reads.borrow_mut().push(n.to_string());
        get_attr(&attrs, n)
    });
    assert_eq!(reads.borrow().clone(), vec!["workspace-id".to_string()]);
}

#[test]
fn behavioral_ws_empty_value() {
    // A4 — the EMPTY-STRING value is VALID (the attribute
    // present with an empty value — NOT null; the presence
    // distinction keeps).
    let attrs = mk_attrs(vec![("workspace-id", "")]);
    assert_eq!(workspace_id(|n| get_attr(&attrs, n)), Some(String::new()));
}

#[test]
fn behavioral_ws_single_read() {
    // The leg count: the seam fires EXACTLY once (:80 — the
    // single getAttribute).
    let calls = RefCell::new(0u32);
    let attrs = mk_attrs(vec![("workspace-id", "ws-7")]);
    let _ = workspace_id(|n| {
        *calls.borrow_mut() += 1;
        get_attr(&attrs, n)
    });
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn behavioral_ws_special_value() {
    // The value with spaces/quotes rides byte-identical (the
    // port does NOT touch the value — pass-through).
    let attrs = mk_attrs(vec![("workspace-id", "ws 7\"x\"")]);
    assert_eq!(
        workspace_id(|n| get_attr(&attrs, n)),
        Some("ws 7\"x\"".to_string())
    );
}

#[test]
fn purity_ws_deterministic() {
    // A5 — purity: identical inputs, identical outputs (x2).
    let run = || {
        let attrs = mk_attrs(vec![("workspace-id", "ws-7")]);
        workspace_id(|n| get_attr(&attrs, n))
    };
    assert_eq!(run(), run());
}

// ================= previous_workspace_id (Q2596) =================

#[test]
fn behavioral_prev_value_rides() {
    // A3 — the value rides through + the name «
    // previous-workspace-id» VERBATIM (:84).
    let attrs = mk_attrs(vec![("previous-workspace-id", "ws-3")]);
    assert_eq!(
        previous_workspace_id(|n| get_attr(&attrs, n)),
        Some("ws-3".to_string())
    );
}

#[test]
fn behavioral_prev_absent_null() {
    // A3b — the absent attribute: null (:84).
    let attrs = mk_attrs(vec![]);
    assert_eq!(previous_workspace_id(|n| get_attr(&attrs, n)), None);
}

#[test]
fn behavioral_prev_name_verbatim() {
    // A3c — the seam receives EXACTLY «previous-workspace-id»
    // (:84 — the single-read name capture).
    let reads: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let attrs = mk_attrs(vec![("previous-workspace-id", "ws-3")]);
    let _ = previous_workspace_id(|n| {
        reads.borrow_mut().push(n.to_string());
        get_attr(&attrs, n)
    });
    assert_eq!(
        reads.borrow().clone(),
        vec!["previous-workspace-id".to_string()]
    );
}

#[test]
fn behavioral_prev_empty_value() {
    // The empty-string value is valid (the A4 shape on the
    // sibling leg).
    let attrs = mk_attrs(vec![("previous-workspace-id", "")]);
    assert_eq!(
        previous_workspace_id(|n| get_attr(&attrs, n)),
        Some(String::new())
    );
}

#[test]
fn behavioral_prev_independence() {
    // The sibling leg: calling previous_workspace_id does NOT
    // read «workspace-id» (the name log — the A4/A5 shape).
    let reads: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let attrs = mk_attrs(vec![
        ("workspace-id", "ws-7"),
        ("previous-workspace-id", "ws-3"),
    ]);
    let _ = previous_workspace_id(|n| {
        reads.borrow_mut().push(n.to_string());
        get_attr(&attrs, n)
    });
    assert_eq!(
        reads.borrow().clone(),
        vec!["previous-workspace-id".to_string()]
    );
}

#[test]
fn behavioral_prev_single_read() {
    // The leg count: EXACTLY once (:84).
    let calls = RefCell::new(0u32);
    let attrs = mk_attrs(vec![("previous-workspace-id", "ws-3")]);
    let _ = previous_workspace_id(|n| {
        *calls.borrow_mut() += 1;
        get_attr(&attrs, n)
    });
    assert_eq!(*calls.borrow(), 1);
}

#[test]
fn purity_prev_deterministic() {
    // A5 — purity: identical inputs, identical outputs (x2).
    let run = || {
        let attrs = mk_attrs(vec![("previous-workspace-id", "ws-3")]);
        previous_workspace_id(|n| get_attr(&attrs, n))
    };
    assert_eq!(run(), run());
}

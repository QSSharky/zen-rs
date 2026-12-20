// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `on_before_tab_select` —
// zen/spaces/manager_getters.rs (B404); original
// src/zen/spaces/ZenSpaceManager.mjs:2607-2626 (Q2746). Pins from
// probe b404_probe.js 78/78 (BS1-BS10; Node v24 host-language
// reimplementation; NOT original-code runs). The gates:
// #inChangingWorkspace || !aTab → false; the tabSpace TRUTHINESS
// ("" is falsy — behaves like a missing attribute); the strict
// !== activeWorkspace; the zen-empty-tab / zen-essential exclusions.
// The side-effect triple in JS order: glance → map write →
// changeWorkspaceWithID (fire-and-forget).
use rewritten_rust::zen::spaces::on_before_tab_select;
use rewritten_rust::zen::spaces::TabSelectFacts;
use std::cell::RefCell;

fn tab(handle: u64, ws_id: Option<&str>, empty: bool, essential: bool) -> TabSelectFacts {
    TabSelectFacts {
        handle,
        zen_workspace_id: ws_id.map(|s| s.to_string()),
        has_zen_empty_tab: empty,
        has_zen_essential: essential,
    }
}

#[test]
fn unit_in_changing_gate() {
    // BS1: #inChangingWorkspace → false, zero side effects.
    let calls = RefCell::new(0);
    let r = on_before_tab_select(
        true,
        Some(&tab(1, Some("ws-b"), false, false)),
        "ws-a",
        |_| {
            *calls.borrow_mut() += 1;
            0
        },
        |_, _| *calls.borrow_mut() += 1,
        |_| *calls.borrow_mut() += 1,
    );
    assert!(!r);
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_null_tab_gate() {
    // BS2: aTab null/undefined → false, zero side effects.
    let calls = RefCell::new(0);
    let r = on_before_tab_select(
        false,
        None,
        "ws-a",
        |_| {
            *calls.borrow_mut() += 1;
            0
        },
        |_, _| *calls.borrow_mut() += 1,
        |_| *calls.borrow_mut() += 1,
    );
    assert!(!r);
    assert_eq!(*calls.borrow(), 0);
}

#[test]
fn unit_missing_attribute() {
    // BS3: the zen-workspace-id attribute missing → false.
    let r = on_before_tab_select(
        false,
        Some(&tab(1, None, false, false)),
        "ws-a",
        |_| 0,
        |_, _| {},
        |_| {},
    );
    assert!(!r);
}

#[test]
fn unit_empty_attribute_falsy() {
    // BS4 (QUIRK): the "" attribute value is FALSY — it behaves like
    // a missing attribute (the JS `tabSpace &&` truthiness gate).
    let r = on_before_tab_select(
        false,
        Some(&tab(1, Some(""), false, false)),
        "ws-a",
        |_| 0,
        |_, _| {},
        |_| {},
    );
    assert!(!r);
}

#[test]
fn unit_same_workspace() {
    // BS5: tabSpace === activeWorkspace → false (no switch).
    let r = on_before_tab_select(
        false,
        Some(&tab(1, Some("ws-a"), false, false)),
        "ws-a",
        |_| 0,
        |_, _| {},
        |_| {},
    );
    assert!(!r);
}

#[test]
fn unit_zen_empty_tab_excluded() {
    // BS6: the zen-empty-tab attribute → false.
    let r = on_before_tab_select(
        false,
        Some(&tab(1, Some("ws-b"), true, false)),
        "ws-a",
        |_| 0,
        |_, _| {},
        |_| {},
    );
    assert!(!r);
}

#[test]
fn unit_zen_essential_excluded() {
    // BS7: the zen-essential attribute → false.
    let r = on_before_tab_select(
        false,
        Some(&tab(1, Some("ws-b"), false, true)),
        "ws-a",
        |_| 0,
        |_, _| {},
        |_| {},
    );
    assert!(!r);
}

#[test]
fn unit_happy_path_order() {
    // BS8: all gates pass → true; the side-effect order: glance →
    // remember (map write) → changeWorkspaceWithID; the remember
    // value = the glance result; the change id = the exact tabSpace.
    let events = RefCell::new(Vec::<String>::new());
    let r = on_before_tab_select(
        false,
        Some(&tab(42, Some("ws-b"), false, false)),
        "ws-a",
        |handle| {
            events.borrow_mut().push(format!("glance:{handle}"));
            99
        },
        |space, glance| {
            events
                .borrow_mut()
                .push(format!("remember:{space}:{glance}"));
        },
        |id| events.borrow_mut().push(format!("withID:{id}")),
    );
    assert!(r);
    assert_eq!(
        *events.borrow(),
        vec!["glance:42", "remember:ws-b:99", "withID:ws-b"]
    );
}

#[test]
fn unit_glance_receives_handle() {
    // BS9: the glance seam receives the tab handle.
    let seen = RefCell::new(0);
    on_before_tab_select(
        false,
        Some(&tab(7, Some("ws-b"), false, false)),
        "ws-a",
        |handle| {
            *seen.borrow_mut() = handle;
            0
        },
        |_, _| {},
        |_| {},
    );
    assert_eq!(*seen.borrow(), 7);
}

#[test]
fn unit_change_id_verbatim() {
    // BS10: the changeWorkspaceWithID leg receives the tabSpace
    // VERBATIM (whitespace included — no trimming).
    let seen = RefCell::new(Vec::<String>::new());
    let r = on_before_tab_select(
        false,
        Some(&tab(1, Some("  ws-b  "), false, false)),
        "ws-a",
        |_| 0,
        |_, _| {},
        |id| seen.borrow_mut().push(id.to_string()),
    );
    assert!(r);
    assert_eq!(*seen.borrow(), vec!["  ws-b  ".to_string()]);
}

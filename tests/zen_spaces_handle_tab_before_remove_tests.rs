// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handleTabBeforeRemove()` —
// `src/zen/spaces/ZenSpaceManager.mjs:1312` (Q2694 — size 9): the
// workspaceEnabled/isClosingWindow guard + the
// getElementById("cmd_closeWindow").doCommand() chain. Citation:
// ZenSpaceManager.mjs:1312 — the queue row Q2694 (own line, exact,
// no range). Pins from probe b200_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::handle_tab_before_remove;
use std::cell::Cell;

/// The IN-TEST reference — an independent guard+chain model.
fn ref_handle(enabled: bool, closing: bool, seen: &mut Vec<&'static str>) {
    // JS: if (!this.workspaceEnabled || !this._isClosingWindow) { return; }
    if !enabled || !closing {
        return;
    }
    seen.push("getElement");
    seen.push("doCommand");
}

#[test]
fn unit_guard_workspace_disabled_no_seams() {
    // P1: workspaceEnabled false — the guard trips; BOTH seams
    // stay silent (the getElementById leg never runs).
    let seen = std::cell::RefCell::new(Vec::new());
    handle_tab_before_remove(
        false,
        true,
        |_| {
            seen.borrow_mut().push("getElement");
            Some(7)
        },
        |_| seen.borrow_mut().push("doCommand"),
    );
    assert_eq!(seen.borrow().len(), 0);
}

#[test]
fn unit_guard_not_closing_no_seams() {
    // P1: _isClosingWindow false — the guard trips (the second
    // operand); both seams silent.
    let seen = std::cell::RefCell::new(Vec::new());
    handle_tab_before_remove(
        true,
        false,
        |_| {
            seen.borrow_mut().push("getElement");
            Some(7)
        },
        |_| seen.borrow_mut().push("doCommand"),
    );
    assert_eq!(seen.borrow().len(), 0);
}

#[test]
fn unit_guard_pass_full_chain_order() {
    // P1: both operands true — getElementById FIRST, doCommand
    // SECOND (the JS chain order).
    let seen = std::cell::RefCell::new(Vec::new());
    handle_tab_before_remove(
        true,
        true,
        |_| {
            seen.borrow_mut().push("getElement");
            Some(7)
        },
        |_| seen.borrow_mut().push("doCommand"),
    );
    assert_eq!(*seen.borrow(), vec!["getElement", "doCommand"]);
}

#[test]
fn unit_literal_cmd_close_window_verbatim() {
    // P1: the VERBATIM id "cmd_closeWindow" reaches the
    // getElementById seam; the resolved handle flows to doCommand.
    let id_seen = std::cell::RefCell::new(String::new());
    let handle_seen = Cell::new(0u64);
    handle_tab_before_remove(
        true,
        true,
        |id| {
            *id_seen.borrow_mut() = id.to_string();
            Some(42)
        },
        |el| handle_seen.set(el),
    );
    assert_eq!(*id_seen.borrow(), "cmd_closeWindow");
    assert_eq!(handle_seen.get(), 42);
}

#[test]
fn unit_null_element_skips_do_command() {
    // The JS null-chain edge (getElementById -> null would throw in
    // JS): the port models Option — None skips doCommand WITHOUT
    // panicking (documented host wiring: the element exists).
    let calls = Cell::new(0);
    handle_tab_before_remove(
        true,
        true,
        |_| None,
        |_| {
            calls.set(calls.get() + 1);
        },
    );
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: extreme element handles (0 / u64::MAX) never
    // panic (the port forwards them verbatim).
    for handle in [0u64, u64::MAX] {
        let seen = Cell::new(0u64);
        handle_tab_before_remove(true, true, |_| Some(handle), |el| seen.set(el));
        assert_eq!(seen.get(), handle);
    }
}

#[test]
fn family_pair_get_element_by_id_literals() {
    // Family pin: the getElementById-seam family —
    // pinned_tabs_container (manager_getters) uses the same seam
    // shape with the VERBATIM id "pinned-tabs-container"; this
    // port's id is "cmd_closeWindow" (distinct literals, shared
    // shape).
    let container = rewritten_rust::zen::spaces::pinned_tabs_container(
        false, // !workspaceEnabled branch -> getElementById leg
        true,
        |_| Some(5u64),
        None,
    );
    assert_eq!(container, Some(5));
    // and this port:
    let id_seen = std::cell::RefCell::new(String::new());
    handle_tab_before_remove(
        true,
        true,
        |id| {
            *id_seen.borrow_mut() = id.to_string();
            None
        },
        |_| (),
    );
    assert_eq!(*id_seen.borrow(), "cmd_closeWindow");
    assert_ne!(*id_seen.borrow(), "pinned-tabs-container");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every (enabled, closing) shape matches the
    // independent reference — stable answers, no drift.
    for i in 0..1000 {
        let enabled = i % 2 == 0;
        let closing = i % 3 == 0;
        let mut expect = Vec::new();
        ref_handle(enabled, closing, &mut expect);
        let actual = std::cell::RefCell::new(Vec::new());
        handle_tab_before_remove(
            enabled,
            closing,
            |_| {
                actual.borrow_mut().push("getElement");
                Some(7) // the element exists — the doCommand leg runs
            },
            |_| actual.borrow_mut().push("doCommand"),
        );
        assert_eq!(*actual.borrow(), expect, "case {i}");
    }
}

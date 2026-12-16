// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO urlbar: per-branch tests for the clean-room
// `handleUrlbarClose` port (queue Q3127, original
// `ZenUrlbarController.mjs:208-300`, size 93). The port replaced the
// println mock that previously backed this DONE row (the mock lives
// in `src/zen/urlbar/lib.rs:118` and is intentionally untouched; P4
// urlbar decision 2026-12-16, welcome/tabs/folders/common precedent).
// Baseline categories plus one test per branch: the leading guard,
// the owner block, the 5-condition lastTab guard (each arm), the
// onSwitch-vs-deferred clear arms, the setURI-first label quirk, the
// nested-timer owner re-check (interference), the selectedTab guard
// arms, the both-flags second setURI, and the else-if owner null.

use rewritten_rust::zen::urlbar::{handle_urlbar_close, UrlbarCloseInput, UrlbarCloseUpdate};

fn base_input() -> UrlbarCloseInput {
    UrlbarCloseInput {
        close_seq: 7,
        on_switch: false,
        on_element_picked: false,
        zen_handle_urlbar_close_was_set: false,
        is_focused_before: true,
        is_owner: true,
        is_owner_nested: true,
        last_tab_exists: true,
        last_tab_closing: false,
        last_tab_document_global_exists: true,
        last_tab_document_global_closed: false,
        selected_tab_is_last_tab: true,
        newtab_button_count: 2,
        untrimmed_value: Some("typed text".to_string()),
        had_clear_timeout: true,
        wait_to_clear: 200.0,
        prev_urlbar_label: Some("prev.example.com".to_string()),
        selected_tab_exists: true,
        selected_tab_has_linked_browser: true,
        selected_tab_closing: false,
        browser_state_exists: true,
    }
}

fn at(input: &UrlbarCloseInput) -> UrlbarCloseUpdate {
    handle_urlbar_close(input)
}

#[test]
fn unit_happy_path_owner_focused() {
    // Owner at every check, focused before, else-arm clear, label set,
    // everything fires.
    let result = at(&base_input());
    assert!(!result.zen_handle_urlbar_close_nulled);
    assert!(result.zen_newtab_attribute_removed);
    assert!(result.last_tab_visually_selected);
    assert!(result.last_tab_cleared);
    assert_eq!(result.newtab_buttons_unmarked, 2);
    assert!(!result.clear_session_data_called);
    assert_eq!(result.last_search_set_to, Some("typed text".to_string()));
    assert!(result.clear_timeout_cleared);
    assert!(result.clear_timeout_scheduled);
    assert_eq!(result.clear_timeout_delay, 200.0);
    assert!(result.set_uri_first_called);
    assert_eq!(
        result.set_uri_first_uri,
        Some("prev.example.com".to_string())
    );
    assert!(!result.set_uri_first_due_to_tab_switch);
    assert!(result.set_uri_first_is_same_document);
    assert!(result.revert_called);
    assert!(result.zen_urlbar_closed_dispatched);
    assert!(!result.nested_early_returned);
    assert!(result.nested_owner_nulled);
    assert!(result.view_close_called);
    assert!(result.update_text_overflow_called);
    assert!(!result.set_uri_second_called);
    // The selectedTab guard's 4th condition is onSwitch — false here,
    // so the browser-state fetch never runs (covered in the guard-arms test).
    assert!(!result.browser_state_fetched);
    assert!(!result.owner_nulled_in_else);
}

#[test]
fn unit_plain_non_owner_unfocused_close() {
    // Nothing owned, nothing focused: only the (unset) leading guard.
    let mut input = base_input();
    input.zen_handle_urlbar_close_was_set = false;
    input.is_focused_before = false;
    input.is_owner = false;
    input.is_owner_nested = false;
    let result = at(&input);
    assert!(!result.zen_handle_urlbar_close_nulled);
    assert!(!result.zen_newtab_attribute_removed);
    assert!(!result.last_tab_visually_selected);
    assert_eq!(result.newtab_buttons_unmarked, 0);
    assert!(!result.clear_session_data_called);
    assert_eq!(result.last_search_set_to, None);
    assert!(!result.clear_timeout_cleared);
    assert!(!result.clear_timeout_scheduled);
    assert!(!result.set_uri_first_called);
    assert!(!result.revert_called);
    assert!(!result.zen_urlbar_closed_dispatched);
    assert!(!result.nested_owner_nulled);
    assert!(!result.view_close_called);
    assert!(!result.set_uri_second_called);
    assert!(!result.browser_state_fetched);
    assert!(!result.owner_nulled_in_else);
}

#[test]
fn contract_event_detail_and_set_uri_fields_verbatim() {
    // The CustomEvent detail carries the arguments verbatim; the
    // setURI fields derive from onSwitch (dueToTabSwitch = onSwitch,
    // isSameDocument = !onSwitch) — including when the call itself
    // did not run (the derivation is total, the call is gated).
    let mut input = base_input();
    input.close_seq = u32::MAX;
    input.on_switch = true;
    input.on_element_picked = true;
    let result = at(&input);
    assert!(result.zen_urlbar_closed_dispatched);
    assert_eq!(result.event_detail_close_seq, u32::MAX);
    assert!(result.event_detail_on_switch);
    assert!(result.event_detail_on_element_picked);
    assert!(result.set_uri_first_due_to_tab_switch);
    assert!(!result.set_uri_first_is_same_document);
    assert_eq!(result.view_close_element_picked, true);
}

#[test]
fn contract_clear_session_data_seam_only_in_switch_arm() {
    // The immediate clear is the Q3125 NOT_STARTED seam — recorded,
    // and ONLY in the onSwitch arm inside the owner block.
    let mut on_switch = base_input();
    on_switch.on_switch = true;
    assert!(at(&on_switch).clear_session_data_called);
    let mut off_switch = base_input();
    off_switch.on_switch = false;
    assert!(!at(&off_switch).clear_session_data_called);
    // Non-owner: the arm never runs either.
    let mut non_owner = base_input();
    non_owner.on_switch = true;
    non_owner.is_owner = false;
    non_owner.is_focused_before = false;
    assert!(!at(&non_owner).clear_session_data_called);
}

#[test]
fn edge_owner_block_skipped_keeps_rich_inputs() {
    // isOwner false: the whole owner block and the deferred clear stay
    // dark even with otherwise rich inputs (lastTab guard, buttons,
    // label, timeout all present).
    let mut input = base_input();
    input.is_owner = false;
    input.is_focused_before = false; // route to the else-if arm
    input.is_owner_nested = false;
    let result = at(&input);
    assert!(!result.zen_newtab_attribute_removed);
    assert!(!result.last_tab_visually_selected);
    assert!(!result.last_tab_cleared);
    assert_eq!(result.newtab_buttons_unmarked, 0);
    assert_eq!(result.last_search_set_to, None);
    assert!(!result.clear_timeout_scheduled);
    assert!(!result.set_uri_first_called);
    assert!(!result.revert_called);
    assert!(!result.owner_nulled_in_else); // else-if re-checks ownership
}

#[test]
fn edge_nested_early_return_on_interference() {
    // Focused + nested re-check FAILS (someone else took the bar in
    // the meantime): the event still dispatches, then the nested body
    // early-returns — no owner null, no view close, no overflow.
    let mut input = base_input();
    input.is_owner_nested = false;
    let result = at(&input);
    assert!(result.zen_urlbar_closed_dispatched);
    assert!(result.nested_early_returned);
    assert!(!result.nested_owner_nulled);
    assert!(!result.view_close_called);
    assert!(!result.update_text_overflow_called);
    assert!(!result.set_uri_second_called);
    assert!(!result.browser_state_fetched);
    // The outer owner block still ran (same tick, check 1 passed).
    assert!(result.zen_newtab_attribute_removed);
    assert!(result.revert_called);
}

#[test]
fn edge_else_if_owner_null_when_unfocused() {
    // Not focused + owner at check 3 (same tick as check 1): the
    // else-if nulls the owner; no nested timer exists.
    let mut input = base_input();
    input.is_focused_before = false;
    let result = at(&input);
    assert!(result.owner_nulled_in_else);
    assert!(!result.zen_urlbar_closed_dispatched);
    assert!(!result.nested_early_returned);
    assert!(!result.nested_owner_nulled);
    // The owner block ran (check 1).
    assert!(result.zen_newtab_attribute_removed);
}

#[test]
fn behavioral_independent_reference_over_domain() {
    // Independent reference mirroring the JS in an explicit-branch
    // style (instead of the straight-line booleans of the port).
    fn reference(input: &UrlbarCloseInput) -> UrlbarCloseUpdate {
        let mut out = UrlbarCloseUpdate {
            zen_handle_urlbar_close_nulled: false,
            zen_newtab_attribute_removed: false,
            last_tab_visually_selected: false,
            last_tab_cleared: false,
            newtab_buttons_unmarked: 0,
            clear_session_data_called: false,
            last_search_set_to: None,
            clear_timeout_cleared: false,
            clear_timeout_scheduled: false,
            clear_timeout_delay: input.wait_to_clear,
            set_uri_first_called: false,
            set_uri_first_uri: None,
            set_uri_first_due_to_tab_switch: input.on_switch,
            set_uri_first_is_same_document: !input.on_switch,
            revert_called: false,
            zen_urlbar_closed_dispatched: input.is_focused_before,
            event_detail_on_switch: input.on_switch,
            event_detail_on_element_picked: input.on_element_picked,
            event_detail_close_seq: input.close_seq,
            nested_early_returned: false,
            nested_owner_nulled: false,
            view_close_called: false,
            view_close_element_picked: input.on_element_picked,
            update_text_overflow_called: false,
            set_uri_second_called: false,
            browser_state_fetched: false,
            browser_state_urlbar_focused_nulled: false,
            owner_nulled_in_else: false,
        };
        if input.zen_handle_urlbar_close_was_set {
            out.zen_handle_urlbar_close_nulled = true;
        }
        if input.is_owner {
            out.zen_newtab_attribute_removed = true;
            let last_tab_ok = input.last_tab_exists
                && !input.last_tab_closing
                && input.last_tab_document_global_exists
                && !input.last_tab_document_global_closed
                && input.selected_tab_is_last_tab;
            if last_tab_ok {
                out.last_tab_visually_selected = true;
                out.last_tab_cleared = true;
            }
            out.newtab_buttons_unmarked = input.newtab_button_count;
            if input.on_switch {
                out.clear_session_data_called = true;
                // clearSessionData NULLS the label — the setURI below
                // can never run in this arm (recorded quirk).
            } else {
                match &input.untrimmed_value {
                    Some(v) => out.last_search_set_to = Some(v.clone()),
                    None => out.last_search_set_to = Some(String::new()),
                }
                if input.had_clear_timeout {
                    out.clear_timeout_cleared = true;
                }
                out.clear_timeout_scheduled = true;
                if input.prev_urlbar_label.is_some() {
                    out.set_uri_first_called = true;
                    out.set_uri_first_uri = input.prev_urlbar_label.clone();
                }
            }
            out.revert_called = true;
        }
        if input.is_focused_before {
            if !input.is_owner_nested {
                out.nested_early_returned = true;
            } else {
                out.nested_owner_nulled = true;
                out.view_close_called = true;
                out.update_text_overflow_called = true;
                if input.on_element_picked && input.on_switch {
                    out.set_uri_second_called = true;
                }
                if input.selected_tab_exists
                    && input.selected_tab_has_linked_browser
                    && !input.selected_tab_closing
                    && input.on_switch
                {
                    out.browser_state_fetched = true;
                    if input.browser_state_exists {
                        out.browser_state_urlbar_focused_nulled = true;
                    }
                }
            }
        } else if input.is_owner {
            out.owner_nulled_in_else = true;
        }
        out
    }

    let cases: Vec<(fn(&mut UrlbarCloseInput), &str)> = vec![
        (|_| {}, "base"),
        (|i: &mut UrlbarCloseInput| i.on_switch = true, "on-switch"),
        (
            |i: &mut UrlbarCloseInput| {
                i.on_switch = true;
                i.on_element_picked = true;
            },
            "both-flags",
        ),
        (
            |i: &mut UrlbarCloseInput| {
                i.is_owner = false;
                i.is_focused_before = false;
            },
            "non-owner-unfocused",
        ),
        (
            |i: &mut UrlbarCloseInput| {
                i.is_owner = false;
            },
            "non-owner-focused",
        ),
        (
            |i: &mut UrlbarCloseInput| {
                i.is_owner_nested = false;
            },
            "interference",
        ),
        (
            |i: &mut UrlbarCloseInput| {
                i.is_focused_before = false;
            },
            "unfocused-owner",
        ),
        (
            |i: &mut UrlbarCloseInput| {
                i.zen_handle_urlbar_close_was_set = true;
                i.is_owner = false;
                i.is_focused_before = false;
            },
            "guard-only",
        ),
        (
            |i: &mut UrlbarCloseInput| i.last_tab_closing = true,
            "last-tab-closing",
        ),
        (
            |i: &mut UrlbarCloseInput| {
                i.prev_urlbar_label = None;
            },
            "no-label",
        ),
        (
            |i: &mut UrlbarCloseInput| {
                i.untrimmed_value = None;
            },
            "no-untrimmed",
        ),
        (
            |i: &mut UrlbarCloseInput| {
                i.had_clear_timeout = false;
            },
            "no-timeout",
        ),
        (
            |i: &mut UrlbarCloseInput| {
                i.on_switch = true;
                i.selected_tab_closing = true;
            },
            "selected-tab-closing",
        ),
        (
            |i: &mut UrlbarCloseInput| {
                i.on_switch = true;
                i.browser_state_exists = false;
            },
            "no-browser-state",
        ),
        (
            |i: &mut UrlbarCloseInput| i.newtab_button_count = 0,
            "zero-buttons",
        ),
    ];
    for (mutate, name) in cases {
        let mut input = base_input();
        mutate(&mut input);
        let result = at(&input);
        let expected = reference(&input);
        assert_eq!(result, expected, "case: {name}");
    }
}

#[test]
fn security_no_panic_over_extremes() {
    // Exotic values never panic; passthroughs stay exact.
    let mut input = base_input();
    input.close_seq = u32::MAX;
    input.wait_to_clear = f64::INFINITY;
    input.newtab_button_count = usize::MAX;
    input.untrimmed_value = Some(String::new());
    input.prev_urlbar_label = Some(String::new());
    let result = at(&input);
    assert_eq!(result.event_detail_close_seq, u32::MAX);
    assert_eq!(result.clear_timeout_delay, f64::INFINITY);
    assert_eq!(result.newtab_buttons_unmarked, usize::MAX);
    assert_eq!(result.last_search_set_to, Some(String::new()));
    assert_eq!(result.set_uri_first_uri, Some(String::new()));
    // Zero-delay deferred clear.
    input.wait_to_clear = 0.0;
    assert_eq!(at(&input).clear_timeout_delay, 0.0);
    // Negative delay passthrough (the port is value-faithful).
    input.wait_to_clear = -1.0;
    assert_eq!(at(&input).clear_timeout_delay, -1.0);
}

// Branch: the leading guard — set flag nulled, unset flag untouched.
#[test]
fn branch_leading_guard_arms() {
    let mut input = base_input();
    input.zen_handle_urlbar_close_was_set = true;
    assert!(at(&input).zen_handle_urlbar_close_nulled);
    input.zen_handle_urlbar_close_was_set = false;
    assert!(!at(&input).zen_handle_urlbar_close_nulled);
}

// Branch: the 5-condition lastTab guard — the pass arm plus EACH
// condition failing on its own (closing / no documentGlobal /
// closed document / not the selected tab / no lastTab at all).
#[test]
fn branch_last_tab_guard_all_arms() {
    let pass = at(&base_input());
    assert!(pass.last_tab_visually_selected);
    assert!(pass.last_tab_cleared);
    let failures: Vec<(fn(&mut UrlbarCloseInput), &str)> = vec![
        (|i| i.last_tab_closing = true, "closing"),
        (
            |i| i.last_tab_document_global_exists = false,
            "no-document-global",
        ),
        (
            |i| i.last_tab_document_global_closed = true,
            "closed-document",
        ),
        (|i| i.selected_tab_is_last_tab = false, "not-selected"),
        (|i| i.last_tab_exists = false, "no-last-tab"),
    ];
    for (mutate, name) in failures {
        let mut input = base_input();
        mutate(&mut input);
        let result = at(&input);
        assert!(
            !result.last_tab_visually_selected && !result.last_tab_cleared,
            "guard arm: {name}"
        );
        // The rest of the owner block still runs.
        assert!(result.zen_newtab_attribute_removed, "arm: {name}");
        assert!(result.revert_called, "arm: {name}");
    }
}

// Branch: the clear arms — onSwitch immediate vs else deferred, with
// and without a pending timeout to clear.
#[test]
fn branch_clear_arms_and_timeout_guard() {
    let mut switch = base_input();
    switch.on_switch = true;
    let r = at(&switch);
    assert!(r.clear_session_data_called);
    assert!(!r.clear_timeout_scheduled);
    assert!(!r.clear_timeout_cleared);
    assert_eq!(r.last_search_set_to, None);

    let mut plain = base_input();
    plain.had_clear_timeout = false;
    let r = at(&plain);
    assert!(!r.clear_session_data_called);
    assert!(r.clear_timeout_scheduled);
    assert!(
        !r.clear_timeout_cleared,
        "no pending timeout → nothing to clear"
    );
}

// Branch (FIDELITY QUIRK): the first setURI — the onSwitch arm's
// clearSessionData NULLS the label, so the label check can never fire
// there even with a Some label at entry; the else arm fires it.
#[test]
fn branch_set_uri_first_label_quirk() {
    let mut switch = base_input();
    switch.on_switch = true;
    // Label was Some at entry — but the arm nulls it first.
    assert!(switch.prev_urlbar_label.is_some());
    let r = at(&switch);
    assert!(
        !r.set_uri_first_called,
        "onSwitch arm: clearSessionData nulls the label before the check"
    );
    assert_eq!(r.set_uri_first_uri, None);

    let mut plain = base_input();
    let r = at(&plain);
    assert!(r.set_uri_first_called);
    assert_eq!(r.set_uri_first_uri, Some("prev.example.com".to_string()));
    assert!(r.set_uri_first_is_same_document); // !onSwitch

    // No label at all (else arm): no call.
    plain.prev_urlbar_label = None;
    let r = at(&plain);
    assert!(!r.set_uri_first_called);
}

// Branch: the second setURI — needs BOTH flags (element picked AND
// switch); either alone (or neither) skips it.
#[test]
fn branch_set_uri_second_both_flags() {
    let mut both = base_input();
    both.on_element_picked = true;
    both.on_switch = true;
    assert!(at(&both).set_uri_second_called);

    let mut picked_only = base_input();
    picked_only.on_element_picked = true;
    assert!(!at(&picked_only).set_uri_second_called);

    let mut switch_only = base_input();
    switch_only.on_switch = true;
    // onSwitch also gates the selectedTab guard — separate outcome.
    assert!(!at(&switch_only).set_uri_second_called);

    let mut neither = base_input();
    assert!(!at(&neither).set_uri_second_called);
}

// Branch: the selectedTab guard — the pass arm, each failing
// condition, and the missing-browser-state arm (fetched, not reset).
#[test]
fn branch_selected_tab_guard_arms() {
    let mut pass = base_input();
    pass.on_switch = true; // the guard's 4th condition
    let r = at(&pass);
    assert!(r.browser_state_fetched);
    assert!(r.browser_state_urlbar_focused_nulled);

    let failures: Vec<(fn(&mut UrlbarCloseInput), &str)> = vec![
        (
            |i| {
                i.on_switch = true;
                i.selected_tab_exists = false;
            },
            "no-selected-tab",
        ),
        (
            |i| {
                i.on_switch = true;
                i.selected_tab_has_linked_browser = false;
            },
            "no-linked-browser",
        ),
        (
            |i| {
                i.on_switch = true;
                i.selected_tab_closing = true;
            },
            "closing",
        ),
    ];
    for (mutate, name) in failures {
        let mut input = base_input();
        mutate(&mut input);
        let result = at(&input);
        assert!(!result.browser_state_fetched, "guard arm: {name}");
    }
    // onSwitch false: the 4th condition fails even with a full tab.
    let mut no_switch = base_input();
    assert!(!at(&no_switch).browser_state_fetched);

    // Guard passes but the state is null: fetched, not reset.
    let mut no_state = base_input();
    no_state.on_switch = true;
    no_state.browser_state_exists = false;
    let r = at(&no_state);
    assert!(r.browser_state_fetched);
    assert!(!r.browser_state_urlbar_focused_nulled);
}

// Branch: the newtabButtons loop — zero buttons (empty loop) vs many
// (count recorded verbatim).
#[test]
fn branch_newtab_buttons_loop_arms() {
    let mut zero = base_input();
    zero.newtab_button_count = 0;
    let r = at(&zero);
    assert_eq!(r.newtab_buttons_unmarked, 0);
    assert!(r.zen_newtab_attribute_removed); // the loop is inside the owner block

    let mut many = base_input();
    many.newtab_button_count = 5;
    assert_eq!(at(&many).newtab_buttons_unmarked, 5);
}

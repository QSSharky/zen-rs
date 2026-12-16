// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// P4 RETRO folders: per-branch tests for the clean-room `initTabsPopup`
// port (queue Q1117, original `ZenFolders.mjs:197-222`). The port
// replaced the println mock that previously backed this DONE row (P4
// decision 2026-12-16, spaces/welcome/tabs precedent). Baseline
// categories plus one test per lookup/throw/filter/timer branch. The
// verbatim element ids and the 200 ms delay live in the port source.

use rewritten_rust::zen::folders::{
    init_tabs_popup, TabsPopupInput, TabsPopupItem, TabsPopupResult,
};

fn label(value: &str) -> TabsPopupItem {
    TabsPopupItem {
        data_label: Some(value.to_string()),
    }
}

fn base_input() -> TabsPopupInput {
    TabsPopupInput {
        popup_present: true,
        search_present: true,
        tabs_list_present: true,
        search_value: String::new(),
        items: vec![label("alpha"), label("beta")],
        fire_input: false,
        fire_mouseover: false,
        fire_mouseout: false,
        mouseout_timer_fires: None,
    }
}

fn inert() -> TabsPopupResult {
    TabsPopupResult::default()
}

#[test]
fn unit_full_registration_without_events() {
    // All elements present, no event fired: the lookups and the three
    // listener registrations happen, nothing else.
    let result = init_tabs_popup(&base_input());
    assert!(result.popup_lookup_done);
    assert!(result.search_query_done);
    assert!(result.tabs_list_query_done);
    assert!(result.input_listener_registered);
    assert!(result.mouseover_listener_registered);
    assert!(result.mouseout_listener_registered);
    assert_eq!(result.normalized_query, None);
    assert!(result.hidden_items.is_empty());
    assert!(!result.missing_label_threw);
    assert!(!result.popup_timer_cleared);
    assert!(!result.popup_timer_scheduled);
    assert!(!result.mouseout_hover_guard_returned);
    assert!(!result.hide_popup_called);
}

#[test]
fn contract_lookup_order_and_throw_points() {
    // A null popup throws at the search querySelector line: neither
    // list query nor any listener happens.
    let mut input = base_input();
    input.popup_present = false;
    let result = init_tabs_popup(&input);
    assert!(result.popup_lookup_done);
    assert!(result.popup_null_type_error);
    assert!(!result.search_query_done);
    assert!(!result.tabs_list_query_done);
    assert!(!result.input_listener_registered);

    // A missing search element still records BOTH queries (they precede
    // the first addEventListener), then throws at the listener line.
    input.popup_present = true;
    input.search_present = false;
    let result = init_tabs_popup(&input);
    assert!(result.search_query_done);
    assert!(result.tabs_list_query_done);
    assert!(result.search_null_type_error);
    assert!(!result.input_listener_registered);
    assert!(!result.mouseover_listener_registered);
    assert!(!result.mouseout_listener_registered);
}

#[test]
fn edge_empty_item_list_never_throws() {
    // The filter over zero children is a no-op loop.
    let mut input = base_input();
    input.items = vec![];
    input.fire_input = true;
    let result = init_tabs_popup(&input);
    assert_eq!(result.normalized_query.as_deref(), Some(""));
    assert!(result.hidden_items.is_empty());
    assert!(!result.missing_label_threw);
}

#[test]
fn edge_empty_query_matches_every_label() {
    // String.prototype.includes("") is true for every string: with an
    // empty search value nothing is hidden.
    let mut input = base_input();
    input.items = vec![label("alpha"), label(""), label("beta")];
    input.fire_input = true;
    let result = init_tabs_popup(&input);
    assert_eq!(result.hidden_items, vec![false, false, false]);
    assert!(!result.missing_label_threw);
}

#[test]
fn behavioral_independent_reference_over_domain() {
    // Independent reference in a different style: boolean accumulators
    // for the lookup stages and a position-based prefix computation for
    // the filter loop.
    fn reference(input: &TabsPopupInput) -> TabsPopupResult {
        let popup_ok = input.popup_present;
        let search_ok = popup_ok && input.search_present;
        let mut out = TabsPopupResult {
            popup_lookup_done: true,
            popup_null_type_error: !popup_ok,
            search_query_done: popup_ok,
            tabs_list_query_done: popup_ok,
            search_null_type_error: popup_ok && !input.search_present,
            input_listener_registered: search_ok,
            mouseover_listener_registered: search_ok,
            mouseout_listener_registered: search_ok,
            ..inert()
        };
        if search_ok && input.fire_input {
            let query = input.search_value.to_lowercase();
            out.normalized_query = Some(query.clone());
            let labels: Vec<Option<String>> = input
                .items
                .iter()
                .map(|item| item.data_label.clone())
                .collect();
            match labels.iter().position(|item| item.is_none()) {
                None => {
                    out.hidden_items = labels
                        .iter()
                        .map(|item| !item.as_ref().unwrap().contains(&query))
                        .collect();
                }
                Some(stop) => {
                    out.hidden_items = labels[..stop]
                        .iter()
                        .map(|item| !item.as_ref().unwrap().contains(&query))
                        .collect();
                    out.missing_label_threw = true;
                }
            }
        }
        out.popup_timer_cleared = input.fire_mouseover;
        out.popup_timer_scheduled = input.fire_mouseout;
        out.mouseout_hover_guard_returned = input.mouseout_timer_fires == Some(true);
        out.hide_popup_called = input.mouseout_timer_fires == Some(false);
        out
    }

    let cases: Vec<TabsPopupInput> = vec![
        base_input(),
        {
            let mut input = base_input();
            input.popup_present = false;
            input
        },
        {
            let mut input = base_input();
            input.search_present = false;
            input
        },
        {
            let mut input = base_input();
            input.fire_input = true;
            input.search_value = "ALP".to_string();
            input.items = vec![label("alpha"), label("beta")];
            input
        },
        {
            let mut input = base_input();
            input.fire_input = true;
            input.search_value = "zz".to_string();
            input.items = vec![label("alpha"), label("beta")];
            input
        },
        {
            let mut input = base_input();
            input.fire_input = true;
            input.items = vec![
                label("alpha"),
                TabsPopupItem { data_label: None },
                label("gamma"),
            ];
            input
        },
        {
            let mut input = base_input();
            input.fire_mouseover = true;
            input
        },
        {
            let mut input = base_input();
            input.fire_mouseout = true;
            input
        },
        {
            let mut input = base_input();
            input.fire_mouseout = true;
            input.mouseout_timer_fires = Some(true);
            input
        },
        {
            let mut input = base_input();
            input.fire_mouseout = true;
            input.mouseout_timer_fires = Some(false);
            input
        },
        {
            let mut input = base_input();
            input.fire_input = true;
            input.fire_mouseover = true;
            input.fire_mouseout = true;
            input.mouseout_timer_fires = Some(false);
            input.search_value = "BE".to_string();
            input
        },
    ];

    for input in &cases {
        assert_eq!(init_tabs_popup(input), reference(input), "{input:?}");
    }
}

#[test]
fn security_no_panic_over_extremes() {
    // Exotic labels never panic; the hidden-prefix invariant holds.
    let exotic = [
        "",
        " ",
        "\t\n",
        "ünïcödé",
        &"x".repeat(10_000),
        "ALPHA",
        "Alpha",
    ];
    for value in exotic {
        for query in ["", "a", "X", value] {
            let mut input = base_input();
            input.search_value = query.to_string();
            input.items = vec![
                label(value),
                TabsPopupItem { data_label: None },
                label(value),
            ];
            input.fire_input = true;
            let result = init_tabs_popup(&input);
            assert!(result.hidden_items.len() <= input.items.len());
            if !result.missing_label_threw {
                assert_eq!(result.hidden_items.len(), input.items.len());
            }
        }
    }
}

// Branch: the popup lookup — a missing popup throws BEFORE both
// queries (the search querySelector line reads off the null popup).
#[test]
fn branch_popup_absent_throws_before_queries() {
    let mut input = base_input();
    input.popup_present = false;
    let result = init_tabs_popup(&input);
    assert_eq!(
        result,
        TabsPopupResult {
            popup_lookup_done: true,
            popup_null_type_error: true,
            ..inert()
        }
    );
}

// Branch: the search element — missing it throws at the FIRST
// addEventListener, after both queries already ran.
#[test]
fn branch_search_absent_throws_at_listener_registration() {
    let mut input = base_input();
    input.search_present = false;
    let result = init_tabs_popup(&input);
    assert!(result.search_query_done);
    assert!(result.tabs_list_query_done);
    assert!(result.search_null_type_error);
    assert!(!result.input_listener_registered);
}

// Branch: the input filter — the query is lowercased but the labels
// are NOT: case-sensitive inclusion, asymmetric on purpose (pinned).
#[test]
fn branch_input_filter_case_asymmetry() {
    let mut input = base_input();
    input.search_value = "ALPHA".to_string();
    input.items = vec![label("alpha"), label("Alpha"), label("ALPHA")];
    input.fire_input = true;
    let result = init_tabs_popup(&input);
    // "alpha".contains("alpha") → shown; "Alpha"/"ALPHA" do not → hidden.
    assert_eq!(result.hidden_items, vec![false, true, true]);
    assert_eq!(result.normalized_query.as_deref(), Some("alpha"));
}

// Branch: the input filter — substring semantics (not equality).
#[test]
fn branch_input_filter_is_substring() {
    let mut input = base_input();
    input.search_value = "oob".to_string();
    input.items = vec![label("foobar"), label("bar")];
    input.fire_input = true;
    let result = init_tabs_popup(&input);
    assert_eq!(result.hidden_items, vec![false, true]);
}

// Branch: a missing data-label attribute throws MID-LOOP — the
// processed prefix is returned, the offending and later items keep
// their previous state.
#[test]
fn branch_missing_label_throws_mid_loop() {
    let mut input = base_input();
    input.items = vec![
        label("alpha"),
        TabsPopupItem { data_label: None },
        label("zeta"),
    ];
    input.search_value = "alp".to_string();
    input.fire_input = true;
    let result = init_tabs_popup(&input);
    // item 0: "alpha".contains("alp") → hidden false; then the throw.
    assert_eq!(result.hidden_items, vec![false]);
    assert!(result.missing_label_threw);
    assert_eq!(
        result.normalized_query.as_deref(),
        Some("alp"),
        "the query is computed before the loop"
    );
}

// Branch: the mouseover listener — clearTimeout runs unguarded.
#[test]
fn branch_mouseover_clears_timer() {
    let mut input = base_input();
    input.fire_mouseover = true;
    let result = init_tabs_popup(&input);
    assert!(result.popup_timer_cleared);
    assert!(!result.popup_timer_scheduled);
    assert!(!result.hide_popup_called);
}

// Branch: the mouseout listener — scheduling happens; with the timer
// NOT fired (modeled) nothing else is observed.
#[test]
fn branch_mouseout_schedules_timer_only() {
    let mut input = base_input();
    input.fire_mouseout = true;
    let result = init_tabs_popup(&input);
    assert!(result.popup_timer_scheduled);
    assert!(!result.mouseout_hover_guard_returned);
    assert!(!result.hide_popup_called);
}

// Branch: the fired timer's hover guard — while the popup matches the
// hover pseudo-class the callback returns early (no hidePopup).
#[test]
fn branch_mouseout_hover_guard_blocks_hide() {
    let mut input = base_input();
    input.fire_mouseout = true;
    input.mouseout_timer_fires = Some(true);
    let result = init_tabs_popup(&input);
    assert!(result.popup_timer_scheduled);
    assert!(result.mouseout_hover_guard_returned);
    assert!(!result.hide_popup_called);
}

// Branch: the fired timer without hover — hidePopup(true) runs.
#[test]
fn branch_mouseout_without_hover_hides() {
    let mut input = base_input();
    input.fire_mouseout = true;
    input.mouseout_timer_fires = Some(false);
    let result = init_tabs_popup(&input);
    assert!(result.popup_timer_scheduled);
    assert!(!result.mouseout_hover_guard_returned);
    assert!(result.hide_popup_called);
}

// Contract: the three modeled event firings are independent — all of
// them at once produces every side-effect group together.
#[test]
fn contract_firings_are_independent() {
    let mut input = base_input();
    input.fire_input = true;
    input.fire_mouseover = true;
    input.fire_mouseout = true;
    input.mouseout_timer_fires = Some(false);
    input.search_value = "BE".to_string();
    let result = init_tabs_popup(&input);
    assert_eq!(result.hidden_items, vec![true, false]);
    assert!(result.popup_timer_cleared);
    assert!(result.popup_timer_scheduled);
    assert!(result.hide_popup_called);
    assert!(!result.mouseout_hover_guard_returned);
}

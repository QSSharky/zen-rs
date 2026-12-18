// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `updateZapList()` —
// `src/zen/boosts/ZenZapOverlayChild.sys.mjs:164` (Q0654 — size 19, ASYNC:
// the B205 host-resolved-seam convention). Pins from probe b270_probe.js
// U1–U7 (Node v24 host-language reimplementation; NOT original-code runs).
// The LAST TWO tests wire the CHAIN witnesses: the Q0647 initialize and the
// Q0650 on_zap_update DONE ports host-wire THIS port into their
// update_zap_list seams (the B269 show_highlight/update_highlight
// precedent — both seams CLOSED by this batch).
use rewritten_rust::zen::boosts::zap_overlay_ops::initialize;
use rewritten_rust::zen::boosts::{on_zap_update, update_zap_list};
use std::cell::RefCell;

fn run_update(
    initialized: bool,
    selectors: Option<Vec<String>>,
    bad: &str,
    log: &RefCell<Vec<String>>,
) {
    update_zap_list(
        initialized,
        || {
            log.borrow_mut().push("getZapSelectors".to_string());
            selectors
        },
        |s| {
            log.borrow_mut().push(format!("qsaCount({s})"));
            if s == bad {
                None
            } else {
                Some(7)
            }
        },
        |entries| log.borrow_mut().push(format!("send:{entries:?}")),
    );
}

#[test]
fn unit_await_before_guard_not_initialized() {
    // U1 (QUIRK): the await seam runs BEFORE the compound guard — even
    // !initialized still calls getZapSelectors (the JS evaluation order),
    // then the guard returns SILENTLY (no send).
    let log = RefCell::new(Vec::<String>::new());
    run_update(false, Some(vec!["div.a".to_string()]), "BAD", &log);
    assert_eq!(
        *log.borrow(),
        vec!["getZapSelectors"],
        "the seam precedes the guard; the guard is silent"
    );
}

#[test]
fn unit_falsy_selectors_guard() {
    // U2: the falsy selectors (None) → the guard return (no map, no send).
    let log = RefCell::new(Vec::<String>::new());
    run_update(true, None, "BAD", &log);
    assert_eq!(
        *log.borrow(),
        vec!["getZapSelectors"],
        "the falsy object returns silently"
    );
}

#[test]
fn unit_entries_map_order() {
    // U3: the happy path — the entries map with the query counts, the
    // order preserved, the send LAST.
    let log = RefCell::new(Vec::<String>::new());
    run_update(
        true,
        Some(vec!["div.a".to_string(), "div.b".to_string()]),
        "BAD",
        &log,
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "getZapSelectors",
            "qsaCount(div.a)",
            "qsaCount(div.b)",
            "send:[(\"div.a\", 7), (\"div.b\", 7)]",
        ],
        "the map order + the send tail"
    );
}

#[test]
fn edge_falsy_selector_no_query() {
    // U4 (QUIRK): the falsy selector ("") → count 0, NO query call.
    let log = RefCell::new(Vec::<String>::new());
    run_update(
        true,
        Some(vec![String::new(), "div.a".to_string()]),
        "BAD",
        &log,
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "getZapSelectors",
            "qsaCount(div.a)",
            "send:[(\"\", 0), (\"div.a\", 7)]",
        ],
        "the falsy selector queries nothing"
    );
}

#[test]
fn edge_throw_catch_continues() {
    // U5 (QUIRK): the throwing selector (the None query result) → count 0
    // (the try/catch), the loop CONTINUES (the catch is per-element).
    let log = RefCell::new(Vec::<String>::new());
    run_update(
        true,
        Some(vec!["BAD".to_string(), "div.a".to_string()]),
        "BAD",
        &log,
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "getZapSelectors",
            "qsaCount(BAD)",
            "qsaCount(div.a)",
            "send:[(\"BAD\", 0), (\"div.a\", 7)]",
        ],
        "the throw stays local, the loop continues"
    );
}

#[test]
fn unit_empty_list_sends_empty() {
    // U6: the EMPTY list → the send with the EMPTY entries (the guard does
    // NOT check the list emptiness — only !selectors).
    let log = RefCell::new(Vec::<String>::new());
    run_update(true, Some(vec![]), "BAD", &log);
    assert_eq!(
        *log.borrow(),
        vec!["getZapSelectors", "send:[]"],
        "the empty list sends empty entries"
    );
}

#[test]
fn unit_initialize_chain_witness() {
    // The Q0647 initialize DONE port host-wires THIS port into its
    // update_zap_list seam: the guard passes (initialized=false) → the
    // delegate + the flag write → the update legs (the seam CLOSED).
    let log = RefCell::new(Vec::<String>::new());
    initialize(
        false,
        |msg| log.borrow_mut().push(format!("warn:{msg}")),
        || log.borrow_mut().push("sc:initialize".to_string()),
        || log.borrow_mut().push("mark_initialized".to_string()),
        || {
            update_zap_list(
                true,
                || {
                    log.borrow_mut().push("getZapSelectors".to_string());
                    Some(vec!["div.a".to_string()])
                },
                |s| {
                    log.borrow_mut().push(format!("qsaCount({s})"));
                    Some(7)
                },
                |entries| log.borrow_mut().push(format!("send:{entries:?}")),
            );
        },
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "sc:initialize",
            "mark_initialized",
            "getZapSelectors",
            "qsaCount(div.a)",
            "send:[(\"div.a\", 7)]",
        ],
        "initialize legs then the update_zap_list legs (the seam closed)"
    );
}

#[test]
fn unit_on_zap_update_chain_witness() {
    // The Q0650 on_zap_update DONE port host-wires THIS port: the update
    // legs FIRST, then the notify (the ZAP_LIST_UPDATE_TOPIC rides inside
    // the port — the seam receives the topic).
    let log = RefCell::new(Vec::<String>::new());
    on_zap_update(
        || {
            update_zap_list(
                true,
                || {
                    log.borrow_mut().push("getZapSelectors".to_string());
                    Some(vec!["div.a".to_string()])
                },
                |s| {
                    log.borrow_mut().push(format!("qsaCount({s})"));
                    Some(3)
                },
                |entries| log.borrow_mut().push(format!("send:{entries:?}")),
            );
        },
        |topic| log.borrow_mut().push(format!("notify({topic})")),
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "getZapSelectors",
            "qsaCount(div.a)",
            "send:[(\"div.a\", 3)]",
            "notify(zap-list-update)",
        ],
        "the update legs then the notify"
    );
}

#[test]
fn purity_1000_calls() {
    // U7: 1000 happy calls — THREE legs each (getZapSelectors + qsaCount +
    // send) — the total effect count.
    let log = RefCell::new(Vec::<String>::new());
    for _ in 0..1000 {
        run_update(true, Some(vec!["s".to_string()]), "BAD", &log);
    }
    assert_eq!(log.borrow().len(), 3000, "3 legs × 1000 calls");
}

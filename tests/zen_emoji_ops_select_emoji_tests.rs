// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// B370 (2026-12-20): backs queue Q0724 selectEmoji — original
// ZenEmojiPicker.mjs:247-264. Ground truth: probe b370_probe.js
// 20/20 (pins E1-E11, W1-W2). The setAllowNone sibling (Q0718)
// is name-only in the doc comments (the B348 self-citation
// discipline); the W1 pin imports its canonical name as the
// delegation witness (the B369 W2 precedent).
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::emoji_ops::{
    select_emoji, set_allow_none, EmojiPanel, SelectEmojiState,
};
use std::cell::RefCell;

/// The captured op/callback log (one entry per seam fire).
type Log = Vec<String>;

/// The data-URI shell of the :249-253 template around the
/// stand-in base64 output (VERBATIM prefix + svg shell).
fn expected_uri(inner: &str) -> String {
    format!(
        "data:image/svg+xml;base64,<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 32 32\"><text y=\"28\" font-size=\"28\" x=\"0\">{inner}</text></svg>"
    )
}

fn run(
    emoji: Option<&str>,
    emoji_as_svg: bool,
    close_on_select: bool,
    with_select: bool,
    with_resolve: bool,
) -> (SelectEmojiState, Log, usize) {
    let log: RefCell<Log> = RefCell::new(Vec::new());
    let seam_calls = RefCell::new(0usize);
    let sel = |e: Option<&str>| log.borrow_mut().push(format!("sel={e:?}"));
    let res = |e: Option<&str>| log.borrow_mut().push(format!("res={e:?}"));
    let sel_opt: Option<&dyn Fn(Option<&str>)> = if with_select { Some(&sel) } else { None };
    let res_opt: Option<&dyn Fn(Option<&str>)> = if with_resolve { Some(&res) } else { None };
    let state = select_emoji(
        emoji,
        emoji_as_svg,
        close_on_select,
        &EmojiPanel,
        |s| {
            *seam_calls.borrow_mut() += 1;
            format!("B64<{s}>")
        },
        |_panel, attr| log.borrow_mut().push(format!("rm={attr}")),
        |_panel, attr, value| log.borrow_mut().push(format!("set={attr}/{value}")),
        sel_opt,
        res_opt,
        |_panel| log.borrow_mut().push("hide".to_string()),
    );
    let log_out = log.borrow().clone();
    let seam_out = *seam_calls.borrow();
    (state, log_out, seam_out)
}

#[test]
fn behavioral_null_input() {
    // E1 — the null input (the host none-option call site):
    // falsy -> the SET path (:255 Boolean(null)=false -> :147),
    // the state {true, None} (:256-257), onSelect(None) (:258),
    // resolve(None) (:262), hidePopup (:263).
    let (state, log, seam) = run(None, false, true, true, true);
    assert_eq!(state.has_selection, true);
    assert_eq!(state.last_selected_emoji, None);
    assert_eq!(seam, 0);
    assert_eq!(
        log,
        vec![
            "set=hide-none-option/true".to_string(),
            "sel=None".to_string(),
            "res=None".to_string(),
            "hide".to_string(),
        ]
    );
}

#[test]
fn edge_empty_string_falsy() {
    // E2 — the empty-string input: falsy TOO (the JS truthiness
    // collapse — the port's Option/empty rule); :257 stores ""
    // (the state keeps the empty string, NOT None).
    let (state, log, _seam) = run(Some(""), false, true, true, true);
    assert_eq!(state.last_selected_emoji, Some(String::new()));
    assert_eq!(log[0], "set=hide-none-option/true");
    assert_eq!(log[1], "sel=Some(\"\")");
}

#[test]
fn behavioral_no_svg_branch() {
    // E3 — emojiAsSVG=false: NO conversion (the guard's FIRST
    // leg — the seam NEVER fires) + the truthy REMOVE path
    // (:255 -> :144) + resolve("x") (:262).
    let (state, log, seam) = run(Some("x"), false, true, true, true);
    assert_eq!(seam, 0);
    assert_eq!(state.last_selected_emoji, Some("x".to_string()));
    assert_eq!(
        log,
        vec![
            "rm=hide-none-option".to_string(),
            "sel=Some(\"x\")".to_string(),
            "res=Some(\"x\")".to_string(),
            "hide".to_string(),
        ]
    );
}

#[test]
fn behavioral_svg_converted() {
    // E4 — the SVG conversion (:248-254 — the guard passes; the
    // seam fires ONCE; the data URI = the VERBATIM prefix +
    // shell around the seam output) + the truthy REMOVE path +
    // the RESOLVED value rides the state and resolve (:257/:262).
    let (state, log, seam) = run(Some("x"), true, true, true, true);
    let uri = expected_uri("B64<x>");
    assert_eq!(seam, 1);
    assert_eq!(state.last_selected_emoji, Some(uri.clone()));
    assert_eq!(log[0], "rm=hide-none-option");
    assert_eq!(log[2], format!("res=Some({uri:?})"));
}

#[test]
fn behavioral_chrome_guard() {
    // E5 — the chrome:// guard (:248 — VERBATIM startsWith): NO
    // conversion (the seam NEVER fires — the chrome-URL call-
    // site path always lands here) + the truthy REMOVE path.
    let (state, log, seam) = run(Some("chrome://y"), true, true, true, true);
    assert_eq!(seam, 0);
    assert_eq!(state.last_selected_emoji, Some("chrome://y".to_string()));
    assert_eq!(log[0], "rm=hide-none-option");
    assert_eq!(log[2], "res=Some(\"chrome://y\")");
}

#[test]
fn edge_svg_null() {
    // E6 — emojiAsSVG=true + null: the guard's TRUTHY leg fails
    // (SHORT-CIRCUIT — the seam never runs) -> the falsy SET
    // path + the state {true, None}.
    let (state, log, seam) = run(None, true, true, true, true);
    assert_eq!(seam, 0);
    assert_eq!(state.last_selected_emoji, None);
    assert_eq!(log[0], "set=hide-none-option/true");
}

#[test]
fn behavioral_early_return() {
    // E7 — closeOnSelect=false: the EARLY return (:259-261 —
    // onSelect FIRES (:258), resolve does NOT (:262 skipped),
    // hidePopup does NOT (:263 skipped); the state is STILL
    // returned).
    let (state, log, _seam) = run(Some("x"), false, false, true, true);
    assert_eq!(state.has_selection, true);
    assert_eq!(state.last_selected_emoji, Some("x".to_string()));
    assert_eq!(
        log,
        vec![
            "rm=hide-none-option".to_string(),
            "sel=Some(\"x\")".to_string()
        ]
    );
}

#[test]
fn behavioral_leg_order() {
    // E8 — the leg ORDER: setAllowNone-attr -> onSelect ->
    // resolve -> hidePopup (:255 -> :258 -> :262 -> :263 — the
    // log order).
    let (_state, log, _seam) = run(Some("x"), false, true, true, true);
    assert_eq!(log[0], "rm=hide-none-option");
    assert_eq!(log[1], "sel=Some(\"x\")");
    assert_eq!(log[2], "res=Some(\"x\")");
    assert_eq!(log[3], "hide");
    assert_eq!(log.len(), 4);
}

#[test]
fn behavioral_internal_delegation() {
    // E9 — the INTERNAL delegation witness (:255 — the select
    // path drives the SAME attribute seams with the SAME
    // VERBATIM literals: truthy -> remove «hide-none-option»;
    // falsy -> set «hide-none-option»/«true»).
    let (_truthy, log_t, _s1) = run(Some("x"), false, true, false, false);
    let (_falsy, log_f, _s2) = run(None, false, true, false, false);
    assert_eq!(
        log_t,
        vec!["rm=hide-none-option".to_string(), "hide".to_string()]
    );
    assert_eq!(
        log_f,
        vec!["set=hide-none-option/true".to_string(), "hide".to_string()]
    );
}

#[test]
fn purity_deterministic() {
    // E10 — purity: identical inputs, identical state+payloads
    // (x2 — the seam stand-in is deterministic).
    let run_once = || run(Some("x"), true, true, true, true);
    assert_eq!(run_once(), run_once());
}

#[test]
fn behavioral_optional_absent() {
    // E11 — the optional seams ABSENT (on_select=None +
    // promise_resolve=None): NOTHING fires for them (:258/:262
    // ?.); the attr leg + hidePopup still do.
    let (_state, log, _seam) = run(Some("x"), false, true, false, false);
    assert_eq!(
        log,
        vec!["rm=hide-none-option".to_string(), "hide".to_string()]
    );
}

#[test]
fn purity_family() {
    // W1 — family purity: the whole family x2 identical (deep
    // equal — the select payload + the STANDALONE set_allow_none
    // log; the sibling canonical name is imported as the
    // witness — the B369 W2 precedent).
    let run_once = || {
        let select = run(Some("x"), true, true, true, true);
        let set_log: RefCell<Log> = RefCell::new(Vec::new());
        set_allow_none(
            false,
            &EmojiPanel,
            |_panel, _attr| {},
            |_panel, attr, value| set_log.borrow_mut().push(format!("{attr}/{value}")),
        );
        let set_out = set_log.borrow().clone();
        (select, set_out)
    };
    assert_eq!(run_once(), run_once());
}

#[test]
fn behavioral_delegation_faithfulness() {
    // W2 — the delegation faithfulness: the E4 resolved data URI
    // equals the STANDALONE template composition over the same
    // stand-in output (:249-253 — the chain is faithful).
    let (state, _log, _seam) = run(Some("x"), true, true, true, true);
    let stand_alone = expected_uri("B64<x>");
    assert_eq!(state.last_selected_emoji, Some(stand_alone));
}

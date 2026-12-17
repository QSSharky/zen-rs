// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `insertCode(code)` —
// `src/zen/boosts/ZenBoostsEditor.mjs:299` (Q0459 — size 10):
// `if (!code) { code = ""; } const cm =
// this.editorWindow._editor.codeMirror; const cursor = cm.getCursor();
// cm.replaceRange(code, cursor); cm.focus();` — the FALSY
// normalization + the THREE-leg order. Citation: ZenBoostsEditor.
// mjs:299 — the queue row Q0459 (own line, exact, no range). Pins
// from probe b209_probe.js P4 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::insert_code;
use std::cell::RefCell;

/// The IN-TEST reference — an independent falsy-normalization model.
fn ref_insert(code: Option<&str>, order: &mut Vec<&'static str>) -> String {
    // JS: if (!code) { code = ""; }
    let effective = match code {
        Some(c) if !c.is_empty() => c,
        _ => "",
    };
    // JS: const cursor = cm.getCursor(); cm.replaceRange(...); cm.focus();
    order.push("cursor");
    order.push("replace");
    order.push("focus");
    effective.to_string()
}

#[test]
fn unit_order_cursor_replace_focus() {
    // P4 order witness: getCursor FIRST, replaceRange SECOND,
    // focus THIRD (the JS statement sequence).
    let order = RefCell::new(Vec::new());
    insert_code(
        Some("x"),
        || {
            order.borrow_mut().push("cursor");
            1
        },
        |_, _| order.borrow_mut().push("replace"),
        || order.borrow_mut().push("focus"),
    );
    assert_eq!(*order.borrow(), vec!["cursor", "replace", "focus"]);
}

#[test]
fn unit_null_normalizes_empty() {
    // P4 falsy quirk: the NULL code (undefined) becomes "" BEFORE
    // replaceRange (the witness: the seam receives "").
    let code = RefCell::new(String::from("unset"));
    insert_code(None, || 1, |c, _| *code.borrow_mut() = c.to_string(), || ());
    assert_eq!(*code.borrow(), "");
}

#[test]
fn unit_empty_stays_empty() {
    // P4: the EMPTY code — falsy — normalized to "" (the same
    // value; no observable change).
    let code = RefCell::new(String::from("unset"));
    insert_code(
        Some(""),
        || 1,
        |c, _| *code.borrow_mut() = c.to_string(),
        || (),
    );
    assert_eq!(*code.borrow(), "");
}

#[test]
fn unit_nonempty_verbatim_no_trim() {
    // P4 contrast with the code-visual TRIM: the non-empty code
    // passes VERBATIM (NO trimming here — "  x  " stays "  x  ").
    let code = RefCell::new(String::new());
    insert_code(
        Some("  x  "),
        || 1,
        |c, _| *code.borrow_mut() = c.to_string(),
        || (),
    );
    assert_eq!(*code.borrow(), "  x  ");
}

#[test]
fn unit_cursor_forwarded_to_replace_range() {
    // The cursor handle flows from getCursor to replaceRange.
    let cursor_seen = std::cell::Cell::new(0);
    insert_code(Some("x"), || 77, |_, cur| cursor_seen.set(cur), || ());
    assert_eq!(cursor_seen.get(), 77);
}

#[test]
fn unit_focus_runs_last_exactly_once() {
    // The focus leg runs AFTER replaceRange (witness: at focus time
    // the replace already landed) and exactly once.
    let replace_done = std::cell::Cell::new(false);
    let focus_at = std::cell::Cell::new(-1);
    let focus_calls = std::cell::Cell::new(0);
    insert_code(
        Some("x"),
        || 1,
        |_, _| replace_done.set(true),
        || {
            focus_calls.set(focus_calls.get() + 1);
            if replace_done.get() {
                focus_at.set(0);
            } else {
                focus_at.set(1);
            }
        },
    );
    assert_eq!(focus_at.get(), 0);
    assert_eq!(focus_calls.get(), 1);
}

#[test]
fn unit_security_long_unicode_code_no_panic() {
    // Security pin: long/unicode code passes verbatim through the
    // three legs (the port performs no parsing).
    let long = "код\n".repeat(5000);
    let seen = RefCell::new(String::new());
    insert_code(
        Some(&long),
        || 1,
        |c, _| *seen.borrow_mut() = c.to_string(),
        || (),
    );
    assert_eq!(*seen.borrow(), long);
}

#[test]
fn family_pair_falsy_normalization_shape() {
    // Family pin: the falsy-normalization family — the B208
    // preview_url port treats the EMPTY path as FALSY (guard trip);
    // this port normalizes the falsy code to "" (the replacement
    // still runs — witness: both ports branch on JS truthiness,
    // preview_url SKIPS the URI leg, insert_code proceeds with "").
    let uri_calls = std::cell::Cell::new(0);
    rewritten_rust::zen::library::preview_url(
        true,
        "",
        |_| true,
        |_| {
            uri_calls.set(uri_calls.get() + 1);
            "u".to_string()
        },
    );
    assert_eq!(uri_calls.get(), 0);
    let code = RefCell::new(String::from("unset"));
    insert_code(None, || 1, |c, _| *code.borrow_mut() = c.to_string(), || ());
    assert_eq!(*code.borrow(), "");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every code shape matches the independent
    // reference — stable answers, no drift (the i%2 spread covers
    // the null AND the non-empty branches).
    for i in 0..1000 {
        let code = if i % 2 == 0 { None } else { Some("z") };
        let mut expect_order = Vec::new();
        let expect = ref_insert(code, &mut expect_order);
        let order = RefCell::new(Vec::new());
        let actual_code = RefCell::new(String::new());
        insert_code(
            code,
            || {
                order.borrow_mut().push("cursor");
                1
            },
            |c, _| {
                order.borrow_mut().push("replace");
                *actual_code.borrow_mut() = c.to_string();
            },
            || order.borrow_mut().push("focus"),
        );
        assert_eq!(*actual_code.borrow(), expect, "case {i}");
        assert_eq!(*order.borrow(), expect_order, "case {i}");
    }
}

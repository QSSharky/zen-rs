// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getSelection()` —
// `src/zen/boosts/ZenSelectorComponent.sys.mjs:577` (Q0599 — size
// 12, SYNC): the falsy guard on the selector string (None AND ""
// both yield the empty list) + the verbatim passthrough. Pins from
// probe b266_probe.js G1–G7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::get_selection;
use std::cell::RefCell;

fn run(path: Option<&str>, log: &RefCell<Vec<String>>) -> Vec<u64> {
    get_selection(
        || {
            log.borrow_mut().push("getPath".to_string());
            path.map(|s| s.to_string())
        },
        |sel| {
            log.borrow_mut().push(format!("query:{sel}"));
            vec![11, 22]
        },
    )
}

#[test]
fn unit_full_chain() {
    // G1: Some("div > span") → the query leg fires with the exact
    // selector; the result flows through.
    let log = RefCell::new(Vec::<String>::new());
    let r = run(Some("div > span"), &log);
    assert_eq!(r, vec![11, 22]);
    assert_eq!(
        *log.borrow(),
        vec!["getPath".to_string(), "query:div > span".to_string()]
    );
}

#[test]
fn unit_guard_none() {
    // G2: None (null/undefined) → the EMPTY list; the query leg
    // does NOT fire (the witness).
    let log = RefCell::new(Vec::<String>::new());
    let r = run(None, &log);
    assert!(r.is_empty());
    assert_eq!(*log.borrow(), vec!["getPath".to_string()]);
}

#[test]
fn unit_guard_empty_string() {
    // G3: "" (the empty string) — ALSO falsy in JS → the empty
    // list; the query leg does NOT fire.
    let log = RefCell::new(Vec::<String>::new());
    let r = run(Some(""), &log);
    assert!(r.is_empty());
    assert_eq!(*log.borrow(), vec!["getPath".to_string()]);
}

#[test]
fn unit_zero_string_truthy() {
    // G4: «0» — a NON-EMPTY string — is TRUTHY in JS: the guard
    // passes and the query leg fires with «0».
    let log = RefCell::new(Vec::<String>::new());
    let r = run(Some("0"), &log);
    assert_eq!(r, vec![11, 22]);
    assert_eq!(log.borrow()[1], "query:0");
}

#[test]
fn unit_passthrough_verbatim() {
    // G5: the surviving selector flows to query_selector_all
    // VERBATIM (the exact string, odd characters included).
    let log = RefCell::new(Vec::<String>::new());
    run(Some("a.b > c#d"), &log);
    assert_eq!(log.borrow()[1], "query:a.b > c#d");
}

#[test]
fn unit_leg_order() {
    // G6: the getPath leg BEFORE the query leg (source order).
    let log = RefCell::new(Vec::<String>::new());
    run(Some("x"), &log);
    assert_eq!(log.borrow()[0], "getPath");
}

#[test]
fn purity_1000_selector_matrix() {
    // G7: the selector matrix ×1000 against the INDEPENDENT
    // reference (the falsy predicate spelled out).
    let paths: [Option<&str>; 7] = [
        None,
        Some(""),
        Some("0"),
        Some("x"),
        Some("div > span"),
        Some("a.b"),
        Some("0"),
    ];
    for i in 0..1000usize {
        let p = paths[i % paths.len()];
        let log = RefCell::new(Vec::<String>::new());
        let r = run(p, &log);
        let want_guard = p.is_none_or(str::is_empty);
        assert_eq!(
            r,
            if want_guard { vec![] } else { vec![11, 22] },
            "case {i}"
        );
        if want_guard {
            // the guard path: ONLY the getPath leg (no query).
            assert_eq!(log.borrow().len(), 1, "guard log case {i}");
        } else {
            assert_eq!(
                log.borrow()[1],
                format!("query:{}", p.expect("truthy")),
                "log case {i}"
            );
        }
    }
}

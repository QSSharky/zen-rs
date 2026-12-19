// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `isFromLittleWindow(download)` —
// `src/zen/library/ZenLibraryWidget.sys.mjs:45` (Q1460 — size
// 11): the WeakSet memo + the nullish coercion + the two-hop
// optional chain + the memo write. Citation:
// ZenLibraryWidget.sys.mjs:45 — the queue row Q1460 (own line,
// exact, no range). Pins from probe b338_probe.js IF1-IF9 (Node
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::widget::is_from_little_window;
use std::cell::RefCell;

fn run_if(
    download: u64,
    source_browsing_context_id: Option<u64>,
    memo: bool,
    context: Option<u64>,
    window: Option<u64>,
    flag: bool,
    log: &RefCell<Vec<String>>,
) -> bool {
    is_from_little_window(
        download,
        source_browsing_context_id,
        |d| {
            log.borrow_mut().push(format!("has:{d}"));
            memo
        },
        |id| {
            log.borrow_mut().push(format!("get:{id}"));
            context
        },
        |ctx| {
            log.borrow_mut().push(format!("chrome:{ctx}"));
            window
        },
        |win| {
            log.borrow_mut().push(format!("flag:{win}"));
            flag
        },
        |d| {
            log.borrow_mut().push(format!("add:{d}"));
        },
    )
}

/// The IN-TEST reference — an independent memo-then-chain model.
fn ref_if(memo: bool, context: Option<u64>, window: Option<u64>, flag: bool) -> (bool, bool) {
    // (result, memo-written)
    if memo {
        return (true, false);
    }
    let little = context.is_some() && window.is_some() && flag;
    (little, little)
}

#[test]
fn unit_memo_hit() {
    // IF1: the WeakSet hit -> true WITHOUT consulting the context
    // and WITHOUT re-adding.
    let log = RefCell::new(Vec::<String>::new());
    let res = run_if(9, Some(7), true, None, None, false, &log);
    assert!(res);
    assert_eq!(*log.borrow(), vec!["has:9"]);
}

#[test]
fn unit_nullish_coercion() {
    // IF2/IF3/IF4: the `?? 0` coercion — an absent source and the
    // 0 handle BOTH reach get(0) (0 is NOT nullish — it STAYS 0);
    // a real id passes through.
    let log = RefCell::new(Vec::<String>::new());
    run_if(9, None, false, None, None, false, &log);
    assert_eq!(log.borrow()[1], "get:0", "absent source -> 0");

    let log2 = RefCell::new(Vec::<String>::new());
    run_if(9, Some(0), false, None, None, false, &log2);
    assert_eq!(log2.borrow()[1], "get:0", "zero stays zero");

    let log3 = RefCell::new(Vec::<String>::new());
    run_if(9, Some(7), false, None, None, false, &log3);
    assert_eq!(log3.borrow()[1], "get:7", "real id passes");
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the memo/chain domain.
    let cases = [
        (true, None, None, false),
        (true, Some(30), Some(40), true),
        (false, None, None, false),
        (false, Some(30), None, false),
        (false, Some(30), Some(40), false),
        (false, Some(30), Some(40), true),
    ];
    for (memo, context, window, flag) in cases {
        let (expected_res, expected_add) = ref_if(memo, context, window, flag);
        let log = RefCell::new(Vec::<String>::new());
        let res = run_if(9, Some(3), memo, context, window, flag, &log);
        assert_eq!(
            res,
            expected_res,
            "case {:?}",
            (memo, context, window, flag)
        );
        assert_eq!(log.borrow().contains(&"add:9".to_string()), expected_add);
    }
}

#[test]
fn edge_chain_shortcircuit() {
    // IF5/IF6/IF7: each hop's absence short-circuits to false
    // WITHOUT the downstream seam — the port-side optional chain.
    let log5 = RefCell::new(Vec::<String>::new());
    let res5 = run_if(9, Some(3), false, None, None, true, &log5);
    assert!(!res5);
    assert_eq!(*log5.borrow(), vec!["has:9", "get:3"], "no chrome/flag/add");

    let log6 = RefCell::new(Vec::<String>::new());
    let res6 = run_if(9, Some(3), false, Some(30), None, true, &log6);
    assert!(!res6);
    assert_eq!(
        *log6.borrow(),
        vec!["has:9", "get:3", "chrome:30"],
        "no flag/add"
    );

    let log7 = RefCell::new(Vec::<String>::new());
    let res7 = run_if(9, Some(3), false, Some(30), Some(40), false, &log7);
    assert!(!res7);
    assert_eq!(
        *log7.borrow(),
        vec!["has:9", "get:3", "chrome:30", "flag:40"],
        "no add"
    );
}

#[test]
fn edge_memo_write() {
    // IF8: the full miss-path with a true flag -> the memo write
    // (add EXACTLY ONCE, with the download) BEFORE the true return.
    let log = RefCell::new(Vec::<String>::new());
    let res = run_if(9, Some(3), false, Some(30), Some(40), true, &log);
    assert!(res);
    assert_eq!(
        *log.borrow(),
        vec!["has:9", "get:3", "chrome:30", "flag:40", "add:9"]
    );
}

#[test]
fn edge_memo_hit_no_readd() {
    // IF9 differential: a memo hit on the FULL-true chain does NOT
    // re-add (the WeakSet already holds the download — the add leg
    // belongs to the miss-path only).
    let log = RefCell::new(Vec::<String>::new());
    let res = run_if(9, Some(3), true, Some(30), Some(40), true, &log);
    assert!(res);
    assert_eq!(*log.borrow(), vec!["has:9"], "hit skips everything");
}

#[test]
fn purity_1000_calls() {
    // x1000 on the memo-hit path: identical result; the add leg
    // NEVER fires (the host WeakSet state is untouched).
    let log = RefCell::new(Vec::<String>::new());
    for i in 0..1000 {
        let res = run_if(i, Some(3), true, None, None, false, &log);
        assert!(res);
    }
    let adds = log
        .borrow()
        .iter()
        .filter(|entry| entry.starts_with("add:"))
        .count();
    assert_eq!(adds, 0);
    assert_eq!(log.borrow().len(), 1000, "one has-log per call");
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `isSidebarPotentiallyOpen()` —
// `src/zen/compact-mode/ZenCompactMode.mjs:1016` (Q0999 — size 10): the
// _ignoreNextHover expand leg (READ-ONLY quirk) + the three-attribute
// SHORT-CIRCUIT OR. Citation: ZenCompactMode.mjs:1016 — the queue row
// Q0999 (own line, exact, no range). Pins from probe b339_probe.js
// SP1-SP8 (Node host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::common::NavToolbox;
use rewritten_rust::zen::compact_mode::is_sidebar_potentially_open;
use std::cell::RefCell;

fn toolbox(identity: u64) -> NavToolbox {
    NavToolbox { identity }
}

type Log = RefCell<Vec<String>>;

fn run_sidebar(
    ignore_next_hover: bool,
    user_show: bool,
    has_hover: bool,
    empty_tab: bool,
    log: &Log,
) -> bool {
    is_sidebar_potentially_open(
        toolbox(42),
        ignore_next_hover,
        |tb, value| {
            log.borrow_mut()
                .push(format!("e:{}:{}", tb.identity, value));
        },
        |tb, attr| {
            log.borrow_mut().push(format!("a:{}:{}", tb.identity, attr));
            match attr {
                "zen-user-show" => user_show,
                "zen-has-hover" => has_hover,
                "zen-has-empty-tab" => empty_tab,
                _ => false,
            }
        },
    )
}

/// The IN-TEST reference — an independent expand+short-circuit-OR model.
fn ref_sidebar(
    ignore: bool,
    user_show: bool,
    has_hover: bool,
    empty_tab: bool,
) -> (bool, Vec<String>) {
    let mut log = Vec::new();
    if ignore {
        log.push("e:42:false".to_string());
    }
    log.push("a:42:zen-user-show".to_string());
    if user_show {
        return (true, log);
    }
    log.push("a:42:zen-has-hover".to_string());
    if has_hover {
        return (true, log);
    }
    log.push("a:42:zen-has-empty-tab".to_string());
    (empty_tab, log)
}

#[test]
fn unit_main_behavior() {
    // SP5: only the empty-tab attribute true — ALL THREE reads run,
    // the answer is true.
    let log = Log::new(Vec::new());
    assert!(run_sidebar(false, false, false, true, &log));
    assert_eq!(
        *log.borrow(),
        vec![
            "a:42:zen-user-show",
            "a:42:zen-has-hover",
            "a:42:zen-has-empty-tab"
        ]
    );
}

#[test]
fn unit_all_attributes_false() {
    // SP6: every attribute false — three reads, the answer false.
    let log = Log::new(Vec::new());
    assert!(!run_sidebar(false, false, false, false, &log));
    assert_eq!(log.borrow().len(), 3);
}

#[test]
fn edge_short_circuit_user_show() {
    // SP3: the FIRST attribute true — the remaining reads NEVER run (the
    // || short-circuit).
    let log = Log::new(Vec::new());
    assert!(run_sidebar(false, true, true, true, &log));
    assert_eq!(*log.borrow(), vec!["a:42:zen-user-show"]);
}

#[test]
fn edge_short_circuit_has_hover() {
    // SP4: user-show false + has-hover true — TWO reads; the empty-tab
    // read never runs.
    let log = Log::new(Vec::new());
    assert!(run_sidebar(false, false, true, true, &log));
    assert_eq!(
        *log.borrow(),
        vec!["a:42:zen-user-show", "a:42:zen-has-hover"]
    );
}

#[test]
fn edge_ignore_next_hover() {
    // SP2/SP7: the flag true — the expand leg runs FIRST (before any
    // attribute read); with user-show true the whole answer is one
    // expand + one read.
    let log = Log::new(Vec::new());
    assert!(run_sidebar(true, true, false, false, &log));
    assert_eq!(*log.borrow(), vec!["e:42:false", "a:42:zen-user-show"]);
    // The flag-true + all-false path: expand first, then all reads.
    let log2 = Log::new(Vec::new());
    assert!(!run_sidebar(true, false, false, false, &log2));
    assert_eq!(log2.borrow()[0], "e:42:false");
    assert_eq!(log2.borrow().len(), 4);
}

#[test]
fn behavioral_domain_reference() {
    // The reference model vs the port across the full 2^4 domain.
    for ignore in [false, true] {
        for user_show in [false, true] {
            for has_hover in [false, true] {
                for empty_tab in [false, true] {
                    let (expected_res, expected_log) =
                        ref_sidebar(ignore, user_show, has_hover, empty_tab);
                    let log = Log::new(Vec::new());
                    let res = run_sidebar(ignore, user_show, has_hover, empty_tab, &log);
                    assert_eq!(
                        res,
                        expected_res,
                        "domain {:?}",
                        (ignore, user_show, has_hover, empty_tab)
                    );
                    assert_eq!(
                        *log.borrow(),
                        expected_log,
                        "log {:?}",
                        (ignore, user_show, has_hover, empty_tab)
                    );
                }
            }
        }
    }
}

#[test]
fn purity_1000_calls() {
    // SP8: x1000 — the flag is NEVER reset by the member (the read-only
    // quirk): every call runs the expand leg + the first read again.
    let log = Log::new(Vec::new());
    for _ in 0..1000 {
        assert!(run_sidebar(true, true, false, false, &log));
    }
    let entries = log.borrow();
    assert_eq!(entries.iter().filter(|e| *e == "e:42:false").count(), 1000);
    assert_eq!(
        entries
            .iter()
            .filter(|e| *e == "a:42:zen-user-show")
            .count(),
        1000
    );
    assert_eq!(entries.len(), 2000);
}

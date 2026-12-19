// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_clearAllHoverStates()` —
// `src/zen/compact-mode/ZenCompactMode.mjs:1000` (Q0998 — size 15): the
// stop-tracking leg FIRST + the hoverable-list walk (falsy-target skip,
// matches(":hover") skip, zen-has-hover gate, expand+flash). Citation:
// ZenCompactMode.mjs:1000 — the queue row Q0998 (own line, exact, no
// range). Pins from probe b339_probe.js CH1-CH9 (Node host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::compact_mode::clear_all_hover_states;
use std::cell::RefCell;

type Log = RefCell<Vec<String>>;

#[allow(clippy::too_many_arguments)]
fn run_clear(entries: &[(u64, String)], log: &Log, matches_result: bool, attr_result: bool) {
    clear_all_hover_states(
        || log.borrow_mut().push("stop".to_string()),
        entries,
        |handle, selector| {
            log.borrow_mut().push(format!("m:{}:{}", handle, selector));
            matches_result
        },
        |handle, attr| {
            log.borrow_mut().push(format!("a:{}:{}", handle, attr));
            attr_result
        },
        |handle, value| {
            log.borrow_mut().push(format!("e:{}:{}", handle, value));
        },
        |id| log.borrow_mut().push(format!("f:{}", id)),
    );
}

/// The IN-TEST reference — an independent stop+walk model. The entry is
/// (handle, id, matches, attr); handle 0 = the falsy target (the house
/// convention for the JS `target &&` truthiness).
fn ref_clear(entries: &[(u64, String, bool, bool)]) -> Vec<String> {
    let mut log = vec!["stop".to_string()];
    for (handle, id, matches, attr) in entries {
        if *handle == 0 {
            continue;
        }
        log.push(format!("m:{}::hover", handle));
        if *matches {
            continue;
        }
        log.push(format!("a:{}:zen-has-hover", handle));
        if !*attr {
            continue;
        }
        log.push(format!("e:{}:false", handle));
        log.push(format!("f:has-hover{}", id));
    }
    log
}

#[test]
fn unit_main_behavior() {
    // CH5: the full pass — a non-hovered element carrying the attribute
    // gets the expand write + the flash clear.
    let log = Log::new(Vec::new());
    run_clear(&[(7, "urlbar".to_string())], &log, false, true);
    assert_eq!(
        *log.borrow(),
        vec![
            "stop",
            "m:7::hover",
            "a:7:zen-has-hover",
            "e:7:false",
            "f:has-hoverurlbar"
        ]
    );
}

#[test]
fn unit_empty_list() {
    // CH1: the empty list — the stop leg STILL runs (it is FIRST and
    // unconditional); no element seams fire.
    let log = Log::new(Vec::new());
    run_clear(&[], &log, false, false);
    assert_eq!(*log.borrow(), vec!["stop"]);
}

#[test]
fn edge_falsy_target() {
    // CH2: the falsy target (handle 0) — the entry skips WITHOUT any
    // seam beyond the stop leg.
    let log = Log::new(Vec::new());
    run_clear(&[(0, "x".to_string())], &log, false, true);
    assert_eq!(*log.borrow(), vec!["stop"]);
}

#[test]
fn edge_hovered_skipped() {
    // CH3: matches(":hover") true — the attr gate is NEVER reached (the
    // &&-chain short-circuit).
    let log = Log::new(Vec::new());
    run_clear(&[(5, "tab".to_string())], &log, true, true);
    assert_eq!(*log.borrow(), vec!["stop", "m:5::hover"]);
}

#[test]
fn edge_missing_attribute() {
    // CH4: the attribute missing — no expand, no flash.
    let log = Log::new(Vec::new());
    run_clear(&[(6, "tab".to_string())], &log, false, false);
    assert_eq!(
        *log.borrow(),
        vec!["stop", "m:6::hover", "a:6:zen-has-hover"]
    );
}

#[test]
fn behavioral_domain_reference() {
    // CH7: the mixed list — only the qualified entries process, IN
    // ORDER, each exactly once; the reference model matches.
    let entries = [
        (0u64, "skip".to_string(), false, true),
        (1, "match".to_string(), true, true),
        (2, "noattr".to_string(), false, false),
        (3, "pass".to_string(), false, true),
        (4, "pass2".to_string(), false, true),
    ];
    let expected = ref_clear(&entries);
    let port_entries: Vec<(u64, String)> = entries
        .iter()
        .map(|(h, id, _, _)| (*h, id.clone()))
        .collect();
    let log = Log::new(Vec::new());
    // The mixed list needs per-entry results — the run_clear helper is
    // uniform, so the mixed case drives the seams directly here.
    clear_all_hover_states(
        || log.borrow_mut().push("stop".to_string()),
        &port_entries,
        |handle, _| {
            log.borrow_mut().push(format!("m:{}::hover", handle));
            entries[handle as usize].2
        },
        |handle, attr| {
            log.borrow_mut().push(format!("a:{}:{}", handle, attr));
            entries[handle as usize].3
        },
        |handle, value| {
            log.borrow_mut().push(format!("e:{}:{}", handle, value));
        },
        |id| log.borrow_mut().push(format!("f:{}", id)),
    );
    assert_eq!(*log.borrow(), expected);
}

#[test]
fn unit_leg_order() {
    // CH6: the stop leg lands FIRST even with a non-empty list.
    let log = Log::new(Vec::new());
    run_clear(&[(7, "urlbar".to_string())], &log, false, true);
    let entries = log.borrow();
    assert_eq!(entries[0], "stop");
    assert_eq!(entries.len(), 5);
}

#[test]
fn edge_literals_verbatim() {
    // CH8: the seams receive the EXACT port-owned literals — ":hover"
    // (the CSS selector) and "zen-has-hover" (the attribute).
    let log = Log::new(Vec::new());
    run_clear(&[(8, "t".to_string())], &log, false, true);
    let entries = log.borrow();
    assert!(entries.contains(&"m:8::hover".to_string()));
    assert!(entries.contains(&"a:8:zen-has-hover".to_string()));
}

#[test]
fn purity_1000_calls() {
    // CH9: x1000 on the full pass — 5 entries per call, identical.
    let log = Log::new(Vec::new());
    for _ in 0..1000 {
        run_clear(&[(9, "t".to_string())], &log, false, true);
    }
    assert_eq!(log.borrow().len(), 5000);
}

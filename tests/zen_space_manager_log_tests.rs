// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `log(...args)` —
// `src/zen/spaces/ZenSpaceManager.mjs:219` (Q2635): the canDebug-
// guarded debug logger with the VERBATIM "[gZenWorkspaces]:"
// prefix. Canonical-path import: the flat re-export is
// deliberately withheld (common-module `log` collision — see
// `src/zen/spaces/mod.rs`). Pins from probe b122_probe.js P2
// (Node v24 host-language reimplementation with recording harness;
// NOT original-code runs).
use rewritten_rust::zen::spaces::manager_getters::log;

fn reference_log(can_debug: bool, args: &[&str], out: &mut Vec<String>) {
    // Independent test reference (ZenSpaceManager.mjs:220-223):
    // the guard + prefix + spread, assembled with collect instead
    // of the port's extend.
    if can_debug {
        let head = vec!["[gZenWorkspaces]:".to_string()];
        let tail: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        out.extend(head.into_iter().chain(tail));
    }
}

#[test]
fn unit_disabled_silence() {
    // P2a: canDebug false — the console NEVER fires (empty payload).
    let out = std::cell::RefCell::new(Vec::new());
    log(false, &["a", "b"], |payload| {
        out.borrow_mut().extend(payload)
    });
    assert!(out.borrow().is_empty());
}

#[test]
fn unit_enabled_prefix_and_spread() {
    // P2b: canDebug true — prefix + args in order.
    let out = std::cell::RefCell::new(Vec::new());
    log(true, &["a", "b"], |payload| {
        out.borrow_mut().extend(payload)
    });
    assert_eq!(
        *out.borrow(),
        vec![
            "[gZenWorkspaces]:".to_string(),
            "a".to_string(),
            "b".to_string()
        ]
    );
}

#[test]
fn unit_empty_args_prefix_only() {
    // P2c: no args — the prefix ALONE fires (the spread of nothing).
    let out = std::cell::RefCell::new(Vec::new());
    log(true, &[], |payload| out.borrow_mut().extend(payload));
    assert_eq!(*out.borrow(), vec!["[gZenWorkspaces]:".to_string()]);
}

#[test]
fn unit_prefix_verbatim_trailing_colon() {
    // P2d: the prefix is the VERBATIM "[gZenWorkspaces]:" —
    // brackets, colon, NO trailing space (the value witness).
    let out = std::cell::RefCell::new(Vec::new());
    log(true, &[], |payload| out.borrow_mut().extend(payload));
    assert_eq!(out.borrow()[0], "[gZenWorkspaces]:");
    assert!(out.borrow()[0].ends_with(':'));
    assert!(!out.borrow()[0].ends_with(' '));
}

#[test]
fn unit_spread_order_preserved() {
    // P2e: `...args` — the argument order survives the spread
    // (multi-arg witness).
    let out = std::cell::RefCell::new(Vec::new());
    log(true, &["x", "y", "z"], |payload| {
        out.borrow_mut().extend(payload)
    });
    let payload = out.borrow();
    assert_eq!(
        &payload[1..],
        &["x".to_string(), "y".to_string(), "z".to_string()]
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The port and the reference agree across the probed domain.
    for can_debug in [false, true] {
        for args in [vec![], vec!["a"], vec!["a", "b", "c"]] {
            let mut port_out = Vec::new();
            log(can_debug, &args, |payload| port_out.extend(payload));
            let mut ref_out = Vec::new();
            reference_log(can_debug, &args, &mut ref_out);
            assert_eq!(port_out, ref_out, "can_debug={can_debug} args={args:?}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated calls — the identical payload each time (the
    // logger is stateless; the guard is total).
    for i in 0..1000 {
        let out = std::cell::RefCell::new(Vec::new());
        log(i % 2 == 0, &["p"], |payload| {
            out.borrow_mut().extend(payload)
        });
        if i % 2 == 0 {
            assert_eq!(out.borrow().len(), 2);
        } else {
            assert!(out.borrow().is_empty());
        }
    }
}

#[test]
fn security_no_surface() {
    // The domain is bool + &[&str] + seam: hostile arg payloads are
    // inert data (stringified, never interpreted); the guard cannot
    // be bypassed by the seam (the port decides WHEN to fire).
    let out = std::cell::RefCell::new(Vec::new());
    log(
        true,
        &["<script>alert(1)</script>", "rm -rf /"],
        |payload| out.borrow_mut().extend(payload),
    );
    assert_eq!(out.borrow()[1], "<script>alert(1)</script>");
    assert_eq!(out.borrow()[2], "rm -rf /");
}

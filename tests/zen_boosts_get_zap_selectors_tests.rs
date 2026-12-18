// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `getZapSelectors()` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:206` (Q0669 — size
// 8): the selectors fetch — the `if (!domain) { return null; }`
// FALSY guard (None / «» → the null return, ZERO query legs — the
// B238 truthiness family); the valid path returns the sendQuery
// result — the JSDoc-documented Promise (:203-204) rides as the
// OPAQUE u64 handle carrier; the message name + the domain ride
// VERBATIM. Pins from probe b301_probe.js U3a-U3f (17/17; Node v24
// host-language reimplementation with deterministic mocks). The
// `#hostWithoutPort` read is HOST-SIDE — the domain rides the
// argument.

use std::cell::RefCell;

use rewritten_rust::zen::boosts::get_zap_selectors;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронный шов — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the send_query seam logs (name + the PLAIN
/// domain string — the payload-object differential) and returns the
/// fixed opaque handle.
fn run_mocked(log: &RefCell<Vec<String>>, domain: Option<&str>, handle: u64) -> Option<u64> {
    get_zap_selectors(domain, |name, d| {
        log.borrow_mut().push(format!("q:{name}:{d}"));
        handle
    })
}

// T1 (U3a) — the valid domain → the query leg + the sendQuery
// result (handle 42) rides out.
#[test]
fn unit_valid_domain_query_and_handle() {
    let log = new_leg_log();
    let ret = run_mocked(&log, Some("example.com"), 42);
    assert_eq!(ret, Some(42));
    assert_legs(&log, &["q:ZenBoost:GetZapSelectors:example.com"]);
}

// T2 (U3b) — the domain None → the null return, ZERO query legs
// (the falsy guard).
#[test]
fn behavioral_domain_none_null_zero_legs() {
    let log = new_leg_log();
    let ret = run_mocked(&log, None, 42);
    assert_eq!(ret, None);
    assert_legs(&log, &[]);
}

// T3 (U3c) — the domain «» → falsy → the null return, ZERO legs.
#[test]
fn edge_domain_empty_null_zero_legs() {
    let log = new_leg_log();
    let ret = run_mocked(&log, Some(""), 42);
    assert_eq!(ret, None);
    assert_legs(&log, &[]);
}

// T4 (U3d) — the message name rides VERBATIM
// («ZenBoost:GetZapSelectors»).
#[test]
fn unit_message_name_verbatim() {
    let log = new_leg_log();
    run_mocked(&log, Some("d"), 1);
    assert_legs(&log, &["q:ZenBoost:GetZapSelectors:d"]);
}

// T5 (U3e) — the handle passthrough (any u64 value).
#[test]
fn behavioral_handle_passthrough() {
    let log = new_leg_log();
    let ret = run_mocked(&log, Some("d"), 7);
    assert_eq!(ret, Some(7));
}

// T6 (U3f) — the domain rides VERBATIM (any string, specials
// included).
#[test]
fn behavioral_domain_verbatim() {
    let log = new_leg_log();
    run_mocked(&log, Some("a.b:c"), 1);
    assert_legs(&log, &["q:ZenBoost:GetZapSelectors:a.b:c"]);
}

// T7 — the seam fires EXACTLY ONCE on the valid path.
#[test]
fn behavioral_single_call() {
    let log = new_leg_log();
    run_mocked(&log, Some("d"), 1);
    let legs = log.borrow();
    assert_eq!(legs.len(), 1, "the seam fired more than once");
}

// T8 — the PURITY: the valid/None/«» matrix ×1000 — identical
// results (legs + returns).
#[test]
fn purity_1000_matrix() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        let mut out = Vec::new();
        for domain in [Some("d"), None, Some("")] {
            let ret = run_mocked(&log, domain, 7);
            out.push(format!("{ret:?}"));
        }
        out.push(log.into_inner().join("|"));
        out
    });
    assert_eq!(legs.len(), 4);
    assert_eq!(legs[0], "Some(7)");
    assert_eq!(legs[1], "None");
    assert_eq!(legs[2], "None");
    assert_eq!(legs[3], "q:ZenBoost:GetZapSelectors:d");
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `removeZapSelector(selector, mode = «zap»)` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:355` (Q0680 — size
// 9): the single-selector remove sender — the payload
// `{ action: «remove», selector, domain, mode }` (the FOUR-field
// shape — the probe self-fix: NO selectors field, the mock must
// not fabricate one); the action is a port-side VERBATIM constant;
// the mode default «zap» reuses the ported DEFAULT_ZAP_MODE; the
// selector + the domain ride RAW. Pins from probe b301_probe.js
// U2a-U2e (17/17; Node v24 host-language reimplementation with
// deterministic mocks). The `#hostWithoutPort` read is HOST-SIDE —
// the domain rides the argument.

use std::cell::RefCell;

use rewritten_rust::zen::boosts::{remove_zap_selector, ZapSelectorRemovePayload};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронный шов — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the send_query seam logs (name + the four
/// observed payload fields with explicit markers).
fn run_mocked(
    log: &RefCell<Vec<String>>,
    selector: &str,
    domain: Option<&str>,
    mode: Option<&str>,
) {
    remove_zap_selector(selector, domain, mode, |name, p| {
        let dom = p
            .domain
            .map(str::to_string)
            .unwrap_or_else(|| "undefined".to_string());
        log.borrow_mut().push(format!(
            "q:{name}:{}:{}:{}:{}",
            p.action, p.selector, dom, p.mode
        ));
    });
}

// T1 (U2a) — the FULL payload: action «remove» + selector + domain +
// mode; NO return.
#[test]
fn unit_full_payload() {
    let log = new_leg_log();
    run_mocked(&log, "sel-1", Some("example.com"), Some("focus"));
    assert_legs(
        &log,
        &["q:ZenBoost:ZapSelector:remove:sel-1:example.com:focus"],
    );
}

// T2 (U2b) — the mode None → the «zap» DEFAULT (the JS default
// param — the unwrap_or mirror).
#[test]
fn behavioral_mode_default_zap() {
    let log = new_leg_log();
    run_mocked(&log, "sel-1", Some("d"), None);
    assert_legs(&log, &["q:ZenBoost:ZapSelector:remove:sel-1:d:zap"]);
}

// T3 (U2c) — the selector «» rides RAW.
#[test]
fn edge_empty_selector_rides_raw() {
    let log = new_leg_log();
    run_mocked(&log, "", Some("d"), Some("zap"));
    assert_legs(&log, &["q:ZenBoost:ZapSelector:remove::d:zap"]);
}

// T4 (U2d) — the domain None rides RAW (NO falsy guard — the query
// STILL runs).
#[test]
fn edge_domain_none_rides_raw() {
    let log = new_leg_log();
    run_mocked(&log, "s", None, Some("zap"));
    assert_legs(&log, &["q:ZenBoost:ZapSelector:remove:s:undefined:zap"]);
}

// T5 (U2e) — the selector with special chars rides VERBATIM.
#[test]
fn behavioral_special_chars_verbatim() {
    let log = new_leg_log();
    run_mocked(&log, ".cls:hover", Some("d"), Some("focus"));
    assert_legs(&log, &["q:ZenBoost:ZapSelector:remove:.cls:hover:d:focus"]);
}

// T6 — the payload STRUCT pin: the four observed fields, the
// port-side constant («remove»), PartialEq-exact.
#[test]
fn unit_payload_struct_pin() {
    let log = new_leg_log();
    remove_zap_selector("sel", Some("d"), None, |_name, p| {
        assert_eq!(
            p,
            ZapSelectorRemovePayload {
                action: "remove",
                selector: "sel",
                domain: Some("d"),
                mode: "zap",
            }
        );
        log.borrow_mut().push("called".to_string());
    });
    assert_legs(&log, &["called"]);
}

// T7 — the PURITY: the 2×2×2 selector/mode matrix ×1000 —
// identical legs.
#[test]
fn purity_1000_matrix() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        for selector in ["s", ""] {
            for domain in [Some("d"), None] {
                for mode in [Some("focus"), None] {
                    run_mocked(&log, selector, domain, mode);
                }
            }
        }
        log.into_inner()
    });
    assert_eq!(legs.len(), 8);
    assert_eq!(legs[0], "q:ZenBoost:ZapSelector:remove:s:d:focus");
    assert_eq!(legs[7], "q:ZenBoost:ZapSelector:remove::undefined:zap");
}

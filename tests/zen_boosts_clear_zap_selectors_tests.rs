// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `clearZapSelectors(mode, selectors = null)` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:340` (Q0679 — size
// 10): the wildcard selector-clear sender — the payload
// `{ action: «clear», selector: «*», domain, mode, selectors }` —
// the action + the wildcard selector are port-side VERBATIM
// constants; the domain rides RAW (NO falsy guard — unlike
// get_zap_selectors); the selectors default null → None with `[]`
// DISTINCT. Pins from probe b301_probe.js U1a-U1f (17/17; Node v24
// host-language reimplementation with deterministic mocks). The
// `#hostWithoutPort` read is HOST-SIDE — the domain rides the
// argument. The mock logs the payload with EXPLICIT field markers
// (String()-style — the probe self-fix: the remove-payload has NO
// selectors field, the mock must NOT fabricate it — here every
// port formats its own observed shape).

use std::cell::RefCell;

use rewritten_rust::zen::boosts::{clear_zap_selectors, ZapSelectorClearPayload};

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы ног +
// чистоты (синхронный шов — обычный RefCell, new_leg_log).
#[path = "common/mod.rs"]
mod harness;
use harness::{assert_legs, new_leg_log, purity_x1000};

/// The MOCKED run — the send_query seam logs (name + the five
/// observed payload fields with explicit markers).
fn run_mocked(
    log: &RefCell<Vec<String>>,
    mode: &str,
    selectors: Option<&[&str]>,
    domain: Option<&str>,
) {
    clear_zap_selectors(mode, selectors, domain, |name, p| {
        let dom = p
            .domain
            .map(str::to_string)
            .unwrap_or_else(|| "undefined".to_string());
        let sels = match p.selectors {
            None => "null".to_string(),
            Some(s) => format!("[{}]", s.join(",")),
        };
        log.borrow_mut().push(format!(
            "q:{name}:{}:{}:{}:{}:{}",
            p.action, p.selector, dom, p.mode, sels
        ));
    });
}

// T1 (U1a) — the FULL payload: action «clear» + selector «*» +
// domain + mode + selectors null (the JS default); NO return.
#[test]
fn unit_full_payload_default_selectors() {
    let log = new_leg_log();
    run_mocked(&log, "zap", None, Some("example.com"));
    assert_legs(
        &log,
        &["q:ZenBoost:ZapSelector:clear:*:example.com:zap:null"],
    );
}

// T2 (U1b) — the selectors ARRAY rides VERBATIM.
#[test]
fn behavioral_selectors_array_rides() {
    let log = new_leg_log();
    run_mocked(&log, "focus", Some(&["a", "b"]), Some("d.com"));
    assert_legs(&log, &["q:ZenBoost:ZapSelector:clear:*:d.com:focus:[a,b]"]);
}

// T3 (U1c) — selectors «[]» (EMPTY array) is DISTINCT from null.
#[test]
fn edge_empty_array_distinct_from_null() {
    let log = new_leg_log();
    run_mocked(&log, "zap", Some(&[]), Some("d"));
    assert_legs(&log, &["q:ZenBoost:ZapSelector:clear:*:d:zap:[]"]);
}

// T4 (U1d) — the domain None rides RAW (NO falsy guard — the query
// STILL runs; the marker mirrors the JS undefined read).
#[test]
fn edge_domain_none_rides_raw() {
    let log = new_leg_log();
    run_mocked(&log, "zap", None, None);
    assert_legs(&log, &["q:ZenBoost:ZapSelector:clear:*:undefined:zap:null"]);
}

// T5 (U1e) — the domain «» (empty string) rides RAW.
#[test]
fn edge_domain_empty_rides_raw() {
    let log = new_leg_log();
    run_mocked(&log, "zap", None, Some(""));
    assert_legs(&log, &["q:ZenBoost:ZapSelector:clear:*::zap:null"]);
}

// T6 (U1f) — the mode rides VERBATIM (REQUIRED param — NO default).
#[test]
fn behavioral_mode_rides_verbatim() {
    let log = new_leg_log();
    run_mocked(&log, "focus", None, Some("d"));
    assert_legs(&log, &["q:ZenBoost:ZapSelector:clear:*:d:focus:null"]);
}

// T7 — the payload STRUCT pin: the five observed fields, the
// port-side constants («clear» / «*»), PartialEq-exact.
#[test]
fn unit_payload_struct_pin() {
    let log = new_leg_log();
    clear_zap_selectors("zap", None, Some("d"), |_name, p| {
        assert_eq!(
            p,
            ZapSelectorClearPayload {
                action: "clear",
                selector: "*",
                domain: Some("d"),
                mode: "zap",
                selectors: None,
            }
        );
        log.borrow_mut().push("called".to_string());
    });
    assert_legs(&log, &["called"]);
}

// T8 — the PURITY: the full 2×2×3 matrix ×1000 — identical legs.
#[test]
fn purity_1000_matrix() {
    let legs = purity_x1000(|| {
        let log = new_leg_log();
        for mode in ["zap", "focus"] {
            for selectors in [None, Some(&["x"][..]), Some(&[][..])] {
                for domain in [None, Some("d"), Some("")] {
                    run_mocked(&log, mode, selectors, domain);
                }
            }
        }
        log.into_inner()
    });
    assert_eq!(legs.len(), 18);
    assert_eq!(legs[0], "q:ZenBoost:ZapSelector:clear:*:undefined:zap:null");
    assert_eq!(legs[17], "q:ZenBoost:ZapSelector:clear:*::focus:[]");
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
// Clean-room unit under test: `#isZapModeEnabled(mode)` —
// `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:242` (Q0671 — size
// 6): the state-and-mode check `#currentState === STATES.ZAP &&
// (!mode || #zapMode === mode)` — the && SHORT-CIRCUIT + the
// `!mode` FALSY mirror (None / «») + === CASE-SENSITIVITY + the
// STRICT-boolean return. Pins from probe b300_probe.js U1a-U1j
// (21/21; Node v24 host-language reimplementation with
// deterministic mocks). The state reads (#currentState / #zapMode)
// are HOST-SIDE — the values ride the arguments (the B236
// precedent); STATES.ZAP = «zap» is the port-side VERBATIM constant.

use rewritten_rust::zen::boosts::is_zap_mode_enabled;

// Общий харнесс (tests/common/mod.rs, архи C4): примитивы чистоты.
#[path = "common/mod.rs"]
mod harness;
use harness::purity_x1000;

// T1 (U1a) — the state MATCH + NO mode → true (the && + !mode).
#[test]
fn unit_state_match_no_mode() {
    assert!(is_zap_mode_enabled("zap", "zap", None));
    assert!(is_zap_mode_enabled("zap", "focus", None));
}

// T2 (U1b) — the mode MATCH → true.
#[test]
fn behavioral_mode_match() {
    assert!(is_zap_mode_enabled("zap", "focus", Some("focus")));
    assert!(is_zap_mode_enabled("zap", "zap", Some("zap")));
}

// T3 (U1c) — the mode MISMATCH → false.
#[test]
fn behavioral_mode_mismatch() {
    assert!(!is_zap_mode_enabled("zap", "zap", Some("focus")));
}

// T4 (U1d/U1e) — the state MISMATCH → false (the && short-circuit —
// the mode NEVER compared: even a matching mode stays false).
#[test]
fn behavioral_state_mismatch() {
    assert!(!is_zap_mode_enabled("none", "zap", None));
    assert!(!is_zap_mode_enabled("none", "focus", Some("focus")));
    assert!(!is_zap_mode_enabled("picker", "focus", Some("focus")));
}

// T5 (U1f) — the mode «» FALSY → the unrestricted branch → true
// (the B238 truthiness family — Some(«») mirrors JS "").
#[test]
fn edge_empty_mode_falsy() {
    assert!(is_zap_mode_enabled("zap", "zap", Some("")));
    assert!(is_zap_mode_enabled("zap", "focus", Some("")));
}

// T6 (U1g) — None mode → true REGARDLESS of the zapMode value.
#[test]
fn behavioral_no_mode_any_zap_mode() {
    assert!(is_zap_mode_enabled("zap", "weird-mode", None));
}

// T7 (U1i) — the === CASE-SENSITIVITY (the literal pin: «ZAP»
// state / «zaps» / «ZAPS» never match).
#[test]
fn unit_literal_case_sensitive() {
    assert!(!is_zap_mode_enabled("ZAP", "zap", None));
    assert!(!is_zap_mode_enabled("zaps", "zap", None));
    assert!(!is_zap_mode_enabled("zap", "zap", Some("ZAPS")));
}

// T8 (U1j) — the PURITY: the full 4×2×4 matrix ×1000 — identical
// results (the STRICT-boolean mirror included).
#[test]
fn purity_1000_matrix() {
    let legs = purity_x1000(|| {
        let mut out = Vec::new();
        for state in ["none", "zap", "picker", "ZAP"] {
            for zap_mode in ["zap", "focus"] {
                for mode in [None, Some("zap"), Some("focus"), Some("")] {
                    out.push(is_zap_mode_enabled(state, zap_mode, mode));
                }
            }
        }
        out
    });
    assert_eq!(legs.len(), 32);
    // idx = state*8 + zapMode*4 + mode:
    assert!(!legs[0], "none/zap/None must be false");
    assert!(legs[8], "zap/zap/None must be true");
    assert!(!legs[10], "zap/zap/focus must be false");
    assert!(legs[11], "zap/zap/empty must be true (falsy mirror)");
    assert!(legs[14], "zap/focus/focus must be true");
}

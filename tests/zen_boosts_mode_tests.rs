// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::{mode, ZapOverlay};

fn reference_mode(state: &ZapOverlay) -> String {
    // Independent test reference for `get mode() { return this.#mode; }`
    // (ZenZapOverlayChild.sys.mjs:51-53): the getter mirrors the private
    // field verbatim — re-derived via an owned clone instead of a borrow,
    // a different code shape from the implementation.
    state.mode.clone()
}

#[test]
fn unit_returns_observed_modes() {
    // Observed domain from the original: constructor default "zap" (:19, :31)
    // and the setter value "focus" (:35); doc :27-30 describes exactly
    // these two.
    let zap = ZapOverlay {
        mode: "zap".to_string(),
    };
    assert_eq!(mode(&zap), "zap");
    let focus = ZapOverlay {
        mode: "focus".to_string(),
    };
    assert_eq!(mode(&focus), "focus");
}

#[test]
fn edge_pure_and_repeated_reads() {
    // The getter has no side effects and no state mutation: repeated reads
    // are identical (no consumption, no caching semantics to model).
    let state = ZapOverlay {
        mode: "focus".to_string(),
    };
    let first = mode(&state);
    let second = mode(&state);
    let third = mode(&state);
    assert_eq!(first, second);
    assert_eq!(second, third);
    assert_eq!(state.mode, "focus"); // unchanged by the read
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let modes = ["zap", "focus", "", "unknown", "Zap", "zap\n"];
    for m in modes {
        let state = ZapOverlay {
            mode: m.to_string(),
        };
        assert_eq!(mode(&state), reference_mode(&state), "mismatch for {m:?}");
    }
}

#[test]
fn security_mode_strings_are_plain_data() {
    // Inert payloads (labels, never executed): the getter is a pure field
    // mirror — strings flow out as data only. No DOM, no actor message, no
    // FFI, no command execution, no panic on any input (the carrier type
    // guarantees the field exists — no Option/unwrap path).
    let hostile = ZapOverlay {
        mode: "<script>alert(1)</script>".to_string(),
    };
    assert_eq!(mode(&hostile), "<script>alert(1)</script>");
    let js = ZapOverlay {
        mode: "javascript:alert(1)".to_string(),
    };
    assert_eq!(mode(&js), "javascript:alert(1)");
    let shell = ZapOverlay {
        mode: "; rm -rf /".to_string(),
    };
    assert_eq!(mode(&shell), "; rm -rf /");
    let empty = ZapOverlay {
        mode: String::new(),
    };
    assert_eq!(mode(&empty), "");
}

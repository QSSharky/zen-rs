// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::{handle_select_component_select, ZapOverlay};

fn reference_forward(state: &ZapOverlay, css_selector: &str) -> (String, String) {
    // Independent test reference for `handleSelectComponentSelect(cssSelector)`
    // (ZenZapOverlayChild.sys.mjs:99-101): forwards (cssSelector, this.#mode)
    // to the #handleZap dependency — re-derived via owned clones instead of
    // a closure capture, a different code shape.
    (css_selector.to_string(), state.mode.clone())
}

#[test]
fn unit_forwards_selector_and_mode_in_order() {
    // Observed contract: one select callback → exactly one #handleZap
    // dispatch forwarding (cssSelector, current #mode), in that order.
    let zap = ZapOverlay {
        mode: "zap".to_string(),
    };
    let mut calls = Vec::new();
    handle_select_component_select(&zap, "#my-boost", |path, m| {
        calls.push((path.to_string(), m.to_string()));
    });
    assert_eq!(calls, vec![("#my-boost".to_string(), "zap".to_string())]);
}

#[test]
fn edge_modes_and_empty_selector_and_repeats() {
    // The current mode is read from the carrier: "zap" and "focus" (the
    // observed domain) forward as-is; empty selector passes through;
    // repeated callbacks are independent.
    let zap = ZapOverlay {
        mode: "focus".to_string(),
    };
    let mut calls = Vec::new();
    handle_select_component_select(&zap, "", |path, m| {
        calls.push((path.to_string(), m.to_string()));
    });
    handle_select_component_select(&zap, "#x", |path, m| {
        calls.push((path.to_string(), m.to_string()));
    });
    assert_eq!(
        calls,
        vec![
            (String::new(), "focus".to_string()),
            ("#x".to_string(), "focus".to_string()),
        ]
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let states = ["zap", "focus", "", "unknown"];
    let long = "x".repeat(100);
    let selectors = ["#a", "", ".b .c", "селектор", long.as_str()];
    for sm in states {
        let zap = ZapOverlay {
            mode: sm.to_string(),
        };
        for sel in selectors {
            let mut captured: Option<(String, String)> = None;
            handle_select_component_select(&zap, sel, |path, m| {
                captured = Some((path.to_string(), m.to_string()));
            });
            let (ref_path, ref_mode) = reference_forward(&zap, sel);
            let captured = captured.map_or_else(|| (String::new(), String::new()), |c| c);
            assert_eq!(
                captured,
                (ref_path.clone(), ref_mode.clone()),
                "mismatch for ({sm:?}, {sel:?})"
            );
            // Carrier untouched by the callback.
            assert_eq!(zap.mode, sm);
        }
    }
}

#[test]
fn security_selector_and_mode_are_plain_data() {
    // Inert payloads (labels, never executed): selector and mode flow out
    // as plain data into the injected #handleZap stand-in. The unit performs
    // no querySelectorAll, no DOM, no prefs read, no FFI, no command
    // execution, no panic — the dissolve body is a separate complex position,
    // not fabricated here.
    let zap = ZapOverlay {
        mode: "<script>alert(1)</script>".to_string(),
    };
    let mut calls = Vec::new();
    handle_select_component_select(&zap, "javascript:alert(1)", |p, m| {
        calls.push((p.to_string(), m.to_string()));
    });
    handle_select_component_select(
        &ZapOverlay {
            mode: "zap".to_string(),
        },
        "; rm -rf /",
        |p, m| calls.push((p.to_string(), m.to_string())),
    );
    assert_eq!(
        calls,
        vec![
            (
                "javascript:alert(1)".to_string(),
                "<script>alert(1)</script>".to_string()
            ),
            ("; rm -rf /".to_string(), "zap".to_string()),
        ]
    );
}

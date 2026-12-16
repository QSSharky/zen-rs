// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.

// Clean-room unit under test: `resolveSystemAccentColor` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2332` (Q2498):
// InspectorUtils.colorToRGBA("AccentColor") falsy → [0,0,0], else the
// [r,g,b] passthrough. Probe pins (/tmp/opencode/b093_probe.js R1–R4,
// Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::resolve_system_accent_color;

#[test]
fn unit_some_passthrough() {
    // Probe R1: Some([10,20,30]) → the triple verbatim; the seam
    // receives the colour NAME "AccentColor" (the JS first argument).
    let got = resolve_system_accent_color(&|_| Some([10.0, 20.0, 30.0]));
    assert_eq!(got, [10.0, 20.0, 30.0]);
}

#[test]
fn unit_null_fallback() {
    // Probe R2/R3: falsy (JS null/undefined ≡ Rust None at the seam) →
    // the [0,0,0] fallback.
    assert_eq!(resolve_system_accent_color(&|_| None), [0.0, 0.0, 0.0]);
}

#[test]
fn branch_truthy_zero_channels() {
    // Probe R4: a TRUTHY zero-channel result {r:0,g:0,b:0} takes the
    // OBJECT path → [0,0,0] — output-indistinguishable from the
    // fallback (documented; NOT a second branch).
    let got = resolve_system_accent_color(&|_| Some([0.0, 0.0, 0.0]));
    assert_eq!(got, [0.0, 0.0, 0.0]);
}

#[test]
fn branch_negative_channels_no_clamp() {
    // The passthrough mirrors the B092 no-clamp family: negative
    // channels round-trip verbatim (NO clamp in the resolver).
    let got = resolve_system_accent_color(&|_| Some([-10.0, -20.0, -30.0]));
    assert_eq!(got, [-10.0, -20.0, -30.0]);
}

#[test]
fn domain_arbitrary_triples() {
    // Domain: fractional and extreme channel values round-trip EXACTLY
    // (f64 passthrough — no formatting layer in the resolver).
    assert_eq!(
        resolve_system_accent_color(&|_| Some([0.5, 127.5, 255.0])),
        [0.5, 127.5, 255.0]
    );
    assert_eq!(
        resolve_system_accent_color(&|_| Some([1e-7, 0.0, 255.0])),
        [1e-7, 0.0, 255.0]
    );
}

#[test]
fn family_seam_contract() {
    // Family: the seam fires EXACTLY ONCE per call, always with the
    // verbatim name "AccentColor" (the JS argument — Cell counter +
    // capture).
    let calls = std::cell::Cell::new(0usize);
    let seen = std::cell::RefCell::new(String::new());
    let _ = resolve_system_accent_color(&|name| {
        calls.set(calls.get() + 1);
        *seen.borrow_mut() = name.to_string();
        Some([1.0, 2.0, 3.0])
    });
    assert_eq!(calls.get(), 1);
    assert_eq!(*seen.borrow(), "AccentColor");
}

#[test]
fn purity_determinism() {
    // Repeated identical seam sets → identical results.
    for _ in 0..3 {
        assert_eq!(
            resolve_system_accent_color(&|_| Some([7.0, 8.0, 9.0])),
            [7.0, 8.0, 9.0]
        );
        assert_eq!(resolve_system_accent_color(&|_| None), [0.0, 0.0, 0.0]);
    }
}

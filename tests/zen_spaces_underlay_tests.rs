// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `underlay` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1545` (Q2455): the frozen
// constant selected by `this.isDarkMode` (Q2402 seam) — dark `[19, 19,
// 19]`, light `[255, 255, 255]` (constants at `:25`–`:26`, probe pin).
// The original returns the frozen constant itself; the port returns the
// value (observable data identical — Object.freeze forbids mutation).
// Expected values pinned by local Node v24 host-language probes; NOT
// original-code runs.
use rewritten_rust::zen::spaces::underlay;

#[test]
fn unit_anchors() {
    // Probe: dark = [19, 19, 19], light = [255, 255, 255].
    assert_eq!(underlay(true), [19, 19, 19]);
    assert_eq!(underlay(false), [255, 255, 255]);
}

#[test]
fn constants_verbatim() {
    // The constants are the file's kDarkUnderlay/kLightUnderlay values
    // (`ZenGradientGenerator.mjs:25`–`:26`): every channel exact.
    let dark = underlay(true);
    assert_eq!(dark, [19, 19, 19]);
    let light = underlay(false);
    assert_eq!(light, [255, 255, 255]);
}

#[test]
fn frozen_constant_nuance() {
    // The original returns the SAME frozen reference every call; the
    // port returns equal values — no observable difference because the
    // array is frozen (no mutation can alias). Repeated calls agree.
    assert_eq!(underlay(true), underlay(true));
    assert_eq!(underlay(false), underlay(false));
    assert_ne!(underlay(true), underlay(false));
}

#[test]
fn dark_light_channel_difference() {
    // The two constants differ in every channel (19 vs 255).
    let dark = underlay(true);
    let light = underlay(false);
    for i in 0..3 {
        assert_ne!(dark[i], light[i]);
        assert!(dark[i] < light[i]);
    }
}

#[test]
fn edge_bool_totality() {
    // The selector is a bool — two arms total, both pinned; no NaN/Inf
    // exposure (the isDarkMode seam is boolean by construction).
    for mode in [false, true] {
        let u = underlay(mode);
        assert_eq!(u.len(), 3);
        for channel in u {
            assert!(channel.is_positive());
            assert!(channel <= 255);
        }
    }
}

#[test]
fn purity_determinism() {
    let a = underlay(true);
    let b = underlay(true);
    assert_eq!(a, b);
    assert_eq!(a.to_vec(), b.to_vec());
}

#[test]
fn family_wiring_is_dark_mode() {
    // The cluster's is_dark_mode decision selects the underlay (probe
    // pins the composition for both arms of the switch).
    use rewritten_rust::zen::spaces::theme_values::is_dark_mode;
    assert_eq!(underlay(is_dark_mode(false, 0.0, false)), [19, 19, 19]);
    assert_eq!(underlay(is_dark_mode(false, 1.0, false)), [255, 255, 255]);
    // Private window → always the dark underlay.
    assert_eq!(underlay(is_dark_mode(true, 1.0, false)), [19, 19, 19]);
}

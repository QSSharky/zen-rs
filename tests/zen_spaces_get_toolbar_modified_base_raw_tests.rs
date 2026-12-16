// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getToolbarModifiedBaseRaw` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1478` (Q2446): the toolbar
// base colour `[r, g, b, opacity]` — dark `[23, 23, 26, opacity]`, light
// `[240, 240, 244, opacity]`; `opacity = 0.6` with the transparency
// pref, else `1` (probe pins all four combinations). Elements are JS
// numbers; the port uses `f64` so the string consumer (Q2447) renders
// them exactly as JS Number→String. Expected values pinned by local
// Node v24 host-language probes; NOT original-code runs.
use rewritten_rust::zen::spaces::get_toolbar_modified_base_raw;

#[test]
fn unit_anchors() {
    // Probe: raw(false, true) = [23, 23, 26, 1].
    assert_eq!(
        get_toolbar_modified_base_raw(false, true),
        [23.0, 23.0, 26.0, 1.0]
    );
    // Probe: raw(false, false) = [240, 240, 244, 1].
    assert_eq!(
        get_toolbar_modified_base_raw(false, false),
        [240.0, 240.0, 244.0, 1.0]
    );
}

#[test]
fn opacity_arms() {
    // Probe: raw(true, true) = [23, 23, 26, 0.6].
    assert_eq!(
        get_toolbar_modified_base_raw(true, true),
        [23.0, 23.0, 26.0, 0.6]
    );
    // Probe: raw(true, false) = [240, 240, 244, 0.6].
    assert_eq!(
        get_toolbar_modified_base_raw(true, false),
        [240.0, 240.0, 244.0, 0.6]
    );
}

#[test]
fn constant_exactness() {
    // The 0.6 literal is the same double as JS `0.6` (both parse the
    // shortest round-trip); 1.0 is exact — no rounding noise anywhere.
    let dark = get_toolbar_modified_base_raw(true, true);
    assert_eq!(dark[3].to_bits(), 0.6f64.to_bits());
    let light = get_toolbar_modified_base_raw(false, false);
    assert_eq!(light[3], 1.0);
    // RGB channels are small integers — exact.
    assert_eq!(dark[0].to_bits(), 23.0f64.to_bits());
    assert_eq!(light[1].to_bits(), 240.0f64.to_bits());
}

#[test]
fn dark_vs_light_channels() {
    // The two modes differ in every RGB channel; opacity is mode-
    // independent (pref decides it alone).
    let dark = get_toolbar_modified_base_raw(false, true);
    let light = get_toolbar_modified_base_raw(false, false);
    assert_ne!(dark[0], light[0]);
    assert_ne!(dark[1], light[1]);
    assert_ne!(dark[2], light[2]);
    assert_eq!(dark[3], light[3]);
    let dark_t = get_toolbar_modified_base_raw(true, true);
    let light_t = get_toolbar_modified_base_raw(true, false);
    assert_eq!(dark_t[3], light_t[3]);
    assert_eq!(dark_t[3], 0.6);
}

#[test]
fn edge_full_domain() {
    // The input domain is two booleans — four combinations total; all
    // four are pinned above. This test records the totality (no third
    // arm exists; no NaN/Inf exposure — booleans only).
    for allow in [false, true] {
        for dark in [false, true] {
            let r = get_toolbar_modified_base_raw(allow, dark);
            assert_eq!(r.len(), 4);
            for channel in &r[..3] {
                assert!(channel.is_finite());
                assert!(channel.is_sign_positive());
            }
            assert!(r[3] == 0.6 || r[3] == 1.0);
        }
    }
}

#[test]
fn purity_determinism() {
    let a = get_toolbar_modified_base_raw(true, true);
    let b = get_toolbar_modified_base_raw(true, true);
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
}

#[test]
fn family_feeds_base_string() {
    // The raw array feeds get_toolbar_modified_base (Q2447) — the string
    // carries exactly these channels (probe pins the four strings).
    use rewritten_rust::zen::spaces::get_toolbar_modified_base;
    assert_eq!(
        get_toolbar_modified_base(false, true),
        "rgba(23, 23, 26, 1)"
    );
    assert_eq!(
        get_toolbar_modified_base(true, false),
        "rgba(240, 240, 244, 0.6)"
    );
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `paint` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1635` (Q2464): private
// `#paint(rgb, forToolbar = false)` — `#compositeExact(rgb,
// #paintAlpha(forToolbar))`; `#compositeExact` reads `this.underlay`
// (B083 port) → the resolved underlay is the last seam. Probe pins:
// li=1 opaque → 114.91999999999999; li=0.5 translucent →
// 112.46749999999999; li=0 opaque → 40.800000000000004; li=0
// translucent → 111.64999999999999; li=1 toolbar-translucent → 114.92
// exact. Expected values pinned by local Node v24 host-language probes;
// NOT original-code runs.
use rewritten_rust::zen::spaces::{composite_exact, paint, paint_alpha, underlay};

const DARK: [i32; 3] = [19, 19, 19];

#[test]
fn unit_anchors() {
    // Probe: opaque li=1, channel 128 over dark → 114.91999999999999
    // (alpha 0.8799999999999999, 1-alpha 0.1200000000000001).
    assert_eq!(
        paint([128.0, 128.0, 128.0], false, false, false, 1.0, DARK),
        [114.91999999999999, 114.91999999999999, 114.91999999999999]
    );
    // Probe: translucent li=0.5 → 112.46749999999999.
    assert_eq!(
        paint([128.0, 128.0, 128.0], false, false, true, 0.5, DARK),
        [112.46749999999999, 112.46749999999999, 112.46749999999999]
    );
}

#[test]
fn endpoints_of_intensity() {
    // Probe: li=0 opaque → alpha 0.2 → 40.800000000000004.
    assert_eq!(
        paint([128.0, 0.0, 64.0], false, false, false, 0.0, DARK)[0],
        40.800000000000004
    );
    // Probe: li=0 translucent → alpha 0.85 → 111.64999999999999.
    assert_eq!(
        paint([128.0, 0.0, 64.0], false, false, true, 0.0, DARK)[0],
        111.64999999999999
    );
    // Probe: li=1 toolbar-translucent → alpha 0.88 EXACT → 114.92.
    assert_eq!(
        paint([128.0, 128.0, 128.0], true, true, false, 1.0, DARK),
        [114.92, 114.92, 114.92]
    );
}

#[test]
fn branch_selection_by_seams() {
    // (T,F,T): toolbar → sidebar=false beats cbt=true → the OPAQUE alpha.
    assert_eq!(
        paint([128.0, 128.0, 128.0], true, false, true, 1.0, DARK),
        paint([128.0, 128.0, 128.0], false, false, false, 1.0, DARK)
    );
    // (F,T,F): non-toolbar → sidebar ignored → cbt=false → OPAQUE.
    assert_eq!(
        paint([128.0, 128.0, 128.0], false, true, false, 0.5, DARK),
        paint([128.0, 128.0, 128.0], false, false, false, 0.5, DARK)
    );
}

#[test]
fn independent_reference_wiring() {
    // Independent reference: paint == B084 composite_exact at the
    // pipeline alpha over the B083 underlay (the documented wiring).
    let und = underlay(true);
    assert_eq!(und, [19, 19, 19]);
    for li in [0.0, 0.25, 0.5, 1.0] {
        assert_eq!(
            paint([100.0, 150.0, 200.0], false, false, false, li, und),
            composite_exact(
                [100.0, 150.0, 200.0],
                paint_alpha(false, false, false, li),
                und
            )
        );
        assert_eq!(
            paint([100.0, 150.0, 200.0], false, false, true, li, und),
            composite_exact(
                [100.0, 150.0, 200.0],
                paint_alpha(false, false, true, li),
                und
            )
        );
    }
}

#[test]
fn purity_determinism() {
    let a = paint([100.0, 150.0, 200.0], false, false, true, 0.35, DARK);
    let b = paint([100.0, 150.0, 200.0], false, false, true, 0.35, DARK);
    for (x, y) in a.iter().zip(b.iter()) {
        assert_eq!(x.to_bits(), y.to_bits());
    }
}

#[test]
fn edge_nan_intensity_or_channel() {
    // Probe: NaN li → all-NaN channels (both alpha formulas poison).
    let nan = paint([128.0, 0.0, 0.0], false, false, false, f64::NAN, DARK);
    assert!(nan.iter().all(|v| v.is_nan()));
    // NaN channel stays NaN regardless of the alpha.
    let ch = paint([f64::NAN, 100.0, 100.0], false, false, false, 0.5, DARK);
    assert!(ch[0].is_nan());
    assert!(!ch[1].is_nan());
}

#[test]
fn family_not_a_fixed_alpha_alias() {
    // The pipeline is NOT an alias of composite_exact at one fixed alpha:
    // different li values give different results (opaque branch).
    let low = paint([128.0, 128.0, 128.0], false, false, false, 0.0, DARK);
    let high = paint([128.0, 128.0, 128.0], false, false, false, 1.0, DARK);
    assert_ne!(low, high);
    // Per-channel independence (the lerp is componentwise).
    let mixed = paint([0.0, 255.0, 128.0], false, false, false, 0.5, DARK);
    assert!(mixed[0] < mixed[1]);
    assert!(mixed[1] > mixed[2]);
    assert!(mixed[0] < mixed[2]);
}

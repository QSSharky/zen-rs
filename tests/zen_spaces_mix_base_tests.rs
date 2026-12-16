// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `mixBase` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1571` (Q2459): the Oklab mix
// with hue-arc machinery. DEGENERACY pinned by probes (b091_probe.js /
// b091_probe2.js, Node v24 host-language reimplementation over the
// DONE-ported primitive chain; NOT original-code runs): shipped
// kGradientHueEase = 0 AND kGradientChroma = 0 — the machinery runs but
// finite outputs are bit-identical to the plain LAB lerp (M1 ≡ M13
// mixInOklab; via variants ≡ via=null); NaN leaks via `NaN * 0`.
// Round-trip quirk visible at t=0/t=1 (B081 to_gamma tail).
use rewritten_rust::zen::spaces::{mix_base, oklab_to_rgb, rgb_to_oklab};

const P: [f64; 3] = [255.0, 80.0, 0.0];
const Q: [f64; 3] = [0.0, 40.0, 120.0];

#[test]
fn unit_vectors() {
    // Probe M1/M2/M4 (b091_probe.js).
    assert_eq!(
        mix_base(P, Q, 0.5, None),
        [132.47852015178182, 77.90366097434452, 97.13679824171768]
    );
    assert_eq!(
        mix_base([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 0.5, None),
        [140.36247211041416, 83.03327460088428, 162.30766665128138]
    );
    assert_eq!(
        mix_base([128.0, 128.0, 128.0], [200.0, 100.0, 50.0], 0.75, None),
        [183.71524536496526, 109.27211586448409, 74.79617818824032]
    );
}

#[test]
fn t_grid_endpoints() {
    // Probe b091_probe2.js: the t-grid over the P/Q pair. T0 carries the
    // round-trip quirk (g: 79.99999607377151, NOT 80); T1 likewise.
    assert_eq!(mix_base(P, Q, 0.0, None), [255.0, 79.99999607377151, 0.0]);
    assert_eq!(
        mix_base(P, Q, 0.25, None),
        [192.7063479233556, 83.52974131927363, 73.48592802526105]
    );
    assert_eq!(
        mix_base(P, Q, 0.75, None),
        [73.40665684825629, 64.28029301706454, 111.10166147988498]
    );
    assert_eq!(
        mix_base(P, Q, 1.0, None),
        [
            0.000004305762627095783,
            40.00000134767062,
            119.99999418165825
        ]
    );
}

#[test]
fn branch_via_mechanism_degeneracy() {
    // Probe M5/M6/M11/M12 + T0-via: the via colour (yellow / zero-chroma
    // / green arc-flip / NaN) NEVER changes the output — kGradientChroma
    // = 0 cancels the vivid chroma, so the arc machinery (wrap,
    // on-short-arc, Math.sign(dh || 1) flip) runs but cannot move it.
    // All bit-identical to M2.
    let m2 = mix_base([255.0, 0.0, 0.0], [0.0, 0.0, 255.0], 0.5, None);
    assert_eq!(
        m2,
        [140.36247211041416, 83.03327460088428, 162.30766665128138]
    );
    assert_eq!(
        mix_base(
            [255.0, 0.0, 0.0],
            [0.0, 0.0, 255.0],
            0.5,
            Some([255.0, 255.0, 0.0])
        ),
        m2
    );
    assert_eq!(
        mix_base(
            [255.0, 0.0, 0.0],
            [0.0, 0.0, 255.0],
            0.5,
            Some([0.0, 0.0, 0.0])
        ),
        m2
    );
    assert_eq!(
        mix_base(
            [255.0, 0.0, 0.0],
            [0.0, 0.0, 255.0],
            0.5,
            Some([0.0, 255.0, 0.0])
        ),
        m2
    );
    assert_eq!(
        mix_base(
            [255.0, 0.0, 0.0],
            [0.0, 0.0, 255.0],
            0.5,
            Some([f64::NAN, f64::NAN, f64::NAN])
        ),
        m2
    );
    assert_eq!(
        mix_base(P, Q, 0.0, Some([255.0, 255.0, 0.0])),
        [255.0, 79.99999607377151, 0.0]
    );
}

#[test]
fn branch_zero_chroma_fallback() {
    // Probe M3/M17/M18: zero-chroma endpoints (c < 1e-4 — black, grey)
    // take the "follow the other hue" ternary arms; the output stays the
    // degenerate plain lerp. M3 grey-residual asymmetry (channels differ
    // at ~1e-6) pinned.
    assert_eq!(
        mix_base([0.0, 0.0, 0.0], [255.0, 255.0, 255.0], 0.25, None),
        [33.53235183001562, 33.5323500615596, 33.532345274676004]
    );
    // M17 grey-grey — 1-ULP HOST divergence on channel b (FINDINGS B091):
    // the V8 probe prints 95.05209977192614, Rust std (glibc cbrt/powf
    // tails) prints 95.05209977192611 — relative 3.2e-16; channels
    // L/a match bit-exact. The original runs in a SpiderMonkey (Firefox)
    // context, so host ULP spread is expected; the pin is the Rust
    // output with the probe value recorded.
    assert_eq!(
        mix_base([128.0, 128.0, 128.0], [64.0, 64.0, 64.0], 0.5, None),
        [95.05211480719422, 95.05211075107933, 95.05209977192611]
    );
    assert_eq!(
        mix_base([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 0.5, None),
        [0.0, 0.0, 0.0]
    );
}

#[test]
fn branch_nan_inf_edges() {
    // Probe M7/M14/M15/M16: NaN rgb1/rgb2/t → all-NaN triple (the
    // `NaN * 0` leak through the chroma blend); +Inf rgb1 → the LMS
    // `Inf − Inf` NaN (the oklab_to_rgb quirk, Q2394). M8 t=2:
    // extrapolation — two channels clamp to 0. M9 t=-0: the round-trip
    // quirk value (NOT the exact input).
    assert!(mix_base([f64::NAN, 0.0, 0.0], [0.0, 0.0, 255.0], 0.5, None)
        .iter()
        .all(|c| c.is_nan()));
    assert!(mix_base([255.0, 0.0, 0.0], [f64::NAN, 0.0, 0.0], 0.5, None)
        .iter()
        .all(|c| c.is_nan()));
    assert!(
        mix_base([f64::INFINITY, 0.0, 0.0], [0.0, 0.0, 255.0], 0.5, None)
            .iter()
            .all(|c| c.is_nan())
    );
    assert!(mix_base(P, Q, f64::NAN, None).iter().all(|c| c.is_nan()));
    assert_eq!(mix_base(P, Q, 2.0, None), [0.0, 0.0, 133.62568595544587]);
    assert_eq!(mix_base(P, Q, -0.0, None), [255.0, 79.99999607377151, 0.0]);
}

#[test]
fn family_endpoint_roundtrips() {
    // Family property (probe: T0 ≡ RT1, T1 ≡ RT2, b091_probe2.js): with
    // the zero weights, t=0 degenerates to the oklab round-trip of rgb1
    // and t=1 to that of rgb2 — the B081 to_gamma-tail residual shows in
    // BOTH (g: 79.99999607377151; L: 0.000004305762627095783).
    let rt1 = oklab_to_rgb(rgb_to_oklab(P));
    let rt2 = oklab_to_rgb(rgb_to_oklab(Q));
    assert_eq!(rt1, [255.0, 79.99999607377151, 0.0]);
    assert_eq!(
        rt2,
        [
            0.000004305762627095783,
            40.00000134767062,
            119.99999418165825
        ]
    );
    assert_eq!(mix_base(P, Q, 0.0, None), rt1);
    assert_eq!(mix_base(P, Q, 1.0, None), rt2);
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(
            mix_base(P, Q, 0.5, None),
            [132.47852015178182, 77.90366097434452, 97.13679824171768]
        );
        assert_eq!(mix_base(P, Q, 0.0, None), [255.0, 79.99999607377151, 0.0]);
        assert!(mix_base(P, Q, f64::NAN, None).iter().all(|c| c.is_nan()));
    }
}

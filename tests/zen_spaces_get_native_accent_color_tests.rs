// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getNativeAccentColor` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2340` (Q2499): the cached
// accent accessor (the #nativeAccentColorCache layer over the
// Services.prefs.getStringPref branch — the "AccentColor" sentinel
// blends the system accent with the toolbar base raw slice(0,3), any
// other value is hexToRgb; the dark path blends with [0,0,0] at p=40,
// the light path returns the spread copy). Probe pins
// (/tmp/opencode/b097_probe.js E1–E5/W1/N1 over the b083/b084/b087/
// b093-verified chain; Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::get_native_accent_color;
use std::cell::Cell;
use std::cell::RefCell;

#[test]
fn unit_cache_hit_light_skips_computation() {
    // Probe E1: a cached triple (light) returns a FRESH EQUAL value
    // with ZERO computation (the resolve/hex seams are never called);
    // the cache is NOT rewritten. Purity: repeated calls identical.
    for _ in 0..2 {
        let resolve_calls = Cell::new(0usize);
        let mut cache = Some([100.0, 100.0, 100.0]);
        let got = get_native_accent_color(&mut cache, false, false, "#ff8800", &|_name: &str| {
            resolve_calls.set(resolve_calls.get() + 1);
            Some([1.0, 2.0, 3.0])
        });
        assert_eq!(got, [100.0, 100.0, 100.0]);
        assert_eq!(resolve_calls.get(), 0);
        assert_eq!(cache, Some([100.0, 100.0, 100.0]));
    }
}

#[test]
fn unit_cache_hit_dark_blends_p40() {
    // Probe E1d: the cached triple (dark) → blend_colors(rgb, [0,0,0],
    // 40) — p=40 is the weight of rgb1 (B084): [100,100,100] →
    // [40,40,40]; ZERO computation on the hit path.
    let mut cache = Some([100.0, 100.0, 100.0]);
    let got = get_native_accent_color(&mut cache, true, false, "AccentColor", &|_name: &str| {
        Some([9.0, 9.0, 9.0])
    });
    assert_eq!(got, [40.0, 40.0, 40.0]);
    assert_eq!(cache, Some([100.0, 100.0, 100.0]));
}

#[test]
fn branch_accent_light_full_sequence() {
    // Probe E2: cache None + the "AccentColor" sentinel (light) →
    // resolve seam (the NAME passes VERBATIM) + base-raw slice(0,3) +
    // blend p=50 → [220,170,147]; the cache is WRITTEN with the
    // pre-dark triple; the hex path is NOT taken.
    let names: RefCell<Vec<String>> = RefCell::new(Vec::new());
    let mut cache: Option<[f64; 3]> = None;
    let got = get_native_accent_color(&mut cache, false, false, "AccentColor", &|name: &str| {
        names.borrow_mut().push(name.to_string());
        Some([200.0, 100.0, 50.0])
    });
    assert_eq!(got, [220.0, 170.0, 147.0]);
    assert_eq!(cache, Some([220.0, 170.0, 147.0]));
    assert_eq!(*names.borrow(), vec!["AccentColor".to_string()]);
}

#[test]
fn branch_accent_dark_cache_vs_output() {
    // Probe E2d/E2a: dark — the cache holds the PRE-dark triple
    // ([165,85,45] = blend p=80), the OUTPUT is the dark blend p=40 of
    // the cached value ([66,34,18]); allow_transparency_on_sidebar does
    // NOT touch the accent (the opacity element is sliced OFF —
    // rgb-equal results).
    let mut cache: Option<[f64; 3]> = None;
    let got = get_native_accent_color(&mut cache, true, false, "AccentColor", &|_name: &str| {
        Some([200.0, 100.0, 50.0])
    });
    assert_eq!(got, [66.0, 34.0, 18.0]);
    assert_eq!(cache, Some([165.0, 85.0, 45.0]));
    let mut cache_allow: Option<[f64; 3]> = None;
    let got_allow = get_native_accent_color(
        &mut cache_allow,
        true,
        true,
        "AccentColor",
        &|_name: &str| Some([200.0, 100.0, 50.0]),
    );
    assert_eq!(got_allow, got);
}

#[test]
fn branch_hex_path_verbatim_and_cached() {
    // Probe E3/W1: any non-sentinel pref value → hex_to_rgb VERBATIM
    // ("#ff8800" → [255,136,0]); the cache is written. DIVERGENCE
    // GUARD: after overwriting the cache with a sentinel, the SECOND
    // call returns the SENTINEL — a recompute would have returned
    // [255,136,0] again (the hit path reads the cache, never the hex).
    let mut cache: Option<[f64; 3]> = None;
    let first = get_native_accent_color(&mut cache, false, false, "#ff8800", &|_name: &str| {
        Some([9.0, 9.0, 9.0])
    });
    assert_eq!(first, [255.0, 136.0, 0.0]);
    assert_eq!(cache, Some([255.0, 136.0, 0.0]));
    cache = Some([7.0, 8.0, 9.0]);
    let second = get_native_accent_color(&mut cache, false, false, "#ff8800", &|_name: &str| {
        Some([9.0, 9.0, 9.0])
    });
    assert_eq!(second, [7.0, 8.0, 9.0]);
    assert_eq!(cache, Some([7.0, 8.0, 9.0]));
}

#[test]
fn edge_zero_cache_is_truthy_hit() {
    // Probe E4 — QUIRK-GUARD PINNED: [0,0,0] is a JS ARRAY → TRUTHY →
    // the cache-HIT path (zero computation, the seam never called). A
    // zero-filter on the Rust side would diverge (recompute); the
    // `!rgb` falsy check catches ONLY null (≡ None).
    let mut cache = Some([0.0, 0.0, 0.0]);
    let got = get_native_accent_color(&mut cache, false, false, "AccentColor", &|_name: &str| {
        Some([9.0, 9.0, 9.0])
    });
    assert_eq!(got, [0.0, 0.0, 0.0]);
    assert_eq!(cache, Some([0.0, 0.0, 0.0]));
}

#[test]
fn edge_resolve_falsy_falls_back_to_zero_triple() {
    // Probe E5: the resolve seam returning None (≡ the B093 R2/R3
    // falsy pins) → [0,0,0] INSIDE the AccentColor blend: light
    // blend([0,0,0],[240,240,244],50) → [120,120,122]; cached.
    let mut cache: Option<[f64; 3]> = None;
    let got = get_native_accent_color(&mut cache, false, false, "AccentColor", &|_name: &str| None);
    assert_eq!(got, [120.0, 120.0, 122.0]);
    assert_eq!(cache, Some([120.0, 120.0, 122.0]));
}

#[test]
fn purity_repeated_calls_converge() {
    // Probe W1: the hex branch twice — the FIRST call computes and
    // caches ("#abc" → [170,187,204]); the SECOND hits the cache
    // (freshButEqual value semantics — the [f64;3] Copy mirrors the
    // JS spread copy). Idempotent convergence; no crash.
    let mut cache: Option<[f64; 3]> = None;
    // The hex branch never touches the resolve seam — a None-returning
    // fn item keeps the call total (a wrong-path call would surface as
    // a wrong value, never as a panic).
    fn no_seam(_name: &str) -> Option<[f64; 3]> {
        None
    }
    let first = get_native_accent_color(&mut cache, false, false, "#abc", &no_seam);
    let second = get_native_accent_color(&mut cache, false, false, "#abc", &no_seam);
    assert_eq!(first, [170.0, 187.0, 204.0]);
    assert_eq!(second, [170.0, 187.0, 204.0]);
    assert_eq!(cache, Some([170.0, 187.0, 204.0]));
}

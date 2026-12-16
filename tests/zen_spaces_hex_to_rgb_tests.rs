// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `hexToRgb` —
// `src/zen/spaces/ZenGradientGenerator.mjs:1932` (Q2485): optional '#',
// 3-digit shorthand expansion (any 3-char POST-# residue), three
// `parseInt(slice, 16)` components. Probe pins: '#ff8800' → [255,136,0];
// '#F80' → [255,136,0]; '#AbCdEf' → [171,205,239]; '#12' → [18,NaN,NaN];
// '#12345' → [18,52,5]; '#ab ' → [170,187,NaN] (the SPACE triggers the
// 3-char expansion!); '#0x1234' → [NaN,18,52]; '#1g2345' → [1,35,69]
// (longest prefix). Expected values pinned by local Node v24 host-language
// probes; NOT original-code runs.
use rewritten_rust::zen::spaces::hex_to_rgb;

fn is_nan_triple(rgb: [f64; 3]) -> bool {
    rgb.iter().all(|v| v.is_nan())
}

#[test]
fn unit_anchors() {
    // Probe: standard 6-digit, with and without '#'.
    assert_eq!(hex_to_rgb("#ff8800"), [255.0, 136.0, 0.0]);
    assert_eq!(hex_to_rgb("ff8800"), [255.0, 136.0, 0.0]);
    // Probe: '#aabbcc' → [170, 187, 204].
    assert_eq!(hex_to_rgb("#aabbcc"), [170.0, 187.0, 204.0]);
    // Probe: 3-digit expansion '#F80' → 'FF8800' → [255, 136, 0].
    assert_eq!(hex_to_rgb("#F80"), [255.0, 136.0, 0.0]);
}

#[test]
fn case_insensitivity_and_extremes() {
    // Probe: mixed case — parseInt is case-insensitive for hex digits.
    assert_eq!(hex_to_rgb("#AbCdEf"), [171.0, 205.0, 239.0]);
    // Probe: '#FFF' → [255, 255, 255]; '#000' → [0, 0, 0].
    assert_eq!(hex_to_rgb("#FFF"), [255.0, 255.0, 255.0]);
    assert_eq!(hex_to_rgb("#000"), [0.0, 0.0, 0.0]);
    // Case variants of the SAME digits render identically.
    assert_eq!(hex_to_rgb("#FF8800"), hex_to_rgb("#ff8800"));
    assert_eq!(hex_to_rgb("#F80"), hex_to_rgb("#f80"));
}

#[test]
fn short_and_odd_lengths() {
    // Probe: '#12' → [18, NaN, NaN] (substrings (2,4)/(4,6) empty).
    let short = hex_to_rgb("#12");
    assert_eq!(short[0], 18.0);
    assert!(short[1].is_nan() && short[2].is_nan());
    // Probe: '#1a' → [26, NaN, NaN]; '#a' → [10, NaN, NaN].
    let two = hex_to_rgb("#1a");
    assert_eq!(two[0], 26.0);
    assert!(two[1].is_nan() && two[2].is_nan());
    let one = hex_to_rgb("#a");
    assert_eq!(one[0], 10.0);
    assert!(one[1].is_nan() && one[2].is_nan());
    // Probe: '#12345' → [18, 52, 5] (the 5th char parses ALONE).
    assert_eq!(hex_to_rgb("#12345"), [18.0, 52.0, 5.0]);
}

#[test]
fn empty_and_invalid_digits() {
    // Probe: '#' and '' → [NaN, NaN, NaN].
    assert!(is_nan_triple(hex_to_rgb("#")));
    assert!(is_nan_triple(hex_to_rgb("")));
    // Probe: '#gg' → [NaN, NaN, NaN] (no valid digits).
    assert!(is_nan_triple(hex_to_rgb("#gg")));
    // Probe: '#F8O' → [255, 136, NaN]: the 3-char expansion gives
    // 'FF88OO'; 'OO' has no valid digits.
    let odd = hex_to_rgb("#F8O");
    assert_eq!(odd[0], 255.0);
    assert_eq!(odd[1], 136.0);
    assert!(odd[2].is_nan());
}

#[test]
fn parse_int_whitespace_and_signs() {
    // Probe: '# 1' → [1, NaN, NaN] (parseInt skips leading whitespace).
    let ws = hex_to_rgb("# 1");
    assert_eq!(ws[0], 1.0);
    assert!(ws[1].is_nan() && ws[2].is_nan());
    // Probe: '#-1' → [-1, NaN, NaN]; '#+1' → [1, NaN, NaN] (signs parse).
    let neg = hex_to_rgb("#-1");
    assert_eq!(neg[0], -1.0);
    assert!(neg[1].is_nan() && neg[2].is_nan());
    let pos = hex_to_rgb("#+1");
    assert_eq!(pos[0], 1.0);
    // Probe: '#  ab' → [NaN, 171, NaN] ('  ' → NaN, 'ab' → 171, '' → NaN);
    // '#ab ' → [170, 187, NaN] — the trailing space makes the residue
    // THREE chars → expansion 'aabb  ' → 'aa' = 170 (NOT 171!).
    let mid = hex_to_rgb("#  ab");
    assert!(mid[0].is_nan());
    assert_eq!(mid[1], 171.0);
    assert!(mid[2].is_nan());
    let trail = hex_to_rgb("#ab ");
    assert_eq!(trail[0], 170.0);
    assert_eq!(trail[1], 187.0);
    assert!(trail[2].is_nan());
}

#[test]
fn parse_int_prefix_and_longest_prefix() {
    // Probe: '#0x1234' → [NaN, 18, 52]: '0x' is the base-16 prefix with
    // NO digits after it → NaN.
    let prefixed = hex_to_rgb("#0x1234");
    assert!(prefixed[0].is_nan());
    assert_eq!(prefixed[1], 18.0);
    assert_eq!(prefixed[2], 52.0);
    // Probe: '#1g2345' → [1, 35, 69]: '1g' parses as the longest valid
    // prefix → 1.
    assert_eq!(hex_to_rgb("#1g2345"), [1.0, 35.0, 69.0]);
}

#[test]
fn purity_determinism() {
    for _ in 0..3 {
        assert_eq!(hex_to_rgb("#ff8800"), [255.0, 136.0, 0.0]);
        assert_eq!(hex_to_rgb("#F80"), [255.0, 136.0, 0.0]);
        assert_eq!(hex_to_rgb("#12345"), [18.0, 52.0, 5.0]);
    }
    // The shorthand expansion is exactly the doubling: '#abc' ≡ 'aabbcc'.
    assert_eq!(hex_to_rgb("#abc"), hex_to_rgb("aabbcc"));
}

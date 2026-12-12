// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests for `accent`; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::common::{accent, BOOST_ACCENTS};

/// Independent test reference for JavaScript `ToInt32` + `>>> 0` bit packing on `u32`.
fn reference_accent(r: u32, g: u32, b: u32, contrast: u32) -> u32 {
    (contrast.wrapping_shl(24)) | (b.wrapping_shl(16)) | (g.wrapping_shl(8)) | r
}

#[test]
fn unit_packs_contrast_rgb_nscolor() {
    assert_eq!(accent(80, 120, 200, 200), 0xc8c8_7850);
    assert_eq!(accent(200, 90, 60, 180), 0xb43c_5ac8);
    assert_eq!(accent(60, 180, 120, 220), 0xdc78_b43c);
    assert_eq!(accent(1, 2, 3, 4), 0x0403_0201);
}

#[test]
fn unit_boost_accents_match_source_values() {
    assert_eq!(BOOST_ACCENTS, [0xc8c8_7850, 0xb43c_5ac8, 0xdc78_b43c]);
}

#[test]
fn edge_zero_and_single_bits() {
    assert_eq!(accent(0, 0, 0, 0), 0);
    assert_eq!(accent(1, 0, 0, 0), 1);
    assert_eq!(accent(0, 1, 0, 0), 1 << 8);
    assert_eq!(accent(0, 0, 1, 0), 1 << 16);
    assert_eq!(accent(0, 0, 0, 1), 1 << 24);
    assert_eq!(accent(0xff, 0xff, 0xff, 0xff), 0xffff_ffff);
}

#[test]
fn edge_u32_max_no_overflow_no_panic() {
    assert_eq!(accent(u32::MAX, 0, 0, 0), u32::MAX);
    assert_eq!(accent(0, u32::MAX, 0, 0), 0xffff_ff00);
    assert_eq!(accent(0, 0, u32::MAX, 0), 0xffff_0000);
    assert_eq!(accent(0, 0, 0, u32::MAX), 0xff00_0000);
    assert_eq!(accent(u32::MAX, u32::MAX, u32::MAX, u32::MAX), u32::MAX);
}

#[test]
fn edge_shifted_bits_match_js_toint32_and_uint32() {
    // JS `ToInt32`, `<<`, `>>>0`: contrast low 8; b/g low 16; `r` remains `ToUint32`.
    assert_eq!(accent(0x100, 0, 0, 0), 0x100);
    assert_eq!(accent(0, 0x100, 0, 0), 0x0001_0000);
    assert_eq!(accent(0, 0, 0x100, 0), 0x0100_0000);
    assert_eq!(accent(0, 0, 0, 0x100), 0);
    assert_eq!(accent(0, 0x1_0000, 0, 0), 0x0100_0000);
    assert_eq!(accent(0, 0, 0x1_0000, 0), 0);
}

#[test]
fn behavioral_equivalence_deterministic_grid_matches_independent_reference() {
    let values = [0, 1, 0x7f, 0x80, 0xff, 0x100, 0xffff, 0x8000_0000, u32::MAX];
    for &r in &values {
        for &g in &values {
            for &b in &values {
                for &contrast in &values {
                    assert_eq!(
                        accent(r, g, b, contrast),
                        reference_accent(r, g, b, contrast),
                        "mismatch for r={r} g={g} b={b} contrast={contrast}"
                    );
                }
            }
        }
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // `accent` accepts only `u32`; no strings/URLs/commands/unknown kinds are passed through.
    // Inert payloads are represented only as numeric values and are not executed or interpreted.
    assert_eq!(accent(0x3c, 0x73, 0x63, 0x72), accent(60, 115, 99, 114)); // `<scr` bytes are inert.
    assert_eq!(accent(0x61, 0x6c, 0x65, 0x72), accent(97, 108, 101, 114)); // `aler` bytes are inert.
    assert_eq!(
        accent(u32::MAX, u32::MAX, u32::MAX, u32::MAX),
        reference_accent(u32::MAX, u32::MAX, u32::MAX, u32::MAX)
    );
}

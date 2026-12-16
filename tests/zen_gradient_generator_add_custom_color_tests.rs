// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
//
// P4 RETRO citation backfill (2026-12-16): backs queue Q2428
// addCustomColor — original ZenGradientGenerator.mjs:901-945.
// The +3 branch tests (negative-opacity "-FF" casing, -0.001 → "00",
// the NEG_INFINITY is_finite-guard divergence) were added by the
// spaces RETRO session (FINDINGS «P4 RETRO spaces»); this comment
// adds the R4 citation edge the queue scanner reads.
#![forbid(unsafe_code)]

use rewritten_rust::zen::spaces::{add_custom_color, AddCustomColor};

fn reference_add_custom_color(color: &str, color_opacity: Option<f64>) -> Option<AddCustomColor> {
    // Independent test reference for source normalization, no DOM.
    if color.is_empty() {
        return None;
    }
    let mut color = color.to_string();
    let color_opacity = color_opacity.unwrap_or(1.0);
    let mut opacity_appended = false;
    if color_opacity < 1.0 && color.starts_with('#') && color.len() == 7 {
        let rounded = (color_opacity * 255.0).round();
        let opacity = if rounded < 0.0 {
            format!("-{:02X}", rounded.abs() as u32)
        } else {
            format!("{:02X}", rounded.clamp(0.0, f64::from(u32::MAX)) as u32)
        };
        color.push_str(&opacity);
        opacity_appended = true;
    }
    let color_prefix_added = !color.starts_with('#')
        && (3..=6).contains(&color.len())
        && color.bytes().all(|b| b.is_ascii_hexdigit());
    if color_prefix_added {
        color.insert(0, '#');
    }
    Some(AddCustomColor {
        color,
        color_prefix_added,
        opacity_appended,
        custom_color_input_cleared: true,
        opacity_reset: true,
        update_current_workspace: true,
        dot_prepend: true,
    })
}

#[test]
fn unit_empty_color_returns_none() {
    assert_eq!(add_custom_color("", None), None);
    assert_eq!(add_custom_color("", Some(0.5)), None);
}

#[test]
fn unit_adds_hash_to_ascii_hex_3_to_6() {
    assert_eq!(
        add_custom_color("abc", None)
            .map(|value| value.color)
            .unwrap_or_default(),
        "#abc"
    );
    assert_eq!(
        add_custom_color("ABCDEF", None)
            .map(|value| value.color)
            .unwrap_or_default(),
        "#ABCDEF"
    );
    assert_eq!(
        add_custom_color("123456", None)
            .map(|value| value.color)
            .unwrap_or_default(),
        "#123456"
    );
}

#[test]
fn unit_does_not_add_hash_for_other_lengths_or_formats() {
    assert_eq!(
        add_custom_color("ab", None)
            .map(|value| value.color)
            .unwrap_or_default(),
        "ab"
    );
    assert_eq!(
        add_custom_color("abcdefg", None)
            .map(|value| value.color)
            .unwrap_or_default(),
        "abcdefg"
    );
    assert_eq!(
        add_custom_color("red", None)
            .map(|value| value.color)
            .unwrap_or_default(),
        "red"
    );
    assert_eq!(
        add_custom_color("#abc", None)
            .map(|value| value.color)
            .unwrap_or_default(),
        "#abc"
    );
}

#[test]
fn unit_appends_opacity_for_seven_length_hash_hex_when_opacity_lt_1() {
    assert_eq!(
        add_custom_color("#123456", Some(0.5))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#12345680"
    );
    assert_eq!(
        add_custom_color("#123456", Some(0.0))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#12345600"
    );
    assert_eq!(
        add_custom_color("#123456", Some(0.4999))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#1234567F"
    );
    assert_eq!(
        add_custom_color("#123456", Some(1.0))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#123456"
    );
}

#[test]
fn edge_opacity_default_and_no_append_for_non_seven_or_non_hash() {
    assert_eq!(
        add_custom_color("#123456", None)
            .map(|value| value.color)
            .unwrap_or_default(),
        "#123456"
    );
    assert_eq!(
        add_custom_color("#1234567", Some(0.5))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#1234567"
    );
    assert_eq!(
        add_custom_color("#12345678", Some(0.5))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#12345678"
    );
    assert_eq!(
        add_custom_color("123456", Some(0.5))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#123456"
    );
    assert_eq!(
        add_custom_color("red", Some(0.5))
            .map(|value| value.color)
            .unwrap_or_default(),
        "red"
    );
}

#[test]
fn edge_round_half_up_hex_uppercase_padded() {
    assert_eq!(
        add_custom_color("#000000", Some(0.000001))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#00000000"
    );
    assert_eq!(
        add_custom_color("#000000", Some(0.001))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#00000000"
    );
    assert_eq!(
        add_custom_color("#000000", Some(0.002))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#00000001"
    );
    assert_eq!(
        add_custom_color("#000000", Some(0.5))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#00000080"
    );
}

#[test]
fn edge_no_panic_on_finite_edge_values() {
    let _ = add_custom_color("#123456", Some(-1.0));
    let _ = add_custom_color("#123456", Some(0.0));
    let _ = add_custom_color("#123456", Some(1.0));
    let _ = add_custom_color("#123456", Some(f64::MIN));
    let _ = add_custom_color("#123456", Some(f64::MAX));
    let _ = add_custom_color("#123456", Some(f64::NAN));
    let _ = add_custom_color("#123456", Some(f64::INFINITY));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let cases = [
        ("", None),
        ("abc", None),
        ("ABCDEF", None),
        ("red", None),
        ("#123456", None),
        ("#123456", Some(0.5)),
        ("#123456", Some(0.0)),
        ("123456", Some(0.5)),
    ];
    for (color, opacity) in cases {
        assert_eq!(
            add_custom_color(color, opacity),
            reference_add_custom_color(color, opacity)
        );
    }
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // `<script>`, `javascript:`, command-like strings are inert color data; no DOM/XUL/events/FFI/command.
    let _ = add_custom_color("<script>alert(1)</script>", Some(0.5));
    let _ = add_custom_color("javascript:alert(1)", Some(0.5));
    let _ = add_custom_color("; rm -rf /", Some(0.5));
}

#[test]
fn branch_negative_opacity_appends_dash_hex() {
    // JS: Math.round(-1.0 * 255) = -255 → (-255).toString(16) = "-ff" →
    // padStart(2, "0") is a no-op (length 3) → toUpperCase "-FF" → append.
    assert_eq!(
        add_custom_color("#123456", Some(-1.0))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#123456-FF"
    );
}

#[test]
fn branch_negative_tiny_opacity_rounds_to_zero_suffix() {
    // Math.round(-0.001 * 255) = -0 → `-0 < 0` is false → the positive
    // format arm ("00"); JS (-0).toString(16) = "0" → padStart "00".
    assert_eq!(
        add_custom_color("#123456", Some(-0.001))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#12345600"
    );
}

#[test]
fn branch_non_finite_negative_opacity_skips_append() {
    // Rust-only `is_finite` guard: f64::NEG_INFINITY * 255 = -inf → no
    // append ("#123456" unchanged). JS would append "-INFINITY" here
    // ((-inf).toString(16)); divergence recorded in FINDINGS — a UI
    // opacity input cannot produce non-finite values.
    assert_eq!(
        add_custom_color("#123456", Some(f64::NEG_INFINITY))
            .map(|value| value.color)
            .unwrap_or_default(),
        "#123456"
    );
}

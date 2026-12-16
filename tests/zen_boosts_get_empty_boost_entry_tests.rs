// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `getEmptyBoostEntry()` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:195` (Q0536): the PURE
// factory — the literal is written VERBATIM (19 members), fresh
// deeply-isolated objects per call. Probe pins
// (/tmp/opencode/b104_probe.js P1/P2; Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{get_empty_boost_entry, DEFAULT_BOOST_NAME};

/// The expected literal, member-for-member (probe P1).
fn expected_data() -> rewritten_rust::zen::boosts::EmptyBoostData {
    rewritten_rust::zen::boosts::EmptyBoostData {
        boost_name: "My Boost".to_string(),
        dot_angle_deg: 131.61,
        dot_pos: rewritten_rust::zen::boosts::DotPos { x: 0.76, y: 0.66 },
        dot_distance: 0.91,
        secondary_dot_angle_deg_delta: 55.0,
        secondary_dot_pos: rewritten_rust::zen::boosts::DotPos { x: 0.5, y: 0.81 },
        brightness: 0.5,
        saturation: 0.5,
        contrast: 0.75,
        font_family: String::new(),
        enable_color_boost: false,
        smart_invert: false,
        auto_theme: false,
        text_case_override: "none".to_string(),
        size_override: 1.0,
        zap_selectors: Vec::new(),
        focus_selectors: Vec::new(),
        custom_css: String::new(),
        change_was_made: false,
    }
}

#[test]
fn unit_literal_all_members() {
    // Probe P1: all nineteen observed members, member-for-member.
    let got = get_empty_boost_entry();
    assert_eq!(got.boost_data, expected_data());
}

#[test]
fn unit_string_defaults_verbatim() {
    // Probe P1: the string defaults — "My Boost" (:198), "none"
    // (:222), the empty strings (:214/:227).
    let d = get_empty_boost_entry().boost_data;
    assert_eq!(d.boost_name, DEFAULT_BOOST_NAME);
    assert_eq!(DEFAULT_BOOST_NAME, "My Boost");
    assert_eq!(d.text_case_override, "none");
    assert!(d.font_family.is_empty());
    assert!(d.custom_css.is_empty());
}

#[test]
fn edge_numeric_members_f64_exact() {
    // Probe P1: the numeric literals are f64-exact (JS numbers are
    // all f64; 55/1 are integer literals — f64-exact too).
    let d = get_empty_boost_entry().boost_data;
    assert_eq!(d.dot_angle_deg, 131.61);
    assert_eq!(d.dot_pos.x, 0.76);
    assert_eq!(d.dot_pos.y, 0.66);
    assert_eq!(d.dot_distance, 0.91);
    assert_eq!(d.secondary_dot_angle_deg_delta, 55.0);
    assert_eq!(d.secondary_dot_pos.x, 0.5);
    assert_eq!(d.secondary_dot_pos.y, 0.81);
    assert_eq!(d.brightness, 0.5);
    assert_eq!(d.saturation, 0.5);
    assert_eq!(d.contrast, 0.75);
    assert_eq!(d.size_override, 1.0);
}

#[test]
fn purity_fresh_deeply_isolated() {
    // Probe P2: mutation isolation — pushing into one call's arrays
    // leaves the other calls' entries untouched (fresh nested
    // objects per call; the create_domain_entry factory precedent).
    let mut first = get_empty_boost_entry();
    first.boost_data.zap_selectors.push("mutated".to_string());
    first.boost_data.dot_pos.x = 99.0;
    let second = get_empty_boost_entry();
    assert!(second.boost_data.zap_selectors.is_empty());
    assert_eq!(second.boost_data.dot_pos.x, 0.76);
    assert_eq!(second.boost_data, expected_data());
}

#[test]
fn family_pin_carrier_shape() {
    // The carrier holds EXACTLY the observed members (one outer
    // `boostData`, nineteen inner) — a manually constructed carrier
    // compares equal to the factory output (no fabricated members).
    let got = get_empty_boost_entry();
    let manual = rewritten_rust::zen::boosts::EmptyBoostEntry {
        boost_data: expected_data(),
    };
    assert_eq!(got, manual);
    assert_eq!(
        got.boost_data.zap_selectors.len() + got.boost_data.focus_selectors.len(),
        0
    );
    assert!(!got.boost_data.enable_color_boost);
    assert!(!got.boost_data.smart_invert);
    assert!(!got.boost_data.auto_theme);
    assert!(!got.boost_data.change_was_made);
}

#[test]
fn purity_repeated_calls_identical() {
    // Probe P2: repeated calls give EQUAL outputs (deep value
    // equality — the literal is deterministic).
    for _ in 0..3 {
        assert_eq!(get_empty_boost_entry().boost_data, expected_data());
    }
}

#[test]
fn security_thousand_calls_total() {
    // 1000 calls — total, no crash; every output equals the
    // literal, and each call's arrays stay independent.
    for _ in 0..1000 {
        let entry = get_empty_boost_entry();
        assert_eq!(entry.boost_data, expected_data());
    }
    let mut mutated = get_empty_boost_entry();
    mutated.boost_data.focus_selectors.push("x".to_string());
    let untouched = get_empty_boost_entry();
    assert!(untouched.boost_data.focus_selectors.is_empty());
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#parseCssColor(value)` —
// `src/zen/share/ZenShareManager.mjs:323` (Q2319 — size 13 —
// PRIVATE, PURE — БЕЗ швов): the hex-regex arm (3-digit
// expansion + parseInt ladder) OR the number-run arm
// (/\d+(\.\d+)?/g scan + slice(0,3) + length===3 guard).
// Citation: ZenShareManager.mjs:323 — the queue row Q2319
// (own line, exact, no range). Pins from probe
// b235_probe.js P1/P2 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::share::parse_css_color;

// --- in-test INDEPENDENT reference (different code structure:
// char-vec hex validation + manual pair math + direct f64 scan) --

fn ref_hex_digit(c: char) -> Option<u32> {
    match c {
        '0'..='9' => Some((c as u32).wrapping_sub('0' as u32)),
        'a'..='f' => Some((c as u32).wrapping_sub('a' as u32) + 10),
        'A'..='F' => Some((c as u32).wrapping_sub('A' as u32) + 10),
        _ => None,
    }
}

fn reference_parse_css(value: &str) -> Option<[f64; 3]> {
    let trimmed = value.trim();
    let bcs: Vec<char> = trimmed.chars().collect();
    if bcs.len() >= 4 && bcs[0] == '#' {
        let rest = &bcs[1..];
        let ok_len = rest.len() == 3 || rest.len() == 6;
        let ok_chars = rest.iter().all(|c| ref_hex_digit(*c).is_some());
        if ok_len && ok_chars {
            let mut full: Vec<char> = Vec::new();
            if rest.len() == 3 {
                for ch in rest {
                    full.push(*ch);
                    full.push(*ch);
                }
            } else {
                full.extend_from_slice(rest);
            }
            let pair_val = |hi: char, lo: char| -> f64 {
                (ref_hex_digit(hi).unwrap_or(0) * 16 + ref_hex_digit(lo).unwrap_or(0)) as f64
            };
            return Some([
                pair_val(full[0], full[1]),
                pair_val(full[2], full[3]),
                pair_val(full[4], full[5]),
            ]);
        }
    }
    // number-run arm — independent scan (parse-during-scan).
    let chars: Vec<char> = value.chars().collect();
    let mut nums: Vec<f64> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let mut s = String::new();
            while i < chars.len() && chars[i].is_ascii_digit() {
                s.push(chars[i]);
                i += 1;
            }
            if i + 1 < chars.len() && chars[i] == '.' && chars[i + 1].is_ascii_digit() {
                s.push('.');
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    s.push(chars[i]);
                    i += 1;
                }
            }
            nums.push(s.parse::<f64>().unwrap_or(0.0));
        } else {
            i += 1;
        }
    }
    if nums.len() >= 3 {
        Some([nums[0], nums[1], nums[2]])
    } else {
        None
    }
}

#[test]
fn unit_reference_matrix() {
    // The port answers equal the independent reference on the
    // full input matrix (hex3/hex6/mixed/trim/rgb/floats/guards).
    let matrix = [
        "#abc",
        "#ABC",
        "#f09",
        "#AABBCC",
        "#aBcDeF",
        "  #ff00aa  ",
        "#000000",
        "#FFFFFF",
        "rgb(12, 34, 56)",
        "1.5 2.5 3.5",
        "rgb(12, 34)",
        "42px",
        "no digits here",
        "#ggg123",
        "#12345",
        "",
        "#",
        "#1234567",
        "12.34.56",
        "12.34.56.78.90",
        "1 2 3 4 5",
        "12.",
    ];
    for input in matrix {
        assert_eq!(
            parse_css_color(input),
            reference_parse_css(input),
            "input {input:?}"
        );
    }
}

#[test]
fn hex3_expansion() {
    // The 3-digit arm: every char DOUBLED before the pair math
    // («abc» → «aabbcc» → [170,187,204]; «f09» → [255,0,153]).
    assert_eq!(parse_css_color("#abc"), Some([170.0, 187.0, 204.0]));
    assert_eq!(parse_css_color("#f09"), Some([255.0, 0.0, 153.0]));
}

#[test]
fn hex6_case_insensitive() {
    // The /i-flag mirror: A-F fold into the hex classes
    // («AABBCC» → [170,187,204]; «aBcDeF» → [171,205,239]).
    assert_eq!(parse_css_color("#AABBCC"), Some([170.0, 187.0, 204.0]));
    assert_eq!(parse_css_color("#aBcDeF"), Some([171.0, 205.0, 239.0]));
}

#[test]
fn trim_arm() {
    // The trim leg: surrounding whitespace flows into the hex
    // match («  #ff00aa  » → [255,0,170]).
    assert_eq!(parse_css_color("  #ff00aa  "), Some([255.0, 0.0, 170.0]));
    assert_eq!(parse_css_color("\t#a1b2c3\t"), Some([161.0, 178.0, 195.0]));
}

#[test]
fn numbers_arm() {
    // The number-run arm: digit series parsed as f64
    // («rgb(12, 34, 56)» → [12,34,56]; «1.5 2.5 3.5» → floats).
    assert_eq!(parse_css_color("rgb(12, 34, 56)"), Some([12.0, 34.0, 56.0]));
    assert_eq!(parse_css_color("1.5 2.5 3.5"), Some([1.5, 2.5, 3.5]));
    assert_eq!(
        parse_css_color("hsl(120, 50%, 50%)"),
        Some([120.0, 50.0, 50.0])
    );
}

#[test]
fn first_three_slice() {
    // The slice(0,3) semantics: FIVE runs → the FIRST three win
    // («1 2 3 4 5» → [1,2,3]).
    assert_eq!(parse_css_color("1 2 3 4 5"), Some([1.0, 2.0, 3.0]));
}

#[test]
fn guard_matrix() {
    // The guards: 1-2 runs → None; no digits → None; bad/short
    // hex → None; empty/hash-only → None.
    assert_eq!(parse_css_color("rgb(12, 34)"), None);
    assert_eq!(parse_css_color("42px"), None);
    assert_eq!(parse_css_color("no digits here"), None);
    assert_eq!(parse_css_color("#ggg123"), None);
    assert_eq!(parse_css_color("#12345"), None);
    assert_eq!(parse_css_color(""), None);
    assert_eq!(parse_css_color("#"), None);
    assert_eq!(parse_css_color("#1234567"), None);
}

#[test]
fn dotted_runs() {
    // The (\\.+\\d+)? group: the dot joins ONLY with a digit
    // tail — «12.34.56» gives 2 runs → None; «12.34.56.78.90»
    // gives 3 runs → the first three; «12.» gives 1 run → None.
    assert_eq!(parse_css_color("12.34.56"), None);
    assert_eq!(
        parse_css_color("12.34.56.78.90"),
        Some([12.34, 56.78, 90.0])
    );
    assert_eq!(parse_css_color("12."), None);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — hex + number arms stable (no drift).
    for i in 0..1000u64 {
        let hex_in = format!("#{:03x}", (i * 7919) % 4096);
        let a = parse_css_color(&hex_in);
        assert!(a.is_some(), "iteration {i}: {hex_in}");
        assert_eq!(a, parse_css_color(&hex_in), "iteration {i}");
        let num_in = format!("{} {} {}", i, i + 1, i + 2);
        assert_eq!(
            parse_css_color(&num_in),
            Some([i as f64, (i + 1) as f64, (i + 2) as f64]),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // 4096-char inputs + boundary hex values.
    let a_only = "a".repeat(4096);
    assert_eq!(parse_css_color(&a_only), None);
    let digits = "9".repeat(4096);
    assert_eq!(parse_css_color(&digits), None);
    let mixed = format!("1 2 3{}", "x".repeat(4093));
    assert_eq!(parse_css_color(&mixed), Some([1.0, 2.0, 3.0]));
    assert_eq!(parse_css_color("#ffffff"), Some([255.0, 255.0, 255.0]));
    assert_eq!(parse_css_color("#000000"), Some([0.0, 0.0, 0.0]));
    let big_hex = format!("#{}", "abcdef".repeat(100));
    assert_eq!(parse_css_color(&big_hex), None);
}

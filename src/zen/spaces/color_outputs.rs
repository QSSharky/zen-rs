// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust port; no original code copied.

//! Color-output family of `ZenGradientGenerator.mjs` (B087 cluster Q2424,
//! Q2485, Q2487, Q2488, Q2477): colour values in the representations the UI
//! consumes — the HSB→RGB and hex→RGB converters, the title text-colour
//! pair, the toolbar text-style string and the browser-background string.
//! All five are pure (queue columns dom=no ffi=no, easy=yes); the family
//! spans a method (`hsbToRgb` :806), a method (`hexToRgb` :1932), two
//! methods (`titleColors` :1966, `toolbarTextStyles` :1975) and a named
//! arrow const (`getBrowserBg` :1782 — a DEFINITION, not a lambda call
//! site). Deps are all DONE: `blend_colors` + `js_round` (B084), the
//! constants are file-head pins. JS builtin semantics (`%` fmod sign,
//! `Math.round` ties, `parseInt` base-16 rules, `String(-0)`, template
//! interpolation) pinned by local host-language probes (Node v24, NOT
//! original-code runs).

use super::color_compositing::{blend_colors, js_round};

/// `kTextOpacity` (`ZenGradientGenerator.mjs:12`).
pub const K_TEXT_OPACITY: f64 = 0.9;

/// `kTextTint` (`ZenGradientGenerator.mjs:13`). The blends consume
/// `K_TEXT_TINT * 100.0` as an EXPRESSION (probe: exactly `12.0` in IEEE —
/// `0.12 * 100` rounds to 12, the 2e-16 residue is far below the half-ulp
/// of 12).
pub const K_TEXT_TINT: f64 = 0.12;

/// The single CSS custom-property key of the `toolbarTextStyles` result
/// map (`ZenGradientGenerator.mjs:1975`). The Rust seam collapses the
/// one-entry `{ "--toolbox-textcolor": value }` map to its value string;
/// the key is exported so callers rebuild the map.
pub const TOOLBOX_TEXT_COLOR: &str = "--toolbox-textcolor";

/// `hsbToRgb` (`ZenGradientGenerator.mjs:806`, Q2424): HSB → 8-bit RGB
/// triple via the six-entry sector table, then `[r + m, g + m, b + m]`
/// each `Math.round(v * 255)` (the B084 `js_round`: ties toward +∞).
/// PROBE-PINNED QUIRKS (mirrored, NOT fixed):
/// - `x` uses the RAW hue — `(hue / 60) % 2` keeps the fmod sign of the
///   dividend — while `sector` uses the NORMALISED hue
///   `((hue % 360) + 360) % 360`. For negative hue the two disagree:
///   (-90, 1, 1) → [-382, 0, 255] (x = −1.5, NO clamp; the caller at :800
///   clamps with Math.min/max), (-30, 1, 1) → [255, 0, -127] (tie −127.5 →
///   −127 toward +∞), (-450, 1, 1) → [-382, 0, 255].
/// - No clamping anywhere: (0, 2, 1) → [255, -255, -255] (c = 2),
///   (0, 1, 2) → [510, 0, 0] (brightness > 1).
/// - (0, 0.5, 0.5) → [128, 64, 64]: 0.5·255 = 127.5 ties toward +∞ → 128.
/// - (1, 1, 1) → [255, 4, 0]: x = 1·(1 − |1/60 − 1|) = 1/60 → 4.25 → 4.
/// - Wrap/absorption: (360, 1, 1) → [255, 0, 0]; (450, 1, 1) → [128, 255, 0]
///   (sector from 90, x from raw 450: 7.5 % 2 = 1.5); (−1e−16, 1, 1) →
///   [255, 0, 0] (360 − 1e−16 ABSORBS to 360.0, ulp(360) ≈ 5.7e−14).
/// - (1e308, 1, 1) → [0, 0, 255]: fmod results are IEEE-deterministic —
///   identical bits in V8 and Rust.
/// - NaN/±Inf hue SEAM: JS computes sector NaN → `table[NaN]` = undefined
///   → destructuring THROWS `TypeError: undefined is not iterable` (probe).
///   Rust cannot throw (no panics allowed) → the seam returns `[NaN; 3]`
///   (QUESTIONS.md B087 entry). NaN SATURATION/brightness does NOT throw
///   (sector stays valid): (0, NaN, 1) → [NaN, NaN, NaN] — IEEE mirrors.
pub fn hsb_to_rgb(hue: f64, saturation: f64, brightness: f64) -> [f64; 3] {
    if !hue.is_finite() {
        return [f64::NAN; 3];
    }
    let c = brightness * saturation;
    let x = c * (1.0 - (((hue / 60.0) % 2.0) - 1.0).abs());
    let m = brightness - c;
    // Finite hue: normalised value in [0, 360) → floor in [0, 6) → safe.
    let sector = ((((hue % 360.0) + 360.0) % 360.0) / 60.0).floor() as usize % 6;
    let table = [
        [c, x, 0.0],
        [x, c, 0.0],
        [0.0, c, x],
        [0.0, x, c],
        [x, 0.0, c],
        [c, 0.0, x],
    ];
    let [r, g, b] = table[sector];
    [
        js_round((r + m) * 255.0),
        js_round((g + m) * 255.0),
        js_round((b + m) * 255.0),
    ]
}

/// JS `parseInt(s, 16)` semantics (probe pins: `parseInt("  1f", 16)` = 31
/// — leading whitespace skipped; `parseInt("-ff", 16)` = −255 — sign;
/// `parseInt("ffg", 16)` = 255 — LONGEST valid prefix; `parseInt("0x", 16)`
/// = NaN — prefix without digits; `parseInt("", 16)` = `parseInt(" ", 16)`
/// = NaN — no digits). Whitespace set: SP, TAB, LF, CR, VT, FF, NBSP (the
/// common JS WhiteSpace subset; hex inputs are ASCII in domain). Base-16
/// `0x`/`0X` prefix consumed before digits. Accumulation `v * 16 + d` is
/// exact for ≤ 15 digits (domain: ≤ 2-char slices). Zero valid digits →
/// NaN (NOT ±0). Distinct contract from `tab_switch::js_parse_int`
/// (Option→i64, no radix-16 quirks) — not an alias.
fn js_parse_int_base16(s: &str) -> f64 {
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() && is_js_whitespace(chars[i]) {
        i += 1;
    }
    let mut sign = 1.0;
    if i < chars.len() && (chars[i] == '+' || chars[i] == '-') {
        if chars[i] == '-' {
            sign = -1.0;
        }
        i += 1;
    }
    if i + 1 < chars.len() && chars[i] == '0' && (chars[i + 1] == 'x' || chars[i + 1] == 'X') {
        i += 2;
    }
    let mut value = 0.0;
    let mut digits = 0;
    while i < chars.len() {
        match chars[i].to_digit(16) {
            Some(d) => {
                value = value * 16.0 + f64::from(d);
                digits += 1;
                i += 1;
            }
            None => break,
        }
    }
    if digits == 0 {
        f64::NAN
    } else {
        sign * value
    }
}

fn is_js_whitespace(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{0b}' | '\u{0c}' | '\u{a0}')
}

/// `hexToRgb` (`ZenGradientGenerator.mjs:1932`, Q2485): optional `#`,
/// 3-digit shorthand EXPANSION (each char doubled), then three
/// `parseInt(slice, 16)` components from `substring(0, 2)` / `(2, 4)` /
/// `(4, 6)`. PROBE-PINNED QUIRKS (mirrored, NOT fixed):
/// - Standard: '#ff8800' → [255, 136, 0]; no-# works; case-insensitive
///   digits ('#F80' = '#f80' → [255, 136, 0]; '#AbCdEf' → [171, 205, 239]).
/// - 3-digit expansion: '#F80' → 'F80' → 'FF8800'; BUT the length check is
///   on the POST-# string, so ANY 3-char residue expands — '#ab ' (trailing
///   space!) → 'aabb  ' → [170, 187, NaN] (probe: 170, NOT 171 — 'aa').
/// - Short/odd lengths: '#12' → [18, NaN, NaN]; '#1a' → [26, NaN, NaN];
///   '#a' → [10, NaN, NaN]; '#12345' → [18, 52, 5] (the 5th char parses
///   alone); '#' and '' → [NaN, NaN, NaN]; '#gg' → [NaN, NaN, NaN].
/// - parseInt quirks inside components: '# 1' → [1, NaN, NaN] (whitespace
///   skipped); '#-1' → [-1, NaN, NaN]; '#+1' → [1, NaN, NaN]; '#0x1234' →
///   [NaN, 18, 52] ('0x' prefix, no digits → NaN); '#1g2345' → [1, 35, 69]
///   (longest prefix '1g' → 1); '#  ab' → [NaN, 171, NaN]; '#F8O' →
///   [255, 136, NaN] (expansion 'FF88OO', 'OO' non-hex).
/// - Seam limit: JS string length/substring are UTF-16 code units; Rust
///   counts chars (code points). Identical for the ASCII hex domain;
///   astral-plane input is out of domain.
pub fn hex_to_rgb(hex: &str) -> [f64; 3] {
    let mut chars: Vec<char> = if hex.starts_with('#') {
        hex.chars().skip(1).collect()
    } else {
        hex.chars().collect()
    };
    if chars.len() == 3 {
        let mut expanded = Vec::with_capacity(6);
        for ch in &chars {
            expanded.push(*ch);
            expanded.push(*ch);
        }
        chars = expanded;
    }
    // JS `substring(from, from + 2)` CLAMPS to the string end (and yields
    // "" when `from` is past it): a plain `get(from..from + 2)` would
    // return None for the over-long range instead of the tail.
    let component = |from: usize| -> String {
        if from >= chars.len() {
            return String::new();
        }
        let end = (from + 2).min(chars.len());
        chars[from..end].iter().collect()
    };
    [
        js_parse_int_base16(&component(0)),
        js_parse_int_base16(&component(2)),
        js_parse_int_base16(&component(4)),
    ]
}

/// The `titleColors` result object (`ZenGradientGenerator.mjs:1966`):
/// JS `{ light, dark }` RGB triples — a struct seam for the object.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TitleColors {
    pub light: [f64; 3],
    pub dark: [f64; 3],
}

/// `titleColors` (`ZenGradientGenerator.mjs:1966`, Q2487): the accent
/// tinted toward black (light-mode text) and toward white (dark-mode text)
/// via the B084 `blend_colors` at weight `kTextTint * 100` (probe: exactly
/// 12.0 — see `K_TEXT_TINT`). PROBE PINS: [255, 128, 0] → light [31, 15, 0]
/// (255·0.12 = 30.599999999999998 → 31; 128·0.12 = 15.36 → 15; 0 → 0),
/// dark [255, 240, 224] (15.36 + 224.4 = 239.76 → 240; 224.4 → 224);
/// [0, 0, 0] → light [0, 0, 0], dark [224, 224, 224]; [255, 255, 255] →
/// light [31, 31, 31], dark [255, 255, 255]; [128, 128, 128] → [15, 15, 15]
/// / [240, 240, 240]; [30, 60, 90] → light [4, 7, 11], dark [228, 232, 235].
/// `blend_colors` p = weight of rgb1 (B084): p = 0.12 here, so light =
/// 12% accent + 88% black, dark = 12% accent + 88% white.
pub fn title_colors(accent_color: [f64; 3]) -> TitleColors {
    TitleColors {
        light: blend_colors(accent_color, [0.0, 0.0, 0.0], K_TEXT_TINT * 100.0),
        dark: blend_colors(accent_color, [255.0, 255.0, 255.0], K_TEXT_TINT * 100.0),
    }
}

/// JS `String(n)` rendering for the integer-valued blend components:
/// integer digits (Rust `Display` matches for integer-valued f64 — probe:
/// `String(31)` = "31"); NEGATIVE ZERO renders as `0` (JS `String(-0)` =
/// "0", probe) where Rust `Display` would emit `-0`. Domain: blend
/// outputs are integer-valued (js_round) and in `[0, 255]` for accent
/// inputs in `[0, 255]`; the zero-normalisation also covers a `[-0.5, 0)`
/// rounding residue should an out-of-domain negative accent sneak in.
fn js_component(x: f64) -> String {
    if x == 0.0 {
        "0".to_string()
    } else {
        format!("{}", x)
    }
}

/// `toolbarTextStyles` (`ZenGradientGenerator.mjs:1975`, Q2488): the
/// toolbar text colour as the CSS template
/// `` `rgba(${r}, ${g}, ${b}, ${kTextOpacity})` `` over the SELECTED
/// (`isDarkMode`) half of `titleColors`. Seam: the JS one-entry map
/// `{ "--toolbox-textcolor": value }` collapses to the value string; the
/// key is the exported `TOOLBOX_TEXT_COLOR`. PROBE PINS: ([255, 128, 0],
/// false) → "rgba(31, 15, 0, 0.9)"; ([255, 128, 0], true) → "rgba(255,
/// 240, 224, 0.9)"; ([0, 0, 0], false) → "rgba(0, 0, 0, 0.9)"; ([0, 0, 0],
/// true) → "rgba(224, 224, 224, 0.9)"; ([30, 60, 90], false) → "rgba(4, 7,
/// 11, 0.9)"; ([255, 255, 255], true) → "rgba(255, 255, 255, 0.9)".
/// `String(0.9)` = "0.9" (probe) = Rust `Display` — the opacity renders
/// identically in both hosts.
pub fn toolbar_text_styles(accent_color: [f64; 3], is_dark_mode: bool) -> String {
    let titles = title_colors(accent_color);
    let [r, g, b] = if is_dark_mode {
        titles.dark
    } else {
        titles.light
    };
    format!(
        "rgba({}, {}, {}, {})",
        js_component(r),
        js_component(g),
        js_component(b),
        K_TEXT_OPACITY
    )
}

/// `getBrowserBg` (`ZenGradientGenerator.mjs:1782`, Q2477): the named
/// arrow const inside the gradient/base decision — the browser background
/// string. Seam parameters stand in for the closure captures:
/// `can_be_transparent` ← `this.canBeTransparent` (class getter; callers
/// compose it from `paint_pipeline::can_be_transparent(is_mica,
/// transparency)`, B085), `is_dark_mode` ← `this.isDarkMode` (B083
/// theme-values domain), `platform` ← `AppConstants.platform` (compared
/// with `=== "linux"` — CASE-SENSITIVE, probe: "LINUX" → "transparent").
/// STRINGS VERBATIM (probe pins): transparent+dark → "rgba(0, 0, 0, 0.4)";
/// transparent+light+linux → "rgba(255, 255, 255, 0.4)" (gh-15334: Linux
/// lacks the compositor material macOS vibrancy / Windows Mica provide, so
/// a fully transparent light theme would leave dark UI text unreadable);
/// transparent+light+other → "transparent"; opaque+dark → "#131313";
/// opaque+light → "#e9e9e9".
pub fn get_browser_bg(
    can_be_transparent: bool,
    is_dark_mode: bool,
    platform: &str,
) -> &'static str {
    if can_be_transparent {
        if is_dark_mode {
            return "rgba(0, 0, 0, 0.4)";
        }
        return if platform == "linux" {
            "rgba(255, 255, 255, 0.4)"
        } else {
            "transparent"
        };
    }
    if is_dark_mode {
        "#131313"
    } else {
        "#e9e9e9"
    }
}

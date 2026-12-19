// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room readers for Arc browser migration data — the five small
//! module-private free functions of `src/zen/migration/ZenMigrationUtils.sys.mjs`
//! that read Arc's profile marker, space title, space icon, color shapes
//! and the brightest channel of a color triple. All five are free
//! functions of the original module (the file's only export is the
//! `ZenMigrationUtils` singleton, `:729`); observed in-file call sites:
//! `:202` (arcColor), `:369`/`:385` (arcProfileId), `:386`
//! (arcSpaceTitle), `:387` (arcSpaceIcon), `:232` (colorBrightness,
//! inside spaceThemeFromArc — Q1967, B390). No DOM, no FFI, no host
//! state — every input is plain data carried by an injected carrier
//! struct.
//!
//! B390 EXTENSION: the theme PAIR arcSpaceTheme (Q1964) +
//! spaceThemeFromArc (Q1967) join the file — the connected pair (the
//! arcSpaceTheme output rides as the spaceThemeFromArc input; the
//! call sites :388/:620/:640 name-only). They diverge from the five
//! carriers deliberately: the Arc window-theme tree is DYNAMIC (the
//! visit fallback walks arbitrary nesting), so the pair rides
//! `serde_json::Value` (the sync-house precedent — record.rs/model.rs)
//! instead of fixed carriers; the kMinSpaceOpacity platform constant
//! (AppConstants FFI) rides HOST-EXTRACTED.

use serde_json::Value;

/// Observed default profile directory name (`kArcDefaultProfile`,
/// `ZenMigrationUtils.sys.mjs:54`: `const kArcDefaultProfile = "Default";`).
const ARC_DEFAULT_PROFILE: &str = "Default";

/// Observed default personal space id (`kArcDefaultSpaceId`,
/// `ZenMigrationUtils.sys.mjs:39`).
const ARC_DEFAULT_SPACE_ID: &str = "thebrowser.company.defaultPersonalSpaceID";

/// Observed fallback title for the default personal space
/// (`ZenMigrationUtils.sys.mjs:123`: `? "Personal" : ...`).
const PERSONAL_SPACE_TITLE: &str = "Personal";

/// Carrier for the Arc profile `marker` object read by `arcProfileId`.
///
/// Observation (`ZenMigrationUtils.sys.mjs:104-117`): doc "The Chromium
/// profile directory an Arc profile marker refers to. Arc writes
/// `{ default: {} }` for its main profile and
/// `{ custom: { _0: { directoryBasename } } }` for the others."; the read is
/// `marker?.custom?._0?.directoryBasename`. `ArcCustomProfile` represents
/// the `_0` slot (the first custom profile); `custom: None` covers both
/// "no custom map" and "no `_0` key" — observationally identical at this
/// position (both fall through to the default). The `default: {}` main
/// profile shape has no members read here — nothing fabricated. The JS
/// `typeof directory === "string"` guard is pinned by the carrier types
/// (`Option<String>`); non-string values are not representable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcProfileMarker {
    /// Observed member `custom` (the `{ _0: { directoryBasename } }` map;
    /// `None` when absent or without the `_0` key).
    pub custom: Option<ArcCustomProfile>,
}

/// Carrier for the `_0` slot of the Arc `custom` profile map.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcCustomProfile {
    /// Observed member `directoryBasename` (the Chromium profile directory
    /// name; `None` when absent or non-string).
    pub directory_basename: Option<String>,
}

/// Clean-room `arcProfileId(marker)`. Original `src/zen/migration/ZenMigrationUtils.sys.mjs:112-117` (Q1960)
/// details: archive/FINDINGS_batches_B033.md.
pub fn arc_profile_id(marker: &ArcProfileMarker) -> String {
    match marker
        .custom
        .as_ref()
        .and_then(|custom| custom.directory_basename.as_deref())
    {
        Some(directory) if !directory.is_empty() => directory.to_string(),
        _ => ARC_DEFAULT_PROFILE.to_string(),
    }
}

/// Carrier for the Arc `space` object read by `arcSpaceTitle`.
///
/// Observation (`ZenMigrationUtils.sys.mjs:119-124`): members `title`
/// (read twice: `typeof space.title === "string" && space.title.trim()` —
/// a non-string title falls through) and `id` (compared `===` against
/// `kArcDefaultSpaceId`). The `typeof` guards are pinned by the carrier
/// types (`Option<String>` / `String`); non-string values are not
/// representable. Observed caller: `:386` (`title: arcSpaceTitle(space,
/// plan.spaces.length)`) — a separate position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcSpace {
    /// Observed member `title` (`None` when absent or non-string).
    pub title: Option<String>,
    /// Observed member `id`.
    pub id: String,
}

/// Clean-room `arcSpaceTitle(space, index)`. Original `src/zen/migration/ZenMigrationUtils.sys.mjs:119-124` (Q1961)
/// details: FUNCTIONS.md (arc_space_title).
pub fn arc_space_title(space: &ArcSpace, index: usize) -> String {
    if let Some(title) = space.title.as_deref() {
        let trimmed = title.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if space.id == ARC_DEFAULT_SPACE_ID {
        PERSONAL_SPACE_TITLE.to_string()
    } else {
        format!("Space {}", (index as u128) + 1)
    }
}

/// Carrier for the `customInfo.iconType` chain read by `arcSpaceIcon`.
///
/// Observation (`ZenMigrationUtils.sys.mjs:126-137`): the read chain is
/// `space.customInfo?.iconType`; members `emoji_v2` (truthiness-checked
/// non-empty string) and `emoji` (guarded by `Number.isInteger`). The
/// `typeof`/`Number.isInteger` guards are pinned by the carrier types
/// (`Option<String>` / `Option<i64>`); fractional or huge-JS-number values
/// are not representable. `emoji` is an emoji code point (observed usage:
/// Arc icon data). Observed caller: `:387` (`icon: arcSpaceIcon(space)`) —
/// a separate position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcIconType {
    /// Observed member `emoji_v2` (a string icon; `None` when absent or
    /// non-string).
    pub emoji_v2: Option<String>,
    /// Observed member `emoji` (an integer code point; `None` when absent
    /// or non-integer).
    pub emoji: Option<i64>,
}

/// Carrier for the `customInfo` object of an Arc space.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcCustomInfo {
    /// Observed member `iconType` (`None` when absent or non-object; the
    /// `?.` chain at `:127` makes a missing link observationally identical
    /// to a nullish `iconType`).
    pub icon_type: Option<ArcIconType>,
}

/// Carrier for the Arc `space` object read by `arcSpaceIcon`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArcSpaceIconSource {
    /// Observed member `customInfo` (`None` when absent or non-object).
    pub custom_info: Option<ArcCustomInfo>,
}

/// Clean-room `arcSpaceIcon(space)`. Original `src/zen/migration/ZenMigrationUtils.sys.mjs:126-137` (Q1962)
/// details: FUNCTIONS.md (arc_space_icon).
pub fn arc_space_icon(space: &ArcSpaceIconSource) -> Option<String> {
    let icon_type = space
        .custom_info
        .as_ref()
        .and_then(|custom_info| custom_info.icon_type.as_ref());
    let icon_type = match icon_type {
        Some(icon_type) => icon_type,
        None => return None,
    };
    if let Some(emoji_v2) = icon_type.emoji_v2.as_deref().filter(|s| !s.is_empty()) {
        return Some(emoji_v2.to_string());
    }
    if let Some(emoji) = icon_type.emoji {
        // `Number.isInteger` is pinned by the i64 carrier; the range check
        // models `String.fromCodePoint`'s RangeError for values outside
        // `0..=0x10FFFF` (including negatives), caught at `:134`.
        if (0..=0x10FFFF).contains(&emoji) {
            return char::from_u32(emoji as u32).map(|c| c.to_string());
        }
    }
    None
}

/// Carrier for the Arc `color` object read by `arcColor`.
///
/// Observation (`ZenMigrationUtils.sys.mjs:139-158`): doc "An Arc color."
/// `@returns {number[]|null} 8-bit [r, g, b], or null for a missing or fully
/// transparent color.`; members `red`, `green`, `blue` (each guarded by
/// `typeof value === "number"` — which admits `NaN` and `±Infinity`) and
/// `alpha` (guarded the same way; `<= 0` yields `null`). The `typeof`
/// guards are pinned by the carrier types (`Option<f64>`); non-number
/// values (including strings and missing members) are `None`. Observed
/// caller: `:202` (`const color = arcColor(candidate);`) — a separate
/// position.
#[derive(Clone, Debug, PartialEq)]
pub struct ArcColor {
    /// Observed member `red` (`None` when absent or non-number).
    pub red: Option<f64>,
    /// Observed member `green` (`None` when absent or non-number).
    pub green: Option<f64>,
    /// Observed member `blue` (`None` when absent or non-number).
    pub blue: Option<f64>,
    /// Observed member `alpha` (`None` when absent or non-number; an
    /// absent alpha does not null the result — `:152` checks
    /// `typeof color.alpha === "number"` first).
    pub alpha: Option<f64>,
}

/// Clean-room `arcColor(color)`. Original `src/zen/migration/ZenMigrationUtils.sys.mjs:144-158`: a falsy (Q1885)
/// details: archive/FINDINGS_batches_B033.md.
pub fn arc_color(color: Option<&ArcColor>) -> Option<[f64; 3]> {
    let color = match color {
        Some(color) => color,
        None => return None,
    };
    let (red, green, blue) = match (color.red, color.green, color.blue) {
        (Some(red), Some(green), Some(blue)) => (red, green, blue),
        _ => return None,
    };
    if let Some(alpha) = color.alpha {
        if alpha <= 0.0 {
            return None;
        }
    }
    Some([
        (red.clamp(0.0, 1.0) * 255.0).round(),
        (green.clamp(0.0, 1.0) * 255.0).round(),
        (blue.clamp(0.0, 1.0) * 255.0).round(),
    ])
}

/// Clean-room port of `colorBrightness` (`ZenMigrationUtils.sys.mjs:221-223`, Q1966)
/// details: archive/FUNCTIONS_modules_B051.md.
#[must_use]
pub fn color_brightness(rgb: [f64; 3]) -> u8 {
    let brightest = rgb[0].max(rgb[1]).max(rgb[2]);
    ((brightest / 255.0) * 100.0 + 0.5).floor() as u8
}

// --- Q1964: arcSpaceTheme (ZenMigrationUtils.sys.mjs:168) ---

// JS: const kMaxTreeDepth = 32;   (ZenMigrationUtils.sys.mjs:41)
const K_MAX_TREE_DEPTH: usize = 32;
// JS: const kMaxSpaceColors = 3;   (ZenMigrationUtils.sys.mjs:52)
const K_MAX_SPACE_COLORS: usize = 3;
// JS: const kArcTextures = { grain: "grain", sand: "sand", denim:
//     "denim", tweed: "tweed" };   (ZenMigrationUtils.sys.mjs:46-51) —
// the map is IDENTITY (the values equal the keys); it rides as pairs
// (the `in` check of arcSpaceTheme + the lookup of spaceThemeFromArc).
const K_ARC_TEXTURES: [(&str, &str); 4] = [
    ("grain", "grain"),
    ("sand", "sand"),
    ("denim", "denim"),
    ("tweed", "tweed"),
];

/// The arcSpaceTheme result — the JS
/// `{colors, intensity, noise, overlay}` shape (the :169 initial
/// object; the null legs ride `None`).
#[derive(Clone, Debug, PartialEq)]
pub struct ArcThemeResult {
    /// Up to kMaxSpaceColors `[r, g, b]` triples in 0-255 (the first
    /// one primary — the spaceThemeFromArc consumer contract).
    pub colors: Vec<[f64; 3]>,
    /// The intensity factor (`None` = the null leg — absent or a
    /// non-number typeof gate).
    pub intensity: Option<f64>,
    /// The noise factor (`None` = the null leg).
    pub noise: Option<f64>,
    /// The overlay texture key (`None` = absent or not a kArcTextures
    /// key).
    pub overlay: Option<String>,
}

/// JS truthiness over a `serde_json::Value` (the B383 falsy-gate
/// precedent, scoped to the Value domain): Null/Bool(false)/Number(0
/// or NaN)/String("") falsy; Object/Array ALWAYS truthy (the NaN leg
/// is unrepresentable in parsed JSON — belt-and-braces).
fn js_value_truthy(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| !x.is_nan() && x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(_) | Value::Object(_) => true,
    }
}

/// The visit fallback walk (`ZenMigrationUtils.sys.mjs:186-198`) —
/// DFS over the Value tree with the depth cap. The `in`-presence push
/// rides `.get(...).is_some()` (the typeof filter rides LATER — the
/// arc_color carrier conversion; the push/typeof split is pinned by
/// probe P9). The Object.values ORDER divergence (serde_json
/// BTreeMap sorted vs JS insertion order) is RECORDED — the realistic
/// domain finds the color nodes via the blended* branches first (the
/// fallback is the defensive heuristic for unknown shapes).
fn visit_arc_tree<'a>(node: &'a Value, depth: usize, candidates: &mut Vec<&'a Value>) {
    // JS :187 — if (!node || typeof node !== "object" || depth >
    //     kMaxTreeDepth) { return; } — the falsy leg (Null; the
    // children are always present in the recursion) + the typeof leg
    // (String/Number/Bool — Object AND Array PASS — typeof [] ===
    // "object") + the depth cap (checked BEFORE the push — probe
    // P8/P8b).
    if node.is_null() || !(node.is_object() || node.is_array()) || depth > K_MAX_TREE_DEPTH {
        return;
    }
    // JS :190-193 — if ("red" in node && "green" in node && "blue" in
    //     node) { candidates.push(node); return; } — the `in`
    //     PRESENCE (the type-blind check; a non-numeric member rides
    //     the LATER typeof filter — probe P9); the Array `in` legs
    //     ride false (the get on an Array -> None).
    if node.get("red").is_some() && node.get("green").is_some() && node.get("blue").is_some() {
        candidates.push(node);
        return;
    }
    // JS :194-196 — for (const value of Array.isArray(node) ? node :
    //     Object.values(node)) { visit(value, depth + 1); } — the
    //     children walk (the ORDER divergence RECORDED above).
    let children: Vec<&Value> = if let Some(arr) = node.as_array() {
        arr.iter().collect()
    } else if let Some(obj) = node.as_object() {
        obj.values().collect()
    } else {
        // Structurally unreachable (the gate above admits Object and
        // Array only) — the conservative empty answer.
        Vec::new()
    };
    for child in children {
        visit_arc_tree(child, depth + 1, candidates);
    }
}

/// Clean-room port: the Arc window-theme extractor
/// (`#...` — NO: a MODULE-level function
/// `arcSpaceTheme(space)`, `src/zen/migration/ZenMigrationUtils.sys.mjs:168-219`,
/// Q1964 — size 52; the POOL-FILTER RECONSIDERATION #7 pair: the
/// connected theme pair with spaceThemeFromArc Q1967 — the output of
/// this fn rides as the input of that one; the call sites :388/:620/:640
/// name-only). DOMAIN (RECORDED — QUESTIONS B390): the 8-hop ?.-chain
/// (`space.customInfo?.windowTheme?.background?.single?._0?.style?.color?._0`,
/// :170-171) rides `serde_json::Value` gets (the sync-house precedent
/// — full fidelity vs the fixed-carrier style of the five readers:
/// the theme tree is DYNAMIC). The `space` param rides `&Value` (the
/// caller :388 passes an Arc space object; the null-space TypeError
/// leg diverges — the port answers the default; RECORDED). QUIRKS
/// (probe b390_probe.js 23/23 — Node v24 host-language
/// reimplementation): (1) the gate :172-174 — the falsy leg (None =
/// undefined; Some(Null) = JS null — falsy) + the typeof leg
/// (String/Number/Bool -> default; Object AND Array PASS — probes
/// P1/P2/P2b/P11/P19); (2) the blendedSingleColor leg :177-180 —
/// the truthy gate + the `_0` wrapper + the FOLD (the undefined color
/// element contributes nothing — probe P3); (3) the blendedGradient
/// leg :181-184 — baseColors THEN overlayColors (the order) + the
/// ?? null/absent legs + the FOLD (the non-array spread legs — the
/// TypeError/chars — fold to empty; the realistic domain: arrays —
/// probe P4); (4) the visit fallback :186-198 — the depth cap 32
/// checked BEFORE the push (probes P8/P8b) + the `in`-presence push
/// with the LATER typeof filter (probe P9) + the children walk; (5)
/// the dedup+cap :200-208 — the seen Set (the join(",") key == tuple
/// equality — commas cannot occur inside the f64 display — FOLD;
/// probes P5/P6) + the cap 3 with NO early break (the loop runs on —
/// the observable is identical); (6) the modifiers legs :209-217 —
/// the typeof number gates (a String factor does NOT fire — probe
/// P10a) + the overlay `in` map check (an unknown key -> null; probe
/// P10a/P10b); (7) the alpha leg (alpha <= 0 -> the arc_color null —
/// probe P17). The arc_color (Q1963) dep is the DONE port (the
/// carrier construction rides `as_f64` — None = absent or
/// non-number: the typeof guards pinned by the ArcColor carrier doc).
#[must_use]
pub fn arc_space_theme(space: &Value) -> ArcThemeResult {
    // JS :169 — const result = { colors: [], intensity: null, noise:
    //     null, overlay: null }; — the default (the gates return it).
    let mut result = ArcThemeResult {
        colors: Vec::new(),
        intensity: None,
        noise: None,
        overlay: None,
    };
    // JS :170-171 — the 8-hop ?.-chain (the port: and_then(get) x8 —
    // any absent/non-object hop -> None; the non-object hop rides
    // Value::get -> None — the faithful ?.-semantics; probe P19).
    let style = space
        .get("customInfo")
        .and_then(|v| v.get("windowTheme"))
        .and_then(|v| v.get("background"))
        .and_then(|v| v.get("single"))
        .and_then(|v| v.get("_0"))
        .and_then(|v| v.get("style"))
        .and_then(|v| v.get("color"))
        .and_then(|v| v.get("_0"));
    // JS :172-174 — if (!style || typeof style !== "object") { return
    //     result; } — the FALSY leg (None/Null) + the typeof gate
    //     (Object/Array PASS — probe P2/P2b/P11).
    let style = match style {
        Some(v) if v.is_object() || v.is_array() => v,
        _ => return result,
    };
    let mut candidates: Vec<&Value> = Vec::new();
    let mut modifiers: Option<&Value> = None;
    // JS :177-180 — if (style.blendedSingleColor) { const info =
    //     style.blendedSingleColor._0; candidates = [info?.color];
    //     modifiers = info?.modifiers; } — the TRUTHY gate (js_value_truthy)
    // + the FOLD (the undefined color element contributes nothing —
    // the intermediate list differs; the observable is not — B386
    // pattern — probe P3).
    if let Some(bsc) = style
        .get("blendedSingleColor")
        .filter(|v| js_value_truthy(v))
    {
        // JS :178 — the direct ._0 (a non-object info rides get ->
        // None — the faithful primitive-boxing leg).
        let info = bsc.get("_0");
        if let Some(color) = info.and_then(|i| i.get("color")) {
            candidates.push(color);
        }
        // JS :180 — modifiers = info?.modifiers.
        modifiers = info.and_then(|i| i.get("modifiers"));
    // JS :181-184 — else if (style.blendedGradient) { ... } — baseColors
    //     THEN overlayColors (the order); ?? fires on Null AND absent;
    //     the non-array spread legs FOLD to empty (RECORDED — probe P4).
    } else if let Some(bg) = style.get("blendedGradient").filter(|v| js_value_truthy(v)) {
        let info = bg.get("_0");
        for key in ["baseColors", "overlayColors"] {
            if let Some(arr) = info.and_then(|i| i.get(key)).and_then(Value::as_array) {
                candidates.extend(arr.iter());
            }
        }
        // JS :184 — modifiers = info?.modifiers.
        modifiers = info.and_then(|i| i.get("modifiers"));
    // JS :185-198 — else { the visit fallback walk. }
    } else {
        visit_arc_tree(style, 0, &mut candidates);
    }
    // JS :200-208 — the seen Set + the dedup + the cap (the join(",")
    //     key == tuple equality — FOLD; NO early break — the loop
    //     runs on; probes P5/P6). The carrier construction rides
    //     `as_f64` (None = absent or non-number — the arcColor typeof
    //     guards; probe P9/P17).
    let mut seen: Vec<[f64; 3]> = Vec::new();
    for candidate in &candidates {
        let carrier = ArcColor {
            red: candidate.get("red").and_then(Value::as_f64),
            green: candidate.get("green").and_then(Value::as_f64),
            blue: candidate.get("blue").and_then(Value::as_f64),
            alpha: candidate.get("alpha").and_then(Value::as_f64),
        };
        if let Some(color) = arc_color(Some(&carrier)) {
            if !seen.contains(&color) && result.colors.len() < K_MAX_SPACE_COLORS {
                seen.push(color);
                result.colors.push(color);
            }
        }
    }
    // JS :209-211 — if (typeof modifiers?.intensityFactor === "number")
    //     { result.intensity = modifiers.intensityFactor; } — the
    //     typeof gate (a String factor does NOT fire — probe P10a).
    if let Some(x) = modifiers
        .and_then(|m| m.get("intensityFactor"))
        .and_then(Value::as_f64)
    {
        result.intensity = Some(x);
    }
    // JS :212-214 — the noiseFactor leg (same typeof gate).
    if let Some(x) = modifiers
        .and_then(|m| m.get("noiseFactor"))
        .and_then(Value::as_f64)
    {
        result.noise = Some(x);
    }
    // JS :215-217 — if (modifiers?.overlay in kArcTextures) {
    //     result.overlay = modifiers.overlay; } — the `in` map check
    //     (a non-string overlay coerces to a key that never matches
    //     the alpha keys — the as_str None leg is faithful — probes
    //     P10a/P10b).
    if let Some(o) = modifiers
        .and_then(|m| m.get("overlay"))
        .and_then(Value::as_str)
    {
        if K_ARC_TEXTURES.iter().any(|(k, _)| *k == o) {
            result.overlay = Some(o.to_string());
        }
    }
    result
}

// --- Q1967: spaceThemeFromArc (ZenMigrationUtils.sys.mjs:230) ---

// JS: const kMaxSpaceOpacity = 0.8;   (ZenMigrationUtils.sys.mjs:44) —
// the comment at :42: "Range of the space intensity slider, keep in
// sync with theme-picker.inc."
const K_MAX_SPACE_OPACITY: f64 = 0.8;

/// The gradient-color entry of the Arc theme — the JS entry shape
/// `{c, isCustom, algorithm, isPrimary, lightness, type}` (:236-241).
/// The `type` key rides `kind` (the Rust keyword — the Theme seam
/// precedent); `is_custom`/`algorithm`/`kind` are CONSTANTS at the
/// call site (false / "" / "explicit-lightness") but ride as fields
/// for shape fidelity. The structural twin of the spaces-house
/// GradientColor (name-only — the `type` field has no twin there).
#[derive(Clone, Debug, PartialEq)]
pub struct ArcSpaceThemeEntry {
    /// The RGB triple (the raw `c` from the arcSpaceTheme colors).
    pub c: [f64; 3],
    /// The JS `isCustom: false` constant.
    pub is_custom: bool,
    /// The JS `algorithm: ""` constant.
    pub algorithm: String,
    /// Only index 0 is primary (the family-test contract — the
    /// color_brightness bin).
    pub is_primary: bool,
    /// The SHARED lightness (colorBrightness of colors[0] — the same
    /// value stamps every entry).
    pub lightness: f64,
    /// The JS `type: "explicit-lightness"` constant.
    pub kind: &'static str,
}

/// The Zen space theme — the JS `{type, gradientColors, opacity,
/// texture, textureType}` shape (:233-254, "as nsZenThemePicker.getTheme
/// builds it" — the structural twin of the spaces-house Theme,
/// name-only). The `type` key rides `kind` (the Rust keyword).
#[derive(Clone, Debug, PartialEq)]
pub struct ArcSpaceTheme {
    /// The JS `type: "gradient"` constant.
    pub kind: &'static str,
    /// The gradient-color entries (the shared-lightness map).
    pub gradient_colors: Vec<ArcSpaceThemeEntry>,
    /// The slider opacity (the clamp-mapped intensity; the null leg
    /// the hardcoded 0.5).
    pub opacity: f64,
    /// The texture strength (the cap 15/16; the null leg 0).
    pub texture: f64,
    /// The texture key (the kArcTextures lookup; the null/unknown
    /// legs "grain").
    pub texture_type: &'static str,
}

/// Clean-room port: the Arc-theme-to-Zen-theme mapper
/// (`spaceThemeFromArc({colors, intensity, noise, overlay})`,
/// `src/zen/migration/ZenMigrationUtils.sys.mjs:230-255`, Q1967 —
/// size 26; the PAIR half with arcSpaceTheme Q1964 — the input rides
/// as that fn's output; the call sites :620/:640 name-only). DOMAIN
/// (RECORDED — QUESTIONS B390): the destructured params ride as
/// separate args — `min_space_opacity` is the HOST-EXTRACTED platform
/// constant (kMinSpaceOpacity :43 — `AppConstants.platform ===
/// "macosx" ? 0.3 : 0.25` — the FFI platform leg; the host passes
/// 0.3/0.25 per platform). QUIRKS (probe b390_probe.js 23/23): (1)
/// the CRASH-LEG fold — `colorBrightness(colors[0])` on EMPTY colors
/// destructures undefined -> TypeError; the port folds to lightness
/// 0 + the empty gradient map (the callers guard `colors.length` at
/// :619/:639 — unreachable; the B386 A1 precedent — probe P16); (2)
/// the SHARED lightness (the colors[0]-derived value stamps every
/// entry — the family-test contract — probe P12b); (3) only index 0
/// is primary (:239 — probe P12b); (4) the opacity null leg is the
/// HARDCODED 0.5 — NOT derived from the slider range (:245-246 —
/// probe P13); (5) the clamp legs (intensity/noise clamp 0..1 —
/// probes P15; the macosx platform leg 0.3 — probe P18); (6) the
/// texture cap 15/16 (probe P15); (7) the textureType ?? leg (the
/// null/unknown overlay -> "grain" — probes P14/P15). The
/// color_brightness (Q1966) dep is the DONE port.
#[must_use]
pub fn space_theme_from_arc(
    colors: &[[f64; 3]],
    intensity: Option<f64>,
    noise: Option<f64>,
    overlay: Option<&str>,
    min_space_opacity: f64,
) -> ArcSpaceTheme {
    // JS :232 — const lightness = colorBrightness(colors[0]); — the
    //     CRASH-LEG fold (empty colors -> lightness 0 — the callers
    //     guard :619/:639; RECORDED — probe P16).
    let lightness = match colors.first() {
        Some(first) => color_brightness(*first),
        None => 0,
    };
    // JS :235-242 — gradientColors: colors.map((c, index) => ({ c,
    //     isCustom: false, algorithm: "", isPrimary: index === 0,
    //     lightness, type: "explicit-lightness" })) — the shared
    //     lightness + the index-0 primary.
    let gradient_colors: Vec<ArcSpaceThemeEntry> = colors
        .iter()
        .enumerate()
        .map(|(index, c)| ArcSpaceThemeEntry {
            c: *c,
            is_custom: false,
            algorithm: String::new(),
            is_primary: index == 0,
            lightness: lightness as f64,
            kind: "explicit-lightness",
        })
        .collect();
    // JS :244-248 — opacity: intensity === null ? 0.5 : kMinSpaceOpacity
    //     + clamp(intensity, 0, 1) * (kMaxSpaceOpacity - kMinSpaceOpacity)
    // — the null leg the HARDCODED 0.5 (the comment :243: "Arc's
    // intensity spans Zen's whole slider, both start at a 20% tint.").
    let opacity = match intensity {
        None => 0.5,
        Some(value) => {
            min_space_opacity + value.clamp(0.0, 1.0) * (K_MAX_SPACE_OPACITY - min_space_opacity)
        }
    };
    // JS :249-252 — texture: noise === null ? 0 : Math.min(15 / 16,
    //     Math.round(clamp(noise, 0, 1) * 16) / 16) — the cap 15/16.
    let texture = match noise {
        None => 0.0,
        Some(value) => {
            let scaled = (value.clamp(0.0, 1.0) * 16.0).round() / 16.0;
            const TEXTURE_CAP: f64 = 15.0 / 16.0;
            TEXTURE_CAP.min(scaled)
        }
    };
    // JS :253 — textureType: kArcTextures[overlay] ?? kArcTextures.grain
    // — the map lookup (the null/unknown legs -> "grain"; the identity
    // map rides the pair lookup — probes P14/P15).
    let texture_type = match overlay {
        Some(o) => K_ARC_TEXTURES
            .iter()
            .find(|(k, _)| *k == o)
            .map_or("grain", |(_, v)| *v),
        None => "grain",
    };
    // JS :233-234 — { type: "gradient", ... } — the constant type.
    ArcSpaceTheme {
        kind: "gradient",
        gradient_colors,
        opacity,
        texture,
        texture_type,
    }
}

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
//! inside spaceThemeFromArc — Q1967, pending). No DOM, no FFI, no host
//! state — every input is plain data carried by an injected carrier
//! struct.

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

/// Clean-room `arcProfileId(marker)`. Original `src/zen/migration/ZenMigrationUtils.sys.mjs:112-117` (Q1882)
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

/// Clean-room `arcSpaceTitle(space, index)`. Original `src/zen/migration/ZenMigrationUtils.sys.mjs:119-124` (Q1883)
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

/// Clean-room `arcSpaceIcon(space)`. Original `src/zen/migration/ZenMigrationUtils.sys.mjs:126-137` (Q1884)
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

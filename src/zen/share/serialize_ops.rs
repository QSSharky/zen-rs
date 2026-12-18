// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B233: the ZenShareManager serialize family
// --- (ZenShareManager.mjs :102/:233/:241/:261/:274) —
// --- Q2308/Q2314/Q2315/Q2316/Q2317 — 5 порта (QUESTIONS
// --- #28; проба b233_probe.js PROBE_OK). Seam-паттерн B223+
// --- (делегации через швы — leg-свидетели; атрибут-литералы
// --- port-side в ноге шва — B230-прецедент). Data-контракты
// --- (SerializedTab/Folder/SplitGroup/Theme/GradientColor +
// --- ShareItem enum) — наблюдённые JS-формы выходов (:108/:234-238/
// --- :246/:301-320/:284); Q2318 serializeGradientColor (s=35)
// --- и Q2313 serializeItems (s=38) — medium, последующие
// --- итерации; их швы уже зеркалятся здесь. Leading-`#` у
// --- приватных снят канонизатором (B171).

/// One tab of a split group input (the group.tabs array elements —
/// the handle carries the tab; `pinned` mirrors tab.pinned).
#[derive(Debug, Clone, PartialEq)]
pub struct SplitGroupTab {
    pub handle: u64,
    pub pinned: bool,
}

/// The serialized tab data contract (the JS `{ type: "tab", url,
/// label?, image?, isPinned? }` object — ZenShareManager.mjs
/// :246-257). The `kind` field mirrors the JS `type` key (`type`
/// is a Rust keyword).
#[derive(Debug, Clone, PartialEq)]
pub struct SerializedTab {
    pub kind: &'static str,
    pub url: String,
    pub label: Option<String>,
    pub image: Option<String>,
    pub is_pinned: bool,
}

/// The serialized folder data contract (the JS `{ type: "folder",
/// name, items }` object — ZenShareManager.mjs :234-238).
#[derive(Debug, Clone, PartialEq)]
pub struct SerializedFolder {
    pub kind: &'static str,
    pub name: String,
    pub items: Vec<ShareItem>,
}

/// The serialized split-group data contract (the JS
/// `{ type: "splitView", tabs }` object — ZenShareManager.mjs
/// :108).
#[derive(Debug, Clone, PartialEq)]
pub struct SerializedSplitGroup {
    pub kind: &'static str,
    pub tabs: Vec<SerializedTab>,
}

/// One entry of a serialized items list (the Q2313 serializeItems
/// output — deferred medium port; the enum mirrors the three
/// pushed shapes).
#[derive(Debug, Clone, PartialEq)]
pub enum ShareItem {
    Tab(SerializedTab),
    Folder(SerializedFolder),
    SplitView(SerializedSplitGroup),
}

/// One serialized gradient color (the JS `out` object —
/// ZenShareManager.mjs :301-320; the data contract shared with the
/// future Q2318 serializeGradientColor port — deferred medium).
#[derive(Debug, Clone, PartialEq)]
pub struct SerializedGradientColor {
    pub c: [f64; 3],
    pub kind: String,
    pub is_custom: Option<bool>,
    pub is_primary: Option<bool>,
    pub algorithm: Option<String>,
    pub lightness: Option<String>,
    pub position: Option<GradientColorPosition>,
}

/// The gradient color position (the JS `{ x, y }` object —
/// ZenShareManager.mjs :318).
#[derive(Debug, Clone, PartialEq)]
pub struct GradientColorPosition {
    pub x: f64,
    pub y: f64,
}

/// The serialized theme data contract (the JS
/// `{ type: "gradient", gradientColors }` object —
/// ZenShareManager.mjs :284).
#[derive(Debug, Clone, PartialEq)]
pub struct SerializedTheme {
    pub kind: &'static str,
    pub gradient_colors: Vec<SerializedGradientColor>,
}

/// Clean-room port: the split-group serializer
/// (`#serializeSplitGroup(group)` —
/// `src/zen/share/ZenShareManager.mjs:102`, Q2308 — size 9 —
/// PRIVATE): the filter(!zen-empty-tab) → map(serializeTab,
/// {pinned}) → filter(Boolean) chain + the `>= 2` guard + the
/// MAX_TABS slice (the bound host-side; slice semantics — take
/// clamps) — probe b233_probe.js P1 witnesses. The VERBATIM
/// «zen-empty-tab» attribute literal + «splitView» type literal
/// ride the port side. Leading-`#` dropped (B171).
pub fn serialize_split_group(
    tabs: Vec<SplitGroupTab>,
    max_tabs: u64,
    mut has_attribute: impl FnMut(u64, &str) -> bool,
    mut serialize_tab: impl FnMut(u64, bool) -> Option<SerializedTab>,
) -> Option<SerializedSplitGroup> {
    // JS: const tabs = group.tabs.filter(...).map(...).filter(Boolean);
    let mut kept: Vec<SerializedTab> = Vec::new();
    for tab in tabs {
        // JS: .filter(tab => !tab.hasAttribute("zen-empty-tab"))
        if has_attribute(tab.handle, "zen-empty-tab") {
            continue;
        }
        // JS: .map(tab => this.#serializeTab(tab, { pinned:
        // tab.pinned })) — the Q2315 delegation (the seam mirrors
        // the tab handle + the pinned flag).
        // JS: .filter(Boolean) — the None answers drop.
        if let Some(serialized) = serialize_tab(tab.handle, tab.pinned) {
            kept.push(serialized);
        }
    }
    // JS: return tabs.length >= 2 ? { type: "splitView", tabs:
    // tabs.slice(0, gZenViewSplitter.MAX_TABS) } : null;
    if kept.len() < 2 {
        return None;
    }
    Some(SerializedSplitGroup {
        kind: "splitView",
        tabs: kept.into_iter().take(max_tabs as usize).collect(),
    })
}

/// Clean-room port: the folder serializer
/// (`#serializeFolder(folder)` —
/// `src/zen/share/ZenShareManager.mjs:233`, Q2314 — size 7 —
/// PRIVATE): the VERBATIM «Folder» fallback (the JS truthiness
/// `folder.label || "Folder"` — null/undefined/«» → fallback) +
/// the serializeItems delegation with the VERBATIM false literal
/// (the `{ pinned: false }` content rides the seam leg) — probe
/// b233_probe.js P2 witnesses. Leading-`#` dropped (B171).
pub fn serialize_folder(
    folder: u64,
    folder_label: Option<String>,
    serialize_items: impl FnOnce(u64, bool) -> Vec<ShareItem>,
) -> SerializedFolder {
    // JS: name: folder.label || "Folder" — the TRUTHINESS mirror
    // (None/«» → the VERBATIM fallback).
    let name = folder_label
        .filter(|label| !label.is_empty())
        .unwrap_or_else(|| "Folder".to_string());
    // JS: items: this.#serializeItems(folder.allItems, { pinned:
    // false }) — the Q2313 delegation (deferred medium port — the
    // seam; the allItems array read host-side via the handle).
    let items = serialize_items(folder, false);
    SerializedFolder {
        kind: "folder",
        name,
        items,
    }
}

/// The VERBATIM regex mirror: `SHAREABLE_URL_RE =
/// /^https?:\/\//i` (ZenShareManager.mjs:22 — case-insensitive
/// http(s) scheme prefix). ASCII-only pattern → to_ascii_lowercase +
/// two starts_with checks is the EXACT language mirror (the /i
/// flag folds ASCII case; non-ASCII bytes pass through untouched).
fn is_shareable_url(url: &str) -> bool {
    let lower = url.to_ascii_lowercase();
    lower.starts_with("http://") || lower.starts_with("https://")
}

/// Clean-room port: the tab serializer
/// (`#serializeTab(tab, { pinned = false } = {})` —
/// `src/zen/share/ZenShareManager.mjs:241`, Q2315 — size 19 —
/// PRIVATE): the url guard (the optional-chain spec read host-side;
/// the JS `!url` TRUTHINESS — null/undefined/«» falsy) + the
/// SHAREABLE_URL_RE test + the conditional label/image/isPinned
/// legs (the serializeIcon delegation AFTER the label check — the
/// JS leg order) — probe b233_probe.js P3 witnesses. The default
/// `{ pinned = false } = {}` is host-side. Leading-`#` dropped
/// (B171).
pub fn serialize_tab(
    tab: u64,
    url: Option<String>,
    label: Option<String>,
    pinned: bool,
    serialize_icon: impl FnOnce(u64) -> String,
) -> Option<SerializedTab> {
    // JS: const url = tab.linkedBrowser?.currentURI?.spec; — the
    // optional chain (host-side read).
    // JS: if (!url || !SHAREABLE_URL_RE.test(url)) { return null; }
    // — the TRUTHINESS guard (null/undefined/«» falsy).
    let url = match url {
        Some(url) if !url.is_empty() => url,
        _ => return None,
    };
    if !is_shareable_url(&url) {
        return None;
    }
    // JS: const item = { type: "tab", url }; — the VERBATIM type
    // literal (the port-side data contract).
    // JS: const label = tab.label; if (label) { item.label = label; }
    // — the TRUTHINESS mirror (None/«» → the field stays absent).
    let item_label = label.filter(|label| !label.is_empty());
    // JS: const image = this.#serializeIcon(tab); — the Q2316
    // delegation (the leg runs AFTER the label check — the JS
    // order).
    let icon = serialize_icon(tab);
    // JS: if (image) { item.image = image; } — the TRUTHINESS
    // mirror (the serializer never answers null — the «» result
    // skips the field).
    let image = if icon.is_empty() { None } else { Some(icon) };
    // JS: if (pinned) { item.isPinned = true; } — absent ≡ false.
    Some(SerializedTab {
        kind: "tab",
        url,
        label: item_label,
        image,
        is_pinned: pinned,
    })
}

/// Clean-room port: the icon serializer
/// (`#serializeIcon(tab)` — `src/zen/share/ZenShareManager.mjs:261`,
/// Q2316 — size 12 — PRIVATE): the getAttribute(«image») || «» leg +
/// the «moz-remote-image:» unwrap ladder (the seam mirrors the
/// try-block chain `new URLSearchParams(Services.io.newURI(icon)
/// .query).get("url") || ""`; the seam contract: None = the JS
/// catch path → the port returns «»; Some(s) = the try succeeded) +
/// the SHAREABLE_ICON_RE test (`/^(data:|chrome:)/` — prefix
/// mirror) — probe b233_probe.js P4 witnesses. Leading-`#`
/// dropped (B171).
pub fn serialize_icon(
    tab: u64,
    get_attribute: impl FnOnce(u64, &str) -> Option<String>,
    unwrap_remote_image_query: impl FnOnce(&str) -> Option<String>,
) -> String {
    // JS: let icon = tab.getAttribute("image") || ""; — the
    // VERBATIM attribute name + the TRUTHINESS fallback (null → «»).
    let mut icon = get_attribute(tab, "image").unwrap_or_default();
    // JS: if (icon.startsWith("moz-remote-image:")) { try { icon =
    // ...get("url") || ""; } catch (e) { return ""; } }
    if icon.starts_with("moz-remote-image:") {
        match unwrap_remote_image_query(&icon) {
            Some(unwrapped) => icon = unwrapped,
            None => return String::new(), // JS catch → return "".
        }
    }
    // JS: return SHAREABLE_ICON_RE.test(icon) ? icon : ""; — the
    // `/^(data:|chrome:)/` prefix mirror (the VERBATIM literals).
    if icon.starts_with("data:") || icon.starts_with("chrome:") {
        icon
    } else {
        String::new()
    }
}

/// Clean-room port: the theme serializer
/// (`#serializeTheme(theme)` — `src/zen/share/ZenShareManager.mjs
/// :274`, Q2317 — size 12 — PRIVATE): the type guard (the
/// optional-chain read host-side; theme null → the JS undefined
/// ≠ «gradient» → null) + the Array.isArray guard (the host maps a
/// non-array to None) + the map(serializeGradientColor) →
/// filter(Boolean) chain + the empty guard — probe b233_probe.js
/// P5 witnesses. The serializeGradientColor seam mirrors the
/// deferred Q2318 port (the data contract above). Leading-`#`
/// dropped (B171).
pub fn serialize_theme(
    theme_type: Option<String>,
    gradient_colors: Option<Vec<u64>>,
    mut serialize_gradient_color: impl FnMut(u64) -> Option<SerializedGradientColor>,
) -> Option<SerializedTheme> {
    // JS: if (theme?.type !== "gradient" || !Array.isArray(theme
    // .gradientColors)) { return null; } — the two guards (the
    // VERBATIM type literal; the optional chain host-side).
    if theme_type.as_deref() != Some("gradient") {
        return None;
    }
    // JS: !Array.isArray guard — the host maps a non-array value
    // to None (the Rust type system carries the array-ness).
    let gradient_colors = gradient_colors?;
    // JS: const gradientColors = theme.gradientColors.map(color =>
    // this.#serializeGradientColor(color)).filter(Boolean); — the
    // Q2318 delegation (deferred medium port — the seam).
    let mut kept: Vec<SerializedGradientColor> = Vec::new();
    for color in gradient_colors {
        if let Some(serialized) = serialize_gradient_color(color) {
            kept.push(serialized);
        }
    }
    // JS: if (!gradientColors.length) { return null; } — the empty
    // guard (after the filter).
    if kept.is_empty() {
        return None;
    }
    // JS: return { type: "gradient", gradientColors }; — the
    // VERBATIM type literal.
    Some(SerializedTheme {
        kind: "gradient",
        gradient_colors: kept,
    })
}

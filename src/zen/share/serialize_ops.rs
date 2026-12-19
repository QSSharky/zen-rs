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

// ---------------------------------------------------------------------------
// B332 (2026-12-19): the ZenShareManager serialize TAIL —
// serializeItems / serializeGradientColor
// (ZenShareManager.mjs:194-231 / :287-321 — Q2313/Q2318, the LAST
// two NS members of the serialize family; the seams were
// pre-designed in B233: serialize_folder takes the serialize_items
// seam, serialize_theme takes the serialize_gradient_color seam).
// Clean-room; no original code copied.
// ---------------------------------------------------------------------------

/// One classified input element of `serialize_items` (B332) — the
/// `children` array elements (ZenShareManager.mjs:196). The DOM
/// classification (`gBrowser.isTab` :197 / `child.isZenFolder` :208
/// / `gBrowser.isTabGroup` :210 — the JS if/else-if chain checks
/// them IN THIS ORDER) is host-resolved: the host picks the variant
/// with the same priority (a child matching several takes the first
/// JS branch). A child matching NONE of the three falls through all
/// branches contributing nothing (:228 implicit else — probe S15);
/// the host simply does not pass it (identical output — the Rust
/// enum makes the unmatched domain unrepresentable by construction).
#[derive(Debug, Clone, PartialEq)]
pub enum SerializeItemsInput {
    /// `gBrowser.isTab(child)` — the tab branch (:197-207).
    Tab(u64),
    /// `child.isZenFolder` — the folder branch (:208-209).
    Folder(u64),
    /// `gBrowser.isTabGroup(child)` — the tab-group branch (:210-228).
    TabGroup(u64),
}

/// Clean-room port: the items dispatcher
/// (`#serializeItems(children, { pinned })` —
/// `src/zen/share/ZenShareManager.mjs:194-231`, Q2313 — size 38 —
/// PRIVATE): the three-branch dispatch (tab :197 / folder :208 /
/// tab-group :210) + the skip-attribute chain + the split-view
/// ternary + the member-tab fallback loop. The VERBATIM attribute
/// literals ride the port side: «zen-empty-tab» (:199/:220),
/// «zen-glance-tab» (:200), «split-view-group» (:211) — wire data
/// (B171 precedent). QUIRKS (probe b332_probe.js 62/62 — Node
/// host-language reimplementation, FIRST run green): (1) the `||`
/// SHORT-CIRCUITS — a true zen-empty-tab means zen-glance-tab is
/// NEVER queried (S5 — query-sequence witness); (2) skipped tabs
/// never reach the serialize_tab seam (S3/S4 — leg witnesses); (3)
/// the folder result pushes UNCONDITIONALLY — no truthiness guard
/// (S7 — the tab-branch contrast :205); (4) the split ternary —
/// a missing attribute means split = null WITHOUT calling the seam
/// (S10); (5) a degenerate split (the seam → null) FALLS THROUGH
/// to the member tabs (:218 comment — S9); (6) a successful split
/// pushes and CONTINUES — member tabs never serialize (S8); (7)
/// member tabs skip ONLY zen-empty-tab, not zen-glance-tab (:220
/// vs :199-200 — S11/S4 contrast); (8) `pinned` propagates to BOTH
/// serialize_tab call sites (S14); (9) the branch order is preserved
/// across the whole list (S13). Leading-`#` dropped (B171).
pub fn serialize_items(
    children: Vec<SerializeItemsInput>,
    pinned: bool,
    mut has_attribute: impl FnMut(u64, &str) -> bool,
    mut serialize_tab: impl FnMut(u64, bool) -> Option<SerializedTab>,
    mut serialize_folder: impl FnMut(u64) -> SerializedFolder,
    mut serialize_split_group: impl FnMut(u64) -> Option<SerializedSplitGroup>,
    mut group_tabs: impl FnMut(u64) -> Vec<u64>,
) -> Vec<ShareItem> {
    // JS: const items = []; (:195)
    let mut items: Vec<ShareItem> = Vec::new();
    // JS: for (const child of children) (:196)
    for child in children {
        match child {
            // JS: if (gBrowser.isTab(child)) { (:197)
            SerializeItemsInput::Tab(handle) => {
                // JS: the skip-attribute chain (:198-203). The `||`
                // short-circuits: a true first attribute means the
                // second is NEVER queried (probe S5).
                if has_attribute(handle, "zen-empty-tab") || has_attribute(handle, "zen-glance-tab")
                {
                    continue;
                }
                // JS: const tab = this.#serializeTab(child,
                // { pinned }); (:204) — the delegation seam (the
                // DONE serialize_tab port, Q2315).
                // JS: if (tab) { items.push(tab); } (:205-206) —
                // the truthiness guard (a null result never pushes
                // — probe S6).
                if let Some(tab) = serialize_tab(handle, pinned) {
                    items.push(ShareItem::Tab(tab));
                }
            }
            // JS: } else if (child.isZenFolder) { (:208)
            SerializeItemsInput::Folder(handle) => {
                // JS: items.push(this.#serializeFolder(child));
                // (:209) — the UNCONDITIONAL push (no truthiness
                // guard — probe S7; the delegation seam is the DONE
                // serialize_folder port, Q2314).
                items.push(ShareItem::Folder(serialize_folder(handle)));
            }
            // JS: } else if (gBrowser.isTabGroup(child)) { (:210)
            SerializeItemsInput::TabGroup(handle) => {
                // JS: const split = child.hasAttribute(
                // "split-view-group") ? this.#serializeSplitGroup
                // (child) : null; (:211-213) — the ternary: a
                // missing attribute means the seam is NOT called
                // (probe S10).
                let split = if has_attribute(handle, "split-view-group") {
                    serialize_split_group(handle)
                } else {
                    None
                };
                // JS: if (split) { items.push(split); continue; }
                // (:214-217) — a successful split pushes and SKIPS
                // the member tabs (probe S8).
                if let Some(split) = split {
                    items.push(ShareItem::SplitView(split));
                    continue;
                }
                // JS comment (:218): «Plain tab groups (and
                // degenerate splits) keep their member tabs.» — a
                // degenerate split (null) falls through HERE
                // (probe S9).
                // JS: for (const tab of child.tabs) (:219) — the
                // member handles are host-resolved (the DOM read).
                for tab in group_tabs(handle) {
                    // JS: if (tab.hasAttribute("zen-empty-tab"))
                    // { continue; } (:220-222) — member tabs skip
                    // ONLY zen-empty-tab (NOT zen-glance-tab —
                    // the tab-branch contrast; probe S11).
                    if has_attribute(tab, "zen-empty-tab") {
                        continue;
                    }
                    // JS: const serialized = this.#serializeTab
                    // (tab, { pinned }); if (serialized) {
                    // items.push(serialized); } (:223-226) — the
                    // same truthiness-guarded push as the tab
                    // branch (probe S12).
                    if let Some(serialized) = serialize_tab(tab, pinned) {
                        items.push(ShareItem::Tab(serialized));
                    }
                }
            }
        }
        // JS: the implicit else (:228) — a child matching none of
        // the three branches contributes nothing; the host does not
        // pass such children (probe S15 — type-level guarantee).
    }
    // JS: return items; (:230)
    items
}

/// The resolved `c` input domain for `serialize_gradient_color`
/// (B332) — the JS `color?.c` (:288) after host resolution.
#[derive(Debug, Clone, PartialEq, Default)]
pub enum GradientColorC {
    /// `typeof c === "string"` (:289) — the port delegates to the
    /// parse_css_color seam (:290 — the DONE style_ops port).
    Css(String),
    /// `Array.isArray(c)` (:291) — the per-element `Number()`
    /// coercion (:292 `.map(Number)`) is host-resolved (coercion
    /// of arbitrary JS values — host domain; probe G6); the port
    /// owns `.slice(0, 3)` (:292) + the length/isFinite guards.
    /// NaN/Infinity members ride — the guard rejects them
    /// (probe G7/G8).
    Elements(Vec<f64>),
    /// Anything else (undefined/null/number/object — including a
    /// nullish `color` through the optional chain :288) — the
    /// `!Array.isArray` guard rejects (:295 — probe G9/G10/G11).
    /// Also the `Default` variant: the all-default input the host
    /// passes for a nullish color (probe G11) lands here.
    #[default]
    Other,
}

/// The input color object for `serialize_gradient_color` (B332) —
/// the fields read at :301-319. A nullish `color` (the optional
/// chain :288) is host-resolved: the host passes the all-default
/// value (c: Other, everything None) — the guard rejects it
/// identically (probe G11).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GradientColorInput {
    /// JS `color.c` — the resolved domain (GradientColorC).
    pub c: GradientColorC,
    /// JS `color.type` — the `typeof === "string"` guard (:301):
    /// a non-string rides host-side as None (the port emits the
    /// VERBATIM «» fallback).
    pub kind: Option<String>,
    /// JS `color.isCustom` — the `typeof === "boolean"` guard
    /// (:302): a non-boolean rides host-side as None (ABSENT —
    /// probe G13).
    pub is_custom: Option<bool>,
    /// JS `color.isPrimary` — the `typeof === "boolean"` guard
    /// (:305).
    pub is_primary: Option<bool>,
    /// JS `color.algorithm` — the `typeof === "string"` guard
    /// (:308): a non-string rides host-side as None (absent).
    pub algorithm: Option<String>,
    /// JS `color.lightness` — the `!== undefined && !== null`
    /// guard (:311) admits 0 and NaN (probe G15); the port applies
    /// the JS `String()` semantics (js_number_to_string). A
    /// non-numeric domain (string/boolean lightness — String()
    /// over arbitrary values) rides host-side.
    pub lightness: Option<f64>,
    /// JS `color.position` — an incomplete position (x or y
    /// missing) rides host-side as None (the isFinite guard would
    /// reject it identically — probe G16).
    pub position: Option<[f64; 2]>,
}

/// The JS `String(color.lightness)` (:312) — the number-to-string
/// mirror over the finite/NaN/infinite domains: the Rust Display
/// matches the JS output for integers and simple fractions («50»,
/// «25.5», «0»); NaN and the infinities are handled explicitly
/// («NaN»/«Infinity»/«-Infinity»). The JS exponential notation
/// (1e21 → «1e+21» vs the Rust positional form) and the remaining
/// exotic domains ride host-side — documented divergence (the D6
/// precedent, probe G15).
fn js_number_to_string(v: f64) -> String {
    if v.is_nan() {
        return "NaN".to_string();
    }
    if v.is_infinite() {
        return if v.is_sign_positive() {
            "Infinity".to_string()
        } else {
            "-Infinity".to_string()
        };
    }
    format!("{v}")
}

/// Clean-room port: the gradient color serializer
/// (`#serializeGradientColor(color)` —
/// `src/zen/share/ZenShareManager.mjs:287-321`, Q2318 — size 35 —
/// PRIVATE): the c-resolution chain (string → the parse seam
/// :289-290 / array → slice(0, 3) :291-292) + the combined guard
/// (:294-300 — !Array.isArray || length !== 3 || any !isFinite →
/// null) + the conditional field copies (:301-319). The VERBATIM
/// literal: the «» type fallback (:301). QUIRKS (probe
/// b332_probe.js 62/62): (1) the string branch delegates to
/// parse_css_color EXACTLY ONCE (G2 — leg witness; a null parse
/// result feeds the guard — G3); (2) slice(0, 3) keeps the first
/// three of a longer array (G5); (3) the length guard rejects
/// shorter arrays (G4); (4) the isFinite guard rejects NaN and
/// Infinity members (G7/G8); (5) a non-string type → the VERBATIM
/// «» (G12); (6) the typeof guards make non-matching fields ABSENT
/// — not null (G13/G14 — Option = key absence); (7) the lightness
/// guard is !== undefined/null — 0 and NaN PASS, then String()
/// converts (G15); (8) position requires BOTH coordinates finite
/// (G16). Leading-`#` dropped (B171).
pub fn serialize_gradient_color(
    color: GradientColorInput,
    mut parse_css_color: impl FnMut(&str) -> Option<[f64; 3]>,
) -> Option<SerializedGradientColor> {
    // JS: let c = color?.c; if (typeof c === "string") { c =
    // this.#parseCssColor(c); } else if (Array.isArray(c)) { c =
    // c.slice(0, 3).map(Number); } (:288-293)
    let resolved: Option<Vec<f64>> = match color.c {
        GradientColorC::Css(value) => parse_css_color(&value).map(|triple| triple.to_vec()),
        GradientColorC::Elements(values) => {
            // JS: .slice(0, 3) (:292) — the take CLAMPS (the port
            // side; the per-element .map(Number) is host-resolved).
            Some(values.into_iter().take(3).collect())
        }
        GradientColorC::Other => None,
    };
    // JS: the combined guard (:294-300): !Array.isArray(c) ||
    // c.length !== 3 || c.some(n => !Number.isFinite(n)) → null.
    // The None arm mirrors !Array.isArray (the string branch whose
    // parse returned null, and the Other domain).
    let resolved = resolved?;
    if resolved.len() != 3 || !resolved.iter().all(|n| n.is_finite()) {
        return None;
    }
    let c = [resolved[0], resolved[1], resolved[2]];
    // JS: const out = { c, type: typeof color.type === "string"
    // ? color.type : "" }; (:301) — the VERBATIM «» fallback.
    let mut out = SerializedGradientColor {
        c,
        kind: color.kind.unwrap_or_default(),
        is_custom: None,
        is_primary: None,
        algorithm: None,
        lightness: None,
        position: None,
    };
    // JS: if (typeof color.isCustom === "boolean") { out.isCustom
    // = color.isCustom; } (:302-304) — a non-boolean stays ABSENT.
    out.is_custom = color.is_custom;
    // JS: the same guard shape for isPrimary (:305-307).
    out.is_primary = color.is_primary;
    // JS: the same guard shape for algorithm (:308-310).
    out.algorithm = color.algorithm;
    // JS: if (color.lightness !== undefined && color.lightness
    // !== null) { out.lightness = String(color.lightness); }
    // (:311-313) — 0 and NaN PASS the guard (probe G15).
    out.lightness = color.lightness.map(js_number_to_string);
    // JS: if (Number.isFinite(color.position?.x) &&
    // Number.isFinite(color.position?.y)) { out.position = { x, y }; }
    // (:314-319) — an incomplete position rides host-side as None
    // (probe G16).
    out.position = match color.position {
        Some([x, y]) if x.is_finite() && y.is_finite() => Some(GradientColorPosition { x, y }),
        _ => None,
    };
    // JS: return out; (:320)
    Some(out)
}

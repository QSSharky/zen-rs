// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The MIGRATION-UTILS family wirings — INTEGRATION-158 slice 1 (the
//! ZenMigrationUtils.sys.mjs arc-readers cluster — the EIGHT DONE
//! ports: arcProfileId Q1960 + arcSpaceTitle Q1961 + arcSpaceIcon
//! Q1962 + arcColor Q1963 + arcSpaceTheme Q1964 + colorBrightness
//! Q1966 + spaceThemeFromArc Q1967 + clamp Q1968 — the pure
//! data-mapping cluster of the Arc migration module; the JS original
//! :112-117 / :119-124 / :126-137 / :144-158 / :168-219 / :221-223 /
//! :230-255 / :231). The prefix «migration_utils» rides the
//! Zen-STIPPED snake (the pinned_tab_manager / session_manager /
//! window_sync precedent — NO collision: the folders.rs family is
//! the ZenFolders plural, a different module).
//!
//! The ZERO-LEG convention: the WHOLE cluster is PURE (no DOM, no
//! FFI, no host state — every input is plain data on an injected
//! carrier); the traces ride «legs»: [] everywhere.
//!
//! The carrier notes (the trace inputs ride the JS-observable shapes):
//! arcProfileId — the JS 3-level marker shape
//! «marker?.custom?._0?.directoryBasename» (the doc :104-117 — Arc
//! writes { default: {} } for the main profile and
//! { custom: { _0: { directoryBasename } } } for the others); the
//! Rust carrier COLLAPSES the _0 slot (the observationally-identical
//! position — the ArcProfileMarker doc); the wire maps the JS shape
//! into the carrier. arcSpaceTheme — the DYNAMIC theme tree rides
//! serde_json::Value (the B390 pair decision — the visit fallback
//! walks arbitrary nesting). spaceThemeFromArc — the
//! «min_space_opacity» constant is HOST-EXTRACTED (kMinSpaceOpacity
//! :43 — AppConstants.platform === «macosx» ? 0.3 : 0.25 — the FFI
//! platform leg; the traces ride 0.25 / 0.3 per the platform).
//!
//! The clamp port (Q1968) — the INLINE arrow function inside
//! spaceThemeFromArc (JS :231 — «(value, min, max) => Math.min(max,
//! Math.max(min, value))»); the port cell observes the clamp legs
//! through space_theme_from_arc (the overflow direction rides the
//! bin's P15 — intensity 2.0 -> 0.8, noise 5 -> 0.9375; the
//! UNDERFLOW cells are HAND-DERIVED from the VERBATIM formula —
//! intensity -1 -> 0.25, noise -3 -> 0 — the bins cover the overflow
//! direction only).
//!
//! The NON-REPRESENTABLE cases (the pin tables ride them; the traces
//! do NOT): the NaN channels + the ±Inf clamps of arcColor (the
//! JSON number domain is finite), the usize::MAX index of
//! arcSpaceTitle (2^64 overflows the JSON integer), the lone-
//! surrogate code points of arcSpaceIcon (the Rust String cannot
//! hold them — the RECORDED representation limit). The color-
//! brightness NaN divergence (the Rust f64::max ignores NaN -> 0;
//! the JS Math.max propagates -> NaN) is RECORDED in the port doc +
//! the bin's security test.
//!
//! The result encodings mirror the RUST result structs (the b157
//! event_result_json / edit_result_json precedent): ArcThemeResult
//! {colors, intensity, noise, overlay} (the keys identical in JS and
//! Rust); ArcSpaceTheme {kind, gradient_colors, opacity, texture,
//! texture_type} (the JS type/gradientColors/textureType ride
//! kind/gradient_colors/texture_type — the Rust keyword); the entry
//! {c, is_custom, algorithm, is_primary, lightness, kind}. The u8
//! brightness rides the INT; the [f64;3] channels + the f64 fields
//! ride the FLOAT (255.0 not 255).
//!
//! The double-pin (the generator b158_gen_traces.py): the python
//! replica of the JS semantics against the INDEPENDENT witness-bin
//! tables (tests/zen_migration_arc_* + color_brightness +
//! space_theme_from_arc — 1132 checks: the 8 port pins + the
//! brightness domain grid 256x4 = 1024 against the bin's exact-
//! rational oracle (40v + 51) / 102); the emitted cells cross-check
//! the replica against the bin-sourced expected.
//!
//! Slice 2 (INTEGRATION-159) — the EIGHT remaining DONE rows of the
//! family (pairs Q1958 + normalizeUrl Q1959 + childrenOf Q1971 +
//! convert Q1972 + filterArcPlan Q1973 + ofProfile Q1974 +
//! bookmarkChildrenToItems Q1979 + flattenTabs Q1981 — the family
//! FINALE 16/16): the JS original :73-82 / :89-102 / :318-329 /
//! :330-364 / :403-413 / :407-408 / :543-568 / :593-597. The legs
//! are NO LONGER zero: the B6 host-side childrenOf adapter rides the
//! children_of/convert wires (decision B6 — Q1971 stays unported);
//! the TWO parse doubles per port (the normalize_url wire — the
//! PARSED fake_parse contract; the convert/bcm wires — the AS-IS
//! parse_seam contract); the Gecko TYPE_FOLDER/TYPE_BOOKMARK are
//! HOST-EXTRACT parameters (TF=2 / TB=1 — the witness-bin
//! convention); the falsy/absent list legs are SUBSUMED by the
//! slice/carrier types (the wire maps a non-array list to the EMPTY
//! slice — the PA5 host convention; a null child skips). The
//! flattenTabs witness is THIN (the ONE inline test — the anchor
//! cell + the replica extensions, RECORDED). The result encoders
//! mirror the JS key shapes: the convert/bcm entries ride the JS key
//! order (type, url, title[, renamed] — renamed ONLY as true, the
//! key ABSENT when false; type, title, items); the carrier trees
//! ride the snake_case Rust-struct keys (the b157/b158 precedent).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::host::migration_items::MigrationItems;
use crate::zen::migration::lib::{
    of_profile, pairs, ArcPlan, ArcPlanEntry, MigrationItem, ZenMigrationUtils,
};
use crate::zen::migration::utils::{
    bookmark_children_to_items, convert, normalize_url, BookmarkChild, BookmarkItem, ConvertEntry,
    ConvertItem,
};
use crate::zen::migration::{
    arc_color, arc_profile_id, arc_space_icon, arc_space_theme, arc_space_title, color_brightness,
    space_theme_from_arc, ArcColor, ArcCustomInfo, ArcCustomProfile, ArcIconType, ArcProfileMarker,
    ArcSpace, ArcSpaceIconSource, ArcSpaceTheme, ArcThemeResult,
};
use serde_json::{json, Value};
use std::sync::Arc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON; the
// helper NAMES ride the existing wirings modules — the cp counter
// takes the unique names per file; f_u64 / f_f64 are the template
// duplicates — the pinned_tab_manager / selector_ops precedents)
// ================================================================

fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

fn f_f64(call: &Value, key: &str) -> f64 {
    call[key]
        .as_f64()
        .unwrap_or_else(|| panic!("the trace carries the f64 fact {key}"))
}

/// The ArcProfileMarker read (the JS 3-level shape — the
/// custom._0.directoryBasename chain; the carrier collapses the _0
/// slot: a missing/null/non-object _0 rides custom None — the
/// observationally-identical position; the non-string basename
/// rides the None leg — the typeof guard pinned by the carrier).
fn f_marker(call: &Value) -> ArcProfileMarker {
    let custom = call["marker"]
        .get("custom")
        .and_then(|custom| custom.get("_0"))
        .filter(|slot| slot.is_object())
        .map(|slot| ArcCustomProfile {
            directory_basename: slot
                .get("directoryBasename")
                .and_then(Value::as_str)
                .map(str::to_string),
        });
    ArcProfileMarker { custom }
}

/// The ArcSpace read for the title port (the title Option<String> —
/// null/absent/non-string ride None — the typeof guard pinned by
/// the carrier; the id is the required string).
fn f_title_space(call: &Value) -> ArcSpace {
    let space = &call["space"];
    ArcSpace {
        title: space
            .get("title")
            .and_then(Value::as_str)
            .map(str::to_string),
        id: space["id"]
            .as_str()
            .expect("the trace carries the id string")
            .to_string(),
    }
}

/// The ArcSpaceIconSource read (the customInfo?.iconType chain —
/// the missing links ride None; the emoji_v2 Option<String> + the
/// emoji Option<i64> — the Number.isInteger guard pinned by the
/// carrier: a fractional emoji rides None).
fn f_icon_source(call: &Value) -> ArcSpaceIconSource {
    let custom_info = call["space"]
        .get("customInfo")
        .filter(|v| v.is_object())
        .map(|custom_info| ArcCustomInfo {
            icon_type: custom_info
                .get("iconType")
                .filter(|v| v.is_object())
                .map(|icon_type| ArcIconType {
                    emoji_v2: icon_type
                        .get("emoji_v2")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    emoji: icon_type.get("emoji").and_then(Value::as_i64),
                }),
        });
    ArcSpaceIconSource { custom_info }
}

/// The ArcColor carrier read (null OR absent -> None — the
/// !color guard mirror; the channels Option<f64> — the typeof guard
/// pinned by the carrier: a non-number channel rides None; the
/// alpha Option<f64> — the absent alpha skips the <= 0 check).
fn f_color_carrier(call: &Value) -> Option<ArcColor> {
    let color = call["color"].as_object()?;
    Some(ArcColor {
        red: color.get("red").and_then(Value::as_f64),
        green: color.get("green").and_then(Value::as_f64),
        blue: color.get("blue").and_then(Value::as_f64),
        alpha: color.get("alpha").and_then(Value::as_f64),
    })
}

/// The [f64;3] triple read from a bare value (the colors-array
/// element mirror; the f_rgb key-read delegates).
fn f_rgb_from_value(value: &Value) -> [f64; 3] {
    let arr = value
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the color triple"));
    [
        arr[0]
            .as_f64()
            .unwrap_or_else(|| panic!("the trace carries the triple channel 0")),
        arr[1]
            .as_f64()
            .unwrap_or_else(|| panic!("the trace carries the triple channel 1")),
        arr[2]
            .as_f64()
            .unwrap_or_else(|| panic!("the trace carries the triple channel 2")),
    ]
}

/// The [f64;3] triple read (the rgb fact — the key-read mirror of
/// f_rgb_from_value).
fn f_rgb(call: &Value, key: &str) -> [f64; 3] {
    f_rgb_from_value(&call[key])
}

/// The spaceThemeFromArc / clamp argument bundle (the colors
/// triples + the intensity/noise Option<f64> — null OR absent ride
/// None — the === null mirror; the overlay Option<String>; the
/// min_space_opacity HOST-EXTRACTED platform constant — 0.25 /
/// 0.3 macosx). The alias keeps the wire signature simple (the
/// type_complexity lint).
type ThemeArgs = (Vec<[f64; 3]>, Option<f64>, Option<f64>, Option<String>, f64);

fn f_theme_args(call: &Value) -> ThemeArgs {
    let colors = call["colors"]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the colors array"))
        .iter()
        .map(f_rgb_from_value)
        .collect();
    (
        colors,
        call["intensity"].as_f64(),
        call["noise"].as_f64(),
        call["overlay"].as_str().map(str::to_string),
        f_f64(call, "min_space_opacity"),
    )
}

// ================================================================
// the result encoders (the Rust-struct mirrors — the b157
// event_result_json / edit_result_json precedent)
// ================================================================

/// The arcSpaceTheme result encoder — the {colors, intensity,
/// noise, overlay} shape (the keys identical in JS and Rust; the
/// null legs ride null).
fn theme_result_json(r: &ArcThemeResult) -> Value {
    json!({
        "colors": r.colors.iter().map(|c| json!([c[0], c[1], c[2]])).collect::<Vec<_>>(),
        "intensity": r.intensity,
        "noise": r.noise,
        "overlay": r.overlay,
    })
}

/// The spaceThemeFromArc result encoder — the ArcSpaceTheme shape
/// {kind, gradient_colors, opacity, texture, texture_type} (the JS
/// type/gradientColors/textureType ride the Rust field names — the
/// Rust keyword); the entry {c, is_custom, algorithm, is_primary,
/// lightness, kind}.
fn space_theme_json(t: &ArcSpaceTheme) -> Value {
    json!({
        "kind": t.kind,
        "gradient_colors": t.gradient_colors.iter().map(|e| json!({
            "c": [e.c[0], e.c[1], e.c[2]],
            "is_custom": e.is_custom,
            "algorithm": e.algorithm,
            "is_primary": e.is_primary,
            "lightness": e.lightness,
            "kind": e.kind,
        })).collect::<Vec<_>>(),
        "opacity": t.opacity,
        "texture": t.texture,
        "texture_type": t.texture_type,
    })
}

// ================================================================
// the eight slice-1 wire functions (the pure ports — zero legs)
// ================================================================

/// The Q1960 arcProfileId wiring — the marker?.custom?._0?
/// .directoryBasename read with the typeof-string && truthy gate
/// (:112-117); the non-empty directory wins, everything else is
/// the observed default «Default» (:54).
pub(in crate::host::equivalence) fn wire_migration_utils_arc_profile_id(
    spec: &TraceSpec,
) -> Verdict {
    let marker = f_marker(&spec.call);
    let answer = arc_profile_id(&marker);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1961 arcSpaceTitle wiring — the trimmed-title-first ladder
/// (:119-124): the non-empty trimmed title wins; else the id
/// branch (the VERBATIM «thebrowser.company.defaultPersonalSpaceID»
/// -> «Personal», the rest -> «Space {index + 1}»).
pub(in crate::host::equivalence) fn wire_migration_utils_arc_space_title(
    spec: &TraceSpec,
) -> Verdict {
    let space = f_title_space(&spec.call);
    let index = f_u64(&spec.call, "index") as usize;
    let answer = arc_space_title(&space, index);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1962 arcSpaceIcon wiring — the emoji_v2-first ladder
/// (:126-137): the non-empty emoji_v2 string wins; else the
/// Number.isInteger emoji -> String.fromCodePoint (the RangeError
/// catch -> undefined — the 0..=0x10FFFF range + the lone-surrogate
/// representation limit); the missing chain -> undefined.
pub(in crate::host::equivalence) fn wire_migration_utils_arc_space_icon(
    spec: &TraceSpec,
) -> Verdict {
    let space = f_icon_source(&spec.call);
    let answer = arc_space_icon(&space);
    let result = match answer {
        Some(icon) => Value::from(icon),
        None => Value::Null,
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1963 arcColor wiring — the channels-every typeof gate +
/// the alpha <= 0 null (:144-158); the clamp [0,1] * 255 round per
/// channel (the f64 clamp is comparison-based — the NaN passes
/// through; the ±Inf legs ride the pin tables, NOT the traces).
pub(in crate::host::equivalence) fn wire_migration_utils_arc_color(spec: &TraceSpec) -> Verdict {
    let carrier = f_color_carrier(&spec.call);
    let answer = arc_color(carrier.as_ref());
    let result = match answer {
        Some(rgb) => json!([rgb[0], rgb[1], rgb[2]]),
        None => Value::Null,
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1966 colorBrightness wiring — the brightest channel scaled
/// (:221-223 — Math.round((Math.max(r, g, b) / 255) * 100); the
/// Rust +0.5-floor mirrors the half-up round on the finite domain;
/// the NaN divergence is RECORDED — the f64::max ignores NaN).
pub(in crate::host::equivalence) fn wire_migration_utils_color_brightness(
    spec: &TraceSpec,
) -> Verdict {
    let rgb = f_rgb(&spec.call, "rgb");
    let answer = color_brightness(rgb);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1964 arcSpaceTheme wiring — the 8-hop ?.-chain + the style
/// gate + the blended branches + the visit fallback (:168-219); the
/// DYNAMIC theme tree rides the Value (the B390 pair decision); the
/// seen-Set dedup + the cap 3 + the modifiers typeof gates + the
/// overlay «in» map check.
pub(in crate::host::equivalence) fn wire_migration_utils_arc_space_theme(
    spec: &TraceSpec,
) -> Verdict {
    let space = spec.call["space"].clone();
    let answer = arc_space_theme(&space);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, theme_result_json(&answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1967 spaceThemeFromArc wiring — the Arc-theme-to-Zen-theme
/// mapper (:230-255): the shared lightness (colors[0]; the
/// empty-colors crash-leg folds to 0), the entry map (index-0
/// primary), the opacity null-leg HARDCODED 0.5, the clamp legs,
/// the texture cap 15/16, the textureType ?? leg («grain»).
pub(in crate::host::equivalence) fn wire_migration_utils_space_theme_from_arc(
    spec: &TraceSpec,
) -> Verdict {
    let (colors, intensity, noise, overlay, min_space_opacity) = f_theme_args(&spec.call);
    let answer = space_theme_from_arc(
        &colors,
        intensity,
        noise,
        overlay.as_deref(),
        min_space_opacity,
    );
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, space_theme_json(&answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1968 clamp wiring — the INLINE clamp arrow of
/// spaceThemeFromArc (JS :231 — Math.min(max, Math.max(min,
/// value))); the port cell observes the clamp legs through
/// space_theme_from_arc (the overflow direction — the bin's P15;
/// the underflow direction — HAND-DERIVED from the VERBATIM
/// formula).
pub(in crate::host::equivalence) fn wire_migration_utils_clamp(spec: &TraceSpec) -> Verdict {
    let (colors, intensity, noise, overlay, min_space_opacity) = f_theme_args(&spec.call);
    let answer = space_theme_from_arc(
        &colors,
        intensity,
        noise,
        overlay.as_deref(),
        min_space_opacity,
    );
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, space_theme_json(&answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

// ================================================================
// the slice-2 helpers (the family-finale carriers — the tree
// decoders/encoders + the TWO parse doubles; f_str is the template
// duplicate — the pinned_tab_manager precedent; the cp counter takes
// the unique names per file)
// ================================================================

/// The required string fact (the f_str template duplicate — the
/// pinned_tab_manager / b156 precedent).
fn f_str<'a>(call: &'a Value, key: &str) -> &'a str {
    call[key]
        .as_str()
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
}

/// The PARSED parse double (the normalize_url witness-bin contract —
/// tests/zen_migration_normalize_url_tests.rs fake_parse):
/// "scheme://rest" -> (scheme+":", "PARSED(scheme://rest)") with the
/// ASCII scheme char domain; otherwise None (the throw leg). The REAL
/// seam is host-side FFI (the WHATWG parser) — the double is the
/// harness mirror (the B395 contract).
fn parse_parsed_double(s: &str) -> Option<(String, String)> {
    let idx = s.find("://")?;
    let scheme = &s[..idx];
    let mut chars = scheme.chars();
    let first = chars.next()?;
    if !first.is_ascii_alphabetic() {
        return None;
    }
    if !chars.all(|c| c.is_ascii_alphanumeric() || c == '+' || c == '-' || c == '.') {
        return None;
    }
    Some((format!("{scheme}:"), format!("PARSED({s})")))
}

/// The AS-IS parse double (the convert / bookmarkChildrenToItems
/// witness-bin contract — the bins' parse_seam): "scheme://rest" ->
/// (scheme+":", s) — the href IS the input; otherwise None (the
/// throw leg).
fn parse_as_is_double(s: &str) -> Option<(String, String)> {
    let idx = s.find("://")?;
    Some((format!("{}:", &s[..idx]), s.to_string()))
}

/// The BookmarkChild tree decode (the trace carrier — the snake_case
/// Rust-struct keys): child_type (None = undefined; the Gecko type
/// values are host-extract), title (falsy -> ""), url (None =
/// non-string/absent), children (absent/non-array -> empty; the
/// falsy-child skip — a null child DROPS; the scalar falsy values
/// converge to the no-push tab leg — the carrier cannot hold them).
fn f_bookmark_children(value: &Value) -> Vec<BookmarkChild> {
    match value.as_array() {
        Some(arr) => arr
            .iter()
            .filter(|c| !c.is_null())
            .map(|c| BookmarkChild {
                child_type: c.get("child_type").and_then(Value::as_i64),
                title: c
                    .get("title")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                    .map(String::from)
                    .unwrap_or_default(),
                url: c.get("url").and_then(Value::as_str).map(String::from),
                children: f_bookmark_children(c.get("children").unwrap_or(&Value::Null)),
            })
            .collect(),
        None => Vec::new(),
    }
}

/// The BookmarkItem result encode (the JS key order — the variant
/// fields mirror it): the tab entry {type, url, title}; the folder
/// entry {type, title, items} (the recursion non-empty by the
/// length-guard — probe BC4).
fn bookmark_item_json(item: &BookmarkItem) -> Value {
    match item {
        BookmarkItem::Tab { url, title } => json!({
            "type": "tab",
            "url": url.as_str(),
            "title": title.as_str(),
        }),
        BookmarkItem::Folder { title, items } => json!({
            "type": "folder",
            "title": title.as_str(),
            "items": items.iter().map(bookmark_item_json).collect::<Vec<_>>(),
        }),
    }
}

/// The MigrationItem tree decode (the flatten_tabs carrier — the
/// snake_case struct keys; title/url Option (None = null/absent);
/// items absent/non-array -> empty).
fn f_migration_items(value: &Value) -> Vec<MigrationItem> {
    match value.as_array() {
        Some(arr) => arr
            .iter()
            .map(|i| MigrationItem {
                item_type: i
                    .get("item_type")
                    .and_then(Value::as_str)
                    .map(String::from)
                    .unwrap_or_default(),
                title: i.get("title").and_then(Value::as_str).map(String::from),
                url: i.get("url").and_then(Value::as_str).map(String::from),
                items: f_migration_items(i.get("items").unwrap_or(&Value::Null)),
            })
            .collect(),
        None => Vec::new(),
    }
}

/// The MigrationItem result encode (the flattened items pass through
/// AS-IS — the key set is the carrier's four snake_case members).
fn migration_item_json(item: &MigrationItem) -> Value {
    json!({
        "item_type": item.item_type,
        "title": item.title,
        "url": item.url,
        "items": item.items.iter().map(migration_item_json).collect::<Vec<_>>(),
    })
}

/// The ConvertItem projection encode (the seven carrier members —
/// the snake_case Rust-struct keys; the member-selection surface the
/// convert body READS).
fn convert_item_json(item: &ConvertItem) -> Value {
    json!({
        "id": item.id,
        "title": item.title,
        "data_tab": item.data_tab,
        "data_tab_saved_url": item.data_tab_saved_url,
        "data_tab_saved_title": item.data_tab_saved_title,
        "data_list": item.data_list,
        "data_split_view": item.data_split_view,
    })
}

/// The ConvertEntry result encode (the JS key order — the variant
/// fields mirror it): the TAB entry {type, url, title} + the
/// CONDITIONAL renamed key (appended ONLY when true — the bool false
/// = the key ABSENT, probe CV5); the FOLDER entry {type, title,
/// items} (the recursion non-empty by the length-guard).
fn convert_entry_json(entry: &ConvertEntry) -> Value {
    match entry {
        ConvertEntry::Tab {
            url,
            title,
            renamed,
        } => {
            let mut obj = json!({
                "type": "tab",
                "url": url.as_str(),
                "title": title.as_str(),
            });
            if *renamed {
                obj["renamed"] = json!(true);
            }
            obj
        }
        ConvertEntry::Folder { title, items } => json!({
            "type": "folder",
            "title": title.as_str(),
            "items": items.iter().map(convert_entry_json).collect::<Vec<_>>(),
        }),
    }
}

/// The ArcPlan decode (the {favorites, spaces} slots — the
/// ArcPlanEntry carrier: the profile member Option (None =
/// null/absent); the absent/non-array slot -> empty).
fn f_arc_plan(value: &Value) -> ArcPlan {
    let slot = |key: &str| -> Vec<ArcPlanEntry> {
        value
            .get(key)
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .map(|e| ArcPlanEntry {
                        profile: e.get("profile").and_then(Value::as_str).map(String::from),
                    })
                    .collect()
            })
            .unwrap_or_default()
    };
    ArcPlan {
        favorites: slot("favorites"),
        spaces: slot("spaces"),
    }
}

/// The host-extract Gecko type constants (decision B6 — the Gecko
/// values are NOT port-owned; the wire rides the witness-bin
/// convention — the bins use the same arbitrary TF=2 / TB=1).
const WIRE_TYPE_FOLDER: i64 = 2;
const WIRE_TYPE_BOOKMARK: i64 = 1;

// ================================================================
// the eight slice-2 wire functions (the family finale — the B6
// host-side legs recorded; the TWO parse doubles per port)
// ================================================================

/// The Q1958 pairs wiring — the generic stride-2 splitter (JS :73-82;
/// lib.rs:150). The non-array list rides the EMPTY slice (the B236
/// host convention — the JS !Array.isArray guard has no observable
/// difference, probe PA5). The generic T rides the wire carrier
/// serde_json::Value.
pub(in crate::host::equivalence) fn wire_migration_utils_pairs(spec: &TraceSpec) -> Verdict {
    let list = spec.call["list"].as_array().cloned().unwrap_or_default();
    let answer = pairs(&list);
    let result = Value::Array(
        answer
            .into_iter()
            .map(|(a, b)| Value::Array(vec![a, b]))
            .collect(),
    );
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1959 normalizeUrl wiring — the migration URL normalizer
/// (JS :89-102; utils.rs:62 — the NON-FLAT access: the canonical
/// name COLLIDES with the DONE space_routing normalize_url Q2369 —
/// NAME-ONLY, the B355 non-flat precedent). The PARSED double rides
/// the witness-bin contract (fake_parse); the URL.isInstance leg
/// (:90-92) is HOST-side — RECORDED (the traces ride the string
/// domain only).
pub(in crate::host::equivalence) fn wire_migration_utils_normalize_url(
    spec: &TraceSpec,
) -> Verdict {
    let url = spec.call["url"].as_str();
    let answer = normalize_url(url, parse_parsed_double);
    let result = match answer {
        Some(s) => Value::String(s),
        None => Value::Null,
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1971 childrenOf wiring — the B6 HOST-SIDE adapter (decision
/// B6: Q1971 stays unported — the items-Map + parentID-fallback
/// traversal lives in src/host/migration_items.rs). The wire rides
/// the REAL adapter: from_pairs_array ingests the recorded pairs-
/// array; children_of serves the two-leg lookup; the result encodes
/// the ConvertItem projections (the seven carrier members).
pub(in crate::host::equivalence) fn wire_migration_utils_children_of(spec: &TraceSpec) -> Verdict {
    let items = MigrationItems::from_pairs_array(&spec.call["items"]);
    let parent_id = f_str(&spec.call, "parent_id");
    let answer = items.children_of(parent_id);
    let result = Value::Array(answer.iter().map(convert_item_json).collect());
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1972 convert wiring — the recursive Arc-sidebar tree
/// converter (JS :330-364; utils.rs:191). The childrenOf SEAM is the
/// B6 host-side adapter (decision B6); the AS-IS parse double rides
/// the witness-bin contract (parse_seam). The depth rides the INT
/// (the kMaxTreeDepth 32 cap is port-owned — VERBATIM).
pub(in crate::host::equivalence) fn wire_migration_utils_convert(spec: &TraceSpec) -> Verdict {
    let items = MigrationItems::from_pairs_array(&spec.call["items"]);
    let root_id = f_str(&spec.call, "root_id");
    let depth = f_u64(&spec.call, "depth") as usize;
    let children = |id: &str| items.children_of(id);
    let answer = convert(root_id, depth, &children, &parse_as_is_double);
    let result = Value::Array(answer.iter().map(convert_entry_json).collect());
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1973 filterArcPlan wiring — the Arc import-plan profile
/// filter (JS :403-413; lib.rs:109 impl-method). The falsy guard
/// (!profileId -> the SAME plan — the pointer equality is NOT
/// JSON-observable, RECORDED); the wire maps the null/absent
/// profileId to «» (the falsy case, B236). The result encodes the
/// two slots (the ArcPlanEntry carrier — the profile member).
pub(in crate::host::equivalence) fn wire_migration_utils_filter_arc_plan(
    spec: &TraceSpec,
) -> Verdict {
    let plan = f_arc_plan(&spec.call["plan"]);
    let profile_id = spec.call["profile_id"].as_str().unwrap_or("");
    let utils = ZenMigrationUtils::new();
    let answer = utils.filter_arc_plan(Arc::new(plan), profile_id);
    let result = json!({
        "favorites": answer.favorites.iter().map(|e| match &e.profile {
            Some(p) => json!({"profile": p.as_str()}),
            None => json!({"profile": null}),
        }).collect::<Vec<_>>(),
        "spaces": answer.spaces.iter().map(|e| match &e.profile {
            Some(p) => json!({"profile": p.as_str()}),
            None => json!({"profile": null}),
        }).collect::<Vec<_>>(),
    });
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1974 ofProfile wiring — the nullish-coalescing profile match
/// (JS :407-408; lib.rs:175 — the closure captured profileId, ported
/// as the free-function parameter). The ?? (nullish) substitution —
/// the EMPTY string is NOT replaced (the ?? vs || distinction, probe
/// OP6). The absent entry_profile rides null.
pub(in crate::host::equivalence) fn wire_migration_utils_of_profile(spec: &TraceSpec) -> Verdict {
    let entry_profile = spec.call["entry_profile"].as_str();
    let profile_id = f_str(&spec.call, "profile_id");
    let answer = of_profile(entry_profile, profile_id);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1979 bookmarkChildrenToItems wiring — the recursive
/// PlacesUtils-insertTree walker (JS :543-568; utils.rs:354 — the
/// leading-# private convention DROPPED, B171). The TYPE_FOLDER/
/// TYPE_BOOKMARK values are HOST-EXTRACT parameters (decision B6);
/// the wire rides the TF=2 / TB=1 witness-bin convention. The AS-IS
/// parse double rides the bin contract; the depth rides the INT.
pub(in crate::host::equivalence) fn wire_migration_utils_bookmark_children_to_items(
    spec: &TraceSpec,
) -> Verdict {
    let children = f_bookmark_children(&spec.call["children"]);
    let depth = f_u64(&spec.call, "depth") as usize;
    let answer = bookmark_children_to_items(
        &children,
        depth,
        WIRE_TYPE_FOLDER,
        WIRE_TYPE_BOOKMARK,
        &parse_as_is_double,
    );
    let result = Value::Array(answer.iter().map(bookmark_item_json).collect());
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1981 flattenTabs wiring — the folder-flattener (JS :593-597;
/// lib.rs:30 impl-method — THIN WITNESS: the ONE inline test; the
/// cells are the anchor + the replica extensions). The items pass
/// through AS-IS (the flatMap — the folder recurses); the carrier
/// decode/encode mirror the snake_case struct keys.
pub(in crate::host::equivalence) fn wire_migration_utils_flatten_tabs(spec: &TraceSpec) -> Verdict {
    let items = f_migration_items(&spec.call["items"]);
    let utils = ZenMigrationUtils::new();
    let answer = utils.flatten_tabs(items);
    let result = Value::Array(answer.iter().map(migration_item_json).collect());
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

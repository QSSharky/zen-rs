// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
//
// --- B270: the SATURATION PAIR part 1 (Q3043 —
//     tokens.mjs mergeZenTokens; the merge-operations file joins
//     the established tokens module — the B362 css_ops precedent:
//     the lib.rs ZenTokens struct stays UNTOUCHED). Cluster
//     rationale: NO family/module group has >= 2 ported rows left
//     (B269 full body-read + the B270 size=-1 gap closure — all
//     20 inline-callback/FFI rows dead); the two richest
//     survivors live in DIFFERENT modules (tokens/ +
//     live-folders/) — the saturation pair (QUESTIONS B270
//     record).

use serde_json::{json, Value};

use super::css_ops::{css_value, TokenValue};

/// Carrier for one entry of the categories table (the
/// `[...tokens]` array elements — `{name, value}` pairs): the
/// name rides owned (the port clones — the JS array-copy SHARES
/// the entry objects; the SHARED-REF aliasing is NOT
/// representable in the owned carrier — recorded divergence,
/// probe M10).
#[derive(Clone, Debug, PartialEq)]
pub struct CategoryEntry {
    /// The token name (the `--zen-*` identifier).
    pub name: String,
    /// The value leg — the FAITHFUL carrier: a string stays a
    /// string, a NUMBER stays a number (probe M11 — the B362
    /// host-stringify convention does NOT apply here because
    /// merge is a distinct function with its own faithful
    /// carrier); the materialized theme leg rides a String.
    pub value: Value,
}

/// Carrier for one Zen token fed into the merge (the
/// `loadZenTokens()` output leg — the IO itself rides the HOST,
/// B348 host-extract): name/file/categories borrow, the value
/// rides the faithful `Value` carrier, `external` tags the
/// `{}`-leg winner.
#[derive(Clone, Debug, PartialEq)]
pub struct MergeToken<'a> {
    /// The token name (`token.name` — rides into the pushed
    /// entry and the throw message).
    pub name: &'a str,
    /// The source file (`token.file` — rides into the throw
    /// message only).
    pub file: &'a str,
    /// The category list — the push order = the slice order
    /// (probe M6).
    pub categories: &'a [&'a str],
    /// The value leg — the FAITHFUL carrier (see
    /// `CategoryEntry::value`).
    pub value: Value,
    /// The `external` flag — when true the pushed value is the
    /// EMPTY object `{}` REGARDLESS of `value` (the
    /// `external ? {} : cssValue(token)` leg — probe M3/M12).
    pub external: bool,
}

/// The value leg of the pushed entry (JS :113-116 —
/// `token.external ? {} : cssValue(token)`, the non-external
/// side): the OBJECT leg REUSES the B362 `css_value` (the
/// VERBATIM light-dark template — comma-SPACE separator, probe
/// M4); the non-object leg rides the Value AS-IS (a number
/// stays a number — probe M11; `css_value` is NOT routed here
/// because its Plain leg stringifies on the host — the B362
/// convention belongs to the css-output function, not to the
/// merge). QUIRK (recorded, NOT mirrored): the light/dark legs
/// extract as `&str` — the real theme files carry color STRINGS
/// (B394 domain); a MISSING leg interpolates as "undefined"
/// (the JS `${undefined}` stringification — faithful), a
/// NON-STRING leg diverges (JS interpolates the raw value; the
/// `&str` extraction cannot).
fn materialize_value(value: &Value) -> Value {
    match value {
        Value::Object(obj) => {
            let light = obj
                .get("light")
                .and_then(Value::as_str)
                .unwrap_or("undefined");
            let dark = obj
                .get("dark")
                .and_then(Value::as_str)
                .unwrap_or("undefined");
            Value::String(css_value(TokenValue::Theme { light, dark }))
        }
        other => other.clone(),
    }
}

/// Clean-room port: the categories-table merger
/// (`mergeZenTokens`, `src/zen/tokens/tokens.mjs:98-125`,
/// Q3043 — size 22, medium): copies the table (the
/// `Object.fromEntries(Object.entries(...))` leg — the ORDERED
/// pair list rides the slice; the Object.entries INSERTION
/// order = the slice order, B269 ordered-pairs precedent), then
/// pushes every loaded token into EACH of its categories. The
/// `loadZenTokens()` IO + the CATEGORY_GROUPS expansion ride the
/// HOST (B348 host-extract — the categories arrive pre-expanded).
/// QUIRKS (recorded, NOT mirrored): the throw on an unknown
/// category is a `Result::Err` with the VERBATIM message
/// `${file}: ${name} uses unknown category "${category}"`
/// (probes M2/M8); the presence-only check — an EMPTY input
/// array `[]` is TRUTHY in JS and stays a valid push target
/// (probe M7); the `[...tokens]` copy CLONES the entries (the
/// JS SHARED-REF aliasing — recorded divergence, probe M10);
/// a table with DUPLICATE keys — JS `Object.fromEntries` keeps
/// the LAST, the slice-scan finds the FIRST (pathological
/// input; the host domain carries unique keys — recorded).
pub fn merge_zen_tokens<'t, 'k>(
    table: &[(&'t str, Vec<CategoryEntry>)],
    tokens: &[MergeToken<'k>],
) -> Result<Vec<(&'t str, Vec<CategoryEntry>)>, String> {
    // JS :100-105 — const merged = Object.fromEntries(
    //     Object.entries(tokensTable).map(([category, tokens])
    //         => [category, [...tokens]])); — the ordered pair
    //     list (the insertion order is the slice order — probe
    //     M9); the entries clone (the divergence above).
    let mut merged: Vec<(&'t str, Vec<CategoryEntry>)> = table
        .iter()
        .map(|(category, entries)| (*category, entries.clone()))
        .collect();
    // JS :106-121 — for (const token of loadZenTokens()) { for
    //     (const category of token.categories) { ... } } — the
    //     push order = the token order (probe M5); the
    //     per-category order = the categories slice order
    //     (probe M6).
    for token in tokens {
        for category in token.categories {
            // JS :108-112 — if (!merged[category]) { throw new
            //     Error(`${token.file}: ${token.name} uses
            //     unknown category "${category}"`); } — the
            //     presence-only check (the empty array stays a
            //     valid target — probe M7); the VERBATIM
            //     message (probes M2/M8). The throw discards
            //     the partial merge — the same observable as
            //     the JS exception (the merged table is
            //     unreachable after the throw).
            let slot = merged
                .iter_mut()
                .find(|(existing, _)| *existing == *category)
                .ok_or_else(|| {
                    format!(
                        "{}: {} uses unknown category \"{}\"",
                        token.file, token.name, category
                    )
                })?;
            // JS :113-116 — merged[category].push({ name:
            //     token.name, value: token.external ? {} :
            //     cssValue(token) }); — the external leg WINS
            //     (the EMPTY object `{}` — the key EXISTS, NOT
            //     undefined/null; probes M3/M12); the theme leg
            //     reuses the B362 css_value (no template dup).
            slot.1.push(CategoryEntry {
                name: token.name.to_string(),
                value: if token.external {
                    json!({})
                } else {
                    materialize_value(&token.value)
                },
            });
        }
    }
    Ok(merged)
}

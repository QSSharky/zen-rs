// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

pub struct ZenMods {
    pub mods_data_file: PathBuf,
    pub mods_root_path: PathBuf,
    pub update_pref: String,
}

pub struct Mod {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub style: String,
    pub readme: String,
    pub preferences: Option<String>,
}

impl ZenMods {
    pub fn new(mods_data_file: PathBuf, mods_root_path: PathBuf, update_pref: String) -> Self {
        Self {
            mods_data_file,
            mods_root_path,
            update_pref,
        }
    }

    pub async fn get_mods(&self) -> Result<HashMap<String, Mod>, String> {
        // Mocked
        Ok(HashMap::new())
    }

    pub async fn remove_mod(&self, mod_id: &str, trigger_update: bool) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub async fn enable_mod(&self, mod_id: &str) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub async fn disable_mod(&self, mod_id: &str) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub async fn update_mods(&self, mods: Option<HashMap<String, Mod>>) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub fn trigger_mods_update(&self) {
        // Mocked
    }

    pub async fn install_mod(&self, mod_data: Mod) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub async fn check_for_mod_changes(&self) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub async fn request_mod(&self, mod_id: &str) -> Result<Option<Mod>, String> {
        // Mocked
        Ok(None)
    }

    pub async fn is_mod_installed(&self, mod_id: &str) -> bool {
        // Mocked
        false
    }

    fn get_mod_folder(&self, mod_id: &str) -> PathBuf {
        self.mods_root_path.join(mod_id)
    }
}

/// Clean-room port of the private `styleSheetPath` getter (`nsZenMods`, `ZenMods.mjs:52-54`, Q2002)
/// details: archive/FUNCTIONS_modules_B052.md.
#[must_use]
pub fn style_sheet_path(
    profile_dir: &str,
    join: impl FnOnce(&str, &str, &str) -> String,
) -> String {
    join(profile_dir, "chrome", "zen-themes.css")
}

/// Clean-room port of the `updatePref` getter (`nsZenMods`, `ZenMods.mjs:412-414`, Q2020)
/// details: archive/FUNCTIONS_modules_B053.md.
#[must_use]
pub fn update_pref() -> &'static str {
    "zen.mods.updated-value-observer"
}

/// Clean-room port of the private method `handleDisableMods` (`nsZenMods`, `ZenMods.mjs:56-58`, Q2003)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn handle_disable_mods(rebuild_mods_stylesheet: impl FnOnce()) {
    rebuild_mods_stylesheet()
}

/// Clean-room port of the private method `getStylesheetPathForMod` (`nsZenMods`, `ZenMods.mjs:60-62`, Q2004)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn get_stylesheet_path_for_mod(
    mod_folder: &str,
    join: impl FnOnce(&str, &str) -> String,
) -> String {
    join(mod_folder, "chrome.css")
}

/// Clean-room port of the `modsRootPath` getter (`nsZenMods`, `ZenMods.mjs:416-418`, Q2021)
/// details: archive/FUNCTIONS_modules_B054.md.
#[must_use]
pub fn mods_root_path(profile_dir: &str, join: impl FnOnce(&str, &str, &str) -> String) -> String {
    join(profile_dir, "chrome", "zen-themes")
}

/// Clean-room port of the `modsDataFile` getter (`nsZenMods`, `ZenMods.mjs:420-422`, Q2022)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn mods_data_file(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, "zen-themes.json")
}

// --- B349: the ZenMods «mod-theme naming» pair ---
//
// DENSE-CLUSTER POLICY MINIMUM — the largest connected clean group of
// ONE module (src/zen/mods): the mod → theme naming/formatting
// utilities composeModApiUrl (Q2015, call-site :682 download-flow) +
// sanitizeModName (Q2019, call-sites :184 + the settings consumer).
// The private/public method conventions are DROPPED by the port
// (plain functions — the B171/B344 precedent). The regex statics ride
// the history.rs precedent (static LazyLock<Regex> + expect); the
// patterns ride VERBATIM (the mission regex convention — the regex
// crate `replace_all` subsumes the JS `/g` flag).

use regex::Regex;
use std::sync::LazyLock;

// JS: const WHITESPACE_RE = /\s/g;   (ZenMods.mjs:11)
static WHITESPACE_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s").expect("statically valid whitespace pattern"));

// JS: const NON_NAME_RE = /[^A-Za-z_-]+/g;   (ZenMods.mjs:12)
static NON_NAME_RE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"[^A-Za-z_-]+").expect("statically valid non-name pattern"));

// --- Q2014: compareVersions (ZenMods.mjs:292) ---

/// JS: `Number(token)` mirror for the VERSION-SEGMENT grammar (the
/// wave_path js_number house precedent shape, scoped to the version
/// domain): the empty token is 0; the shape is an optional single
/// `-`, digits with AT MOST one `.` and at least one digit —
/// anything else is NaN; the shape-valid magnitude that overflows
/// f64 maps to ±INFINITY (the JS Number overflow leg). The
/// divergences RECORDED (the realistic version domain: the integer
/// segments): the whitespace trim, the exponents, the hex literals,
/// the "Infinity" literal and the "+" prefix are NOT modelled (JS
/// Number accepts them — the port answers NaN; probe P8 pins the
/// NaN leg).
fn version_segment_number(segment: &str) -> f64 {
    // JS: Number("") === 0.
    if segment.is_empty() {
        return 0.0;
    }
    let (negative, body) = match segment.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, segment),
    };
    let mut seen_dot = false;
    let mut digits = 0;
    for c in body.chars() {
        if c == '.' {
            if seen_dot {
                return f64::NAN;
            }
            seen_dot = true;
        } else if c.is_ascii_digit() {
            digits += 1;
        } else {
            return f64::NAN;
        }
    }
    if digits == 0 {
        return f64::NAN;
    }
    // Shape-validated decimal: the parse succeeds for every in-range
    // value; an Err can only be the f64 overflow → ±Infinity (the
    // JS Number overflow leg).
    match segment.parse::<f64>() {
        Ok(value) => value,
        Err(_) => {
            if negative {
                f64::NEG_INFINITY
            } else {
                f64::INFINITY
            }
        }
    }
}

/// Clean-room port: the version comparison predicate
/// (`#compareVersions(version1, version2)`,
/// `src/zen/mods/ZenMods.mjs:292-319`, Q2014 — size 28; POOL-FILTER
/// RECONSIDERATION #7 batch, step 0: the size>20 clean-reason pool
/// re-scan — the ONLY FULLY CLEAN candidate, zero FFI/DOM). The
/// private `#` convention is DROPPED (a plain function — the
/// compose_mod_api_url house precedent). SEMANTICS: the function
/// answers "is version1 STRICTLY LESS than version2" — NOT a
/// three-way compare (the name/semantics divergence RECORDED —
/// FINDINGS; the caller :546 composes `!compareVersions(new, cur
/// ?? "0.0.0") && new != cur` — an update is found when new > cur).
/// DOMAIN (RECORDED — QUESTIONS B388): the caller :546 passes
/// STRINGS ("x.y.z" mod versions) — the STRING leg (:296/:300
/// `toString().split(".")`) is the ONLY modelled leg; the OBJECT
/// branch (typeof === "object" — the in-place zero-substitution
/// mutation of the CALLER array — the JS :304-309) and the
/// NUMBER-input leg ((5).toString()) are RECORDED divergences
/// (unreachable from the caller). QUIRKS (probe b388_probe.js 15/15
/// — Node v24 host-language reimplementation): (1) result flips
/// true ONLY via the numeric < leg (:310-313 — the FIRST true
/// breaks — probes P2/P4/P10/P11); (2) the LOOSE != leg (:314-316):
/// between TWO strings it IS the string compare — the numeric
/// equality does NOT save "01" vs "1" (probe P14 — the < leg is
/// NUMERIC, not lexicographic); (3) the undefined legs (:304-309)
/// substitute the NUMBER 0: padding-0 vs "0" STRING COERCES equal
/// (probe P6 — the zero-substitution quirk; "1.0" behaves as
/// "1.0.0"), while the EMPTY STRING vs "0" (BOTH strings) BREAKS
/// (probe P7 — the two-strings leg divergence); (4) the NaN legs:
/// NaN < x is FALSE (IEEE — probe P8); IDENTICAL non-numeric
/// segments CONTINUE through the string-equal leg (probe P9); (5)
/// the trailing-dot quirk: "1.0." behaves as "1.0" (the empty
/// segment vs the padding-0 coercion — probe P13); (6) the EQUAL
/// versions finish the loop -> false (probe P1; the function NEVER
/// answers equality). PURE over the inputs (the string leg — the
/// object-branch mutation is RECORDED, not modelled).
#[must_use]
pub fn compare_versions(version1: &str, version2: &str) -> bool {
    // JS :296/:300 — the STRING leg: toString() is the identity for
    // strings; split(".") yields the segments.
    let v1: Vec<&str> = version1.split(".").collect();
    let v2: Vec<&str> = version2.split(".").collect();
    // JS :293 — let result = false.
    let mut result = false;
    // JS :303 — the loop over Math.max(both lengths).
    for i in 0..v1.len().max(v2.len()) {
        // The undefined legs (the JS :304-309 zero-substitution —
        // the NUMBER 0 rides in the comparisons; the object-branch
        // in-place mutation of the CALLER array is RECORDED).
        let sa = v1.get(i).copied();
        let sb = v2.get(i).copied();
        let na = sa.map_or(0.0, version_segment_number);
        let nb = sb.map_or(0.0, version_segment_number);
        // JS :310-313 — if (Number(version1[i]) < Number(version2[i]))
        //     { result = true; break; } — the FIRST true flips +
        //     breaks (the NaN legs: IEEE false — probe P8).
        if na < nb {
            result = true;
            break;
        }
        // JS :314-316 — if (version1[i] != version2[i]) { break; } —
        //     the LOOSE != leg: between TWO strings it IS the string
        //     compare (probe P7/P14); a substituted NUMBER 0 vs a
        //     string COERCES (the "0"/"" legs equal — probe P6/P13).
        let unequal = match (sa, sb) {
            (Some(x), Some(y)) => x != y,
            (Some(x), None) => version_segment_number(x) != 0.0,
            (None, Some(y)) => version_segment_number(y) != 0.0,
            // undefined == undefined — structurally unreachable (the
            // loop bound guarantees >=1 Some leg); the conservative
            // equal answer (the loose == semantics).
            (None, None) => false,
        };
        if unequal {
            break;
        }
    }
    result
}

// --- Q2015: composeModApiUrl (ZenMods.mjs:321) ---

/// Clean-room port: the mod theme-store URL builder
/// (`composeModApiUrl`, `src/zen/mods/ZenMods.mjs:321-324`, Q2015 —
/// size 4): the PURE template — the URL rides VERBATIM (the B227
/// literal precedent). The private `#` convention is DROPPED (a plain
/// function — the B171 precedent). QUIRK: `mod_id` rides RAW — NO
/// encodeURIComponent (spaces/slashes/Cyrillic ride as-is — probe
/// CA2/CA4; the empty id yields the DOUBLE-SLASH segment — probe
/// CA3). The original comment ("keeping theme here as it would
/// require changes to CI to change the name") pins the intentional
/// "theme" path segments — FINDINGS, not fixed. PURE — no seams
/// (probe CA5/CA6/CA7).
#[must_use]
pub fn compose_mod_api_url(mod_id: &str) -> String {
    // JS: return `https://zen-browser.github.io/theme-store/themes/${modId}/theme.json`;
    format!("https://zen-browser.github.io/theme-store/themes/{mod_id}/theme.json")
}

// --- Q2019: sanitizeModName (ZenMods.mjs:407) ---

/// Clean-room port: the mod-name sanitizer (`sanitizeModName`,
/// `src/zen/mods/ZenMods.mjs:407-410`, Q2019 — size 4): the two-hop
/// replaceAll chain — WHITESPACE_RE (/\s/g) to "-", then NON_NAME_RE
/// (/[^A-Za-z_-]+/g) to "" — the patterns ride VERBATIM (the
/// history.rs static precedent; `replace_all` subsumes the `/g`
/// flag). QUIRKS (all pinned, none fixed): (1) the
/// OPTIONAL-CHAINING leg — `aName?.` short-circuits on null/
/// undefined and the template stringifies `undefined` — the None
/// leg answers "theme-undefined" (probe SN4; the Option<&str>
/// shape models the faithful observable behavior — the QUESTIONS.md
/// record); (2) the prefix is "theme-" NOT "mod-" (the original
/// comment: backwards compatibility — FINDINGS); (3) CASE
/// PRESERVED — no toLowerCase (probe SN1); (4) DIGITS ARE STRIPPED
/// (NON_NAME_RE excludes 0-9 — probe SN2/SN11); (5) hyphen +
/// underscore SURVIVE (the allowed class — probe SN3/SN10); (6) a
/// CONSECUTIVE special run collapses to ONE removal (the `+`
/// quantifier — probe SN8). PURE over the input (probe SN11).
#[must_use]
pub fn sanitize_mod_name(a_name: Option<&str>) -> String {
    // JS: return `theme-${aName?.replaceAll(WHITESPACE_RE, "-")?.replaceAll(NON_NAME_RE, "")}`;
    let Some(a_name) = a_name else {
        // JS quirk: `aName?.` short-circuits on null/undefined and
        // the template stringifies `undefined` => "theme-undefined".
        return "theme-undefined".to_string();
    };
    // JS: aName.replaceAll(WHITESPACE_RE, "-") — every whitespace
    // char becomes a hyphen (probe SN6).
    let spaced = WHITESPACE_RE.replace_all(a_name, "-");
    // JS: .replaceAll(NON_NAME_RE, "") — everything outside
    // [A-Za-z_-] strips (runs collapse — the `+` quantifier).
    let cleaned = NON_NAME_RE.replace_all(&spaced, "");
    // JS: `theme-${...}` — the "theme-" prefix, NOT "mod-"
    // (backwards compatibility — the original comment).
    format!("theme-{cleaned}")
}

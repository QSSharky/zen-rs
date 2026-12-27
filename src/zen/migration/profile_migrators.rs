// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room port of the Dia profile migrator's static identity getters
//! from `src/zen/migration/ZenProfileMigrators.sys.mjs`
//! (`DiaProfileMigrator`, `:194`). All three static identity getters are
//! ported here: `key` (Q1998), `displayNameL10nID` (Q1999) and
//! `brandImage` (Q2000).
//!
//! B261 (2026-12-27): the ZenProfileMigrators PLUMBING cluster —
//! `get_source_profiles` (Q1987, :32), `get_last_used_date` (Q1992,
//! :110), `get_sidebar_path` (Q1993, :122) and `read_sidebar_plan`
//! (Q1994, :130): the Arc-profile plumbing legs (the all-profiles
//! prepend + the last-used max + the sidebar path + the sidebar
//! plan). Access route: the migration family module-path + the flat
//! re-export line in mod.rs (the B395/B397 non-flat rule covers the
//! utils family only — these four names are collision-free repo-wide).

use super::lib::ArcPlan;

/// Port-owned LOCAL module constants (the B359 `MAX_CACHE_ENTRIES` /
/// B260 `SCHEMA_URL`+`CACHE_FILE` precedent — a LOCAL constant is NOT
/// a Gecko value, so the B178 host-injection rule does not cover it;
/// the port owns them, VERBATIM).
///
/// `SIDEBAR_FILE` — original :127 (the Arc sidebar filename).
/// `ALL_PROFILES_ID` — original :23 (`kAllProfilesId`).
/// `ALL_PROFILES_LABEL_ID` — original :38 (the l10n message id).
/// `ALL_PROFILES_FALLBACK` — original :41 (the `name || ...` fallback).
const SIDEBAR_FILE: &str = "StorableSidebar.json";
const ALL_PROFILES_ID: &str = "zen-all-profiles";
const ALL_PROFILES_LABEL_ID: &str = "migration-zen-all-profiles-label";
const ALL_PROFILES_FALLBACK: &str = "All profiles";

/// Clean-room port of the `key` static getter (`DiaProfileMigrator.key`, `ZenProfileMigrators.sys.mjs:195-197`, Q1998)
/// details: archive/FUNCTIONS_modules_B051.md.
#[must_use]
pub fn key() -> &'static str {
    "dia"
}

/// Clean-room port of the `displayNameL10nID` static getter (`DiaProfileMigrator.displayNameL10nID` (Q1998,Q1999)
/// details: archive/FUNCTIONS_modules_B051.md.
#[must_use]
pub fn display_name_l10n_id() -> &'static str {
    "migration-wizard-migrator-display-name-dia"
}

/// Clean-room port of the `brandImage` static getter (`DiaProfileMigrator.brandImage`, `ZenProfileMigrators.sys.mjs:203-205` (Q1998,Q2000)
/// details: archive/FUNCTIONS_modules_B051.md.
#[must_use]
pub fn brand_image() -> &'static str {
    "chrome://browser/content/zen-images/migration/dia.png"
}

/// Clean-room port: the Arc sidebar path resolution (`_getSidebarPath`,
/// `src/zen/migration/ZenProfileMigrators.sys.mjs:122-128`, Q1993 —
/// size 7): the `_getChromeUserDataPathIfExists` leg (:123 — the
/// Firefox-base ambient result, host-extracted as `Option<&str>`, the
/// K8 pattern) gates on the JS FALSY (:124 `if (!dataPath)` — null AND
/// the empty string answer null, the B359 A8 truthiness precedent);
/// the present leg (:127) composes `PathUtils.join(PathUtils.parent(
/// dataPath), "StorableSidebar.json")` — BOTH PathUtils calls ride the
/// host seams IN THAT ORDER (parent FIRST), the VERBATIM filename
/// rides the port (the `SIDEBAR_FILE` constant). The underscore
/// convention is DROPPED (B171). Probe b261_probe.js 28/28 (pins
/// M1-M7).
#[must_use]
pub fn get_sidebar_path(
    data_path: Option<&str>,
    parent_dir: impl FnOnce(&str) -> String,
    join_path: impl FnOnce(String, &'static str) -> String,
) -> Option<String> {
    // JS :124 — the falsy gate: null AND "" answer null (the seams
    // never run).
    let data_path = data_path.filter(|path| !path.is_empty())?;
    // JS :127 — the nested call: parent FIRST, then join with the
    // VERBATIM filename.
    let parent = parent_dir(data_path);
    Some(join_path(parent, SIDEBAR_FILE))
}

/// Clean-room port: the Arc last-used date max (`getLastUsedDate`,
/// `src/zen/migration/ZenProfileMigrators.sys.mjs:110-120`, Q1992 —
/// size 11): the date list (:111 — `[await super.getLastUsedDate()]`,
/// the Firefox-base ambient result, host-provided as `base_time_ms`)
/// gains the Arc sidebar mtime when present (:112-118 — the
/// `_getSidebarPath` cluster-member result + `IOUtils.stat` + the
/// `.catch(() => null)` + the `if (info)` truthy gate — ALL host-side:
/// B133 try-catch/ambient convention; the port receives the resolved
/// `Option<i64>` mtime, None = no path OR stat failed OR info falsy);
/// the answer (:119) is `new Date(Math.max(...dates.map(getTime)))` —
/// the SIGNED max IN the port (i64 ms covers the JS Date range; the
/// `new Date` rewrap rides the host). The null-base edge (super
/// answering null would throw in JS on `.getTime()`) is host-side
/// responsibility. The underscore convention is DROPPED (B171). Probe
/// b261_probe.js 28/28 (pins D1-D7).
#[must_use]
pub fn get_last_used_date(base_time_ms: i64, sidebar_mtime_ms: Option<i64>) -> i64 {
    // JS :111 — the base leg: the super date is always in the list.
    let mut best = base_time_ms;
    // JS :116 — the mtime leg: the info-truthy push (None = the
    // absent/stat-failed/falsy leg — no push).
    if let Some(mtime) = sidebar_mtime_ms {
        // JS :119 — Math.max: the SIGNED comparison.
        if mtime > best {
            best = mtime;
        }
    }
    best
}

/// Clean-room port: the Arc sidebar plan read (`_readSidebarPlan`,
/// `src/zen/migration/ZenProfileMigrators.sys.mjs:130-145`, Q1994 —
/// size 16): the path leg (:131 — the `get_sidebar_path` cluster-member
/// result, host-wired; the FALSY gate :132 `!sidebarPath` — null AND
/// "" answer null, the B359 A8 precedent), the exists gate (:132 —
/// `IOUtils.exists` rides the `file_exists` seam), the plan build
/// (:135-140 — the `IOUtils.readJSON` -> `ZenMigrationUtils
/// .parseArcSidebar` -> `ZenMigrationUtils.filterArcPlan(aProfile?.id)`
/// chain — ALL ambient: the R3-stub family + IOUtils ride ONE host
/// seam IN THAT ORDER, the B133/B260-cache precedent; `profile_id` is
/// the host-extracted `aProfile?.id` — None = the absent profile, the
/// undefined mirror, K8), and the empty-rule (:141-143 —
/// `!plan.spaces.length && !plan.favorites.length` answers null; the
/// rule lives IN the port — the B345 `ArcPlan` carrier gives it the
/// concrete slots). A throwing build chain rejects in JS (no catch
/// here — the caller `_getSidebarResource` :149-154 catches); the
/// seam has no Result — propagation is host-side. The underscore
/// convention is DROPPED (B171). Probe b261_probe.js 28/28 (pins
/// P1-P7).
#[must_use]
pub fn read_sidebar_plan(
    sidebar_path: Option<String>,
    profile_id: Option<String>,
    file_exists: impl FnOnce(&str) -> bool,
    build_plan: impl FnOnce(&str, Option<String>) -> ArcPlan,
) -> Option<ArcPlan> {
    // JS :132 — the falsy-path gate: null AND "" answer null (the
    // exists seam never runs).
    let path = sidebar_path.filter(|path| !path.is_empty())?;
    // JS :132 — the exists gate: the missing file answers null.
    if !file_exists(&path) {
        return None;
    }
    // JS :135-140 — the build chain (readJSON -> parse -> filter) IN
    // ORDER, host-side inside the seam; the profile id rides AS-IS.
    let plan = build_plan(&path, profile_id);
    // JS :141-143 — the empty rule: BOTH slots empty answer null.
    if plan.spaces.is_empty() && plan.favorites.is_empty() {
        return None;
    }
    // JS :144 — the plan returns AS-IS.
    Some(plan)
}

/// Clean-room port: the all-profiles prepend (`getSourceProfiles`,
/// `src/zen/migration/ZenProfileMigrators.sys.mjs:32-44`, Q1987 —
/// size 13; the `withAllProfiles(Base)` class leg): the super result
/// (:33 — `await super.getSourceProfiles()`, host-linearized B133)
/// gates on the JS SHAPE (:34 `!Array.isArray(profiles) ||
/// profiles.length < 2` — the NON-array AND the short-array legs
/// return the super result AS-IS with the l10n seam NEVER running);
/// the long-array leg (:37-43) resolves the label (the seam carries
/// the VERBATIM `ALL_PROFILES_LABEL_ID`; the `.catch(() => null)` leg
/// answers None, host-side) and prepends the
/// `{id: ALL_PROFILES_ID, name: name || ALL_PROFILES_FALLBACK}` entry
/// — the FALSY name mirror (:41, B359 A8: "" falls back, "0" is
/// truthy) — then spreads the super array IN ORDER (:42, content
/// intact). The Value-level shape mirrors the isArray gate IN the
/// port (the arc_readers Value-family precedent). The method lives
/// inside the `withAllProfiles` class factory (:30-31 — the factory
/// itself is Q1990, NS). Probe b261_probe.js 28/28 (pins S1-S7).
#[must_use]
pub fn get_source_profiles(
    super_profiles: &serde_json::Value,
    format_label: impl FnOnce(&'static str) -> Option<String>,
) -> serde_json::Value {
    // JS :34 — the shape gate, leg 1: the non-array result returns
    // AS-IS (the label seam never runs).
    let profiles = match super_profiles.as_array() {
        Some(profiles) => profiles,
        None => return super_profiles.clone(),
    };
    // JS :34 — the shape gate, leg 2: fewer than 2 entries returns
    // AS-IS (the label seam never runs).
    if profiles.len() < 2 {
        return super_profiles.clone();
    }
    // JS :37-39 — the label: formatValue(VERBATIM id).catch(() =>
    // null) — the host seam answers None on the catch leg.
    let name = format_label(ALL_PROFILES_LABEL_ID);
    // JS :41 — `name || "All profiles"`: the falsy mirror (None or
    // "" fall back; "0" is truthy — B359 A8).
    let name_value = match name {
        Some(value) if !value.is_empty() => value,
        _ => ALL_PROFILES_FALLBACK.to_string(),
    };
    // JS :40-43 — the prepend: the all-profiles entry FIRST, then
    // the spread (order + content intact).
    let mut entries = Vec::with_capacity(profiles.len() + 1);
    entries.push(serde_json::json!({ "id": ALL_PROFILES_ID, "name": name_value }));
    entries.extend(profiles.iter().cloned());
    serde_json::Value::Array(entries)
}

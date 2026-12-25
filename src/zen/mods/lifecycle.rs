// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// The B203 cluster calls the PURE DONE ports directly (the
// marketplace.rs build_mods_list sanitize_mod_name precedent).
use crate::zen::mods::lib::{compare_versions, compose_mod_api_url};

// --- B242: the mod-data lifecycle quartet (:598/:609/:620/:708) ---
//
// Module note (B242): the ZenMods.mjs METHOD ports live in THIS
// family module, NOT in lib.rs — the scaffold mock methods inside
// `impl ZenMods` (enable_mod/disable_mod/update_mods/
// is_mod_installed, the early-era scaffolding) already carry the
// canonical names IN THE SAME FILE, and the per-file duplicate
// detector (check-duplicates `scan_rs`) flags a repeated canonical
// `fn NAME` within one file. A family module keeps the ports free
// of that collision (the marketplace.rs / marketplace_child.rs /
// marketplace_parent.rs split precedent). The twins enable_mod /
// disable_mod ALSO collide cross-file with the gZenMarketplaceManager
// ports in marketplace.rs (zen-settings.js:173-183, Q0010/Q0011 —
// flat-exported + test binaries taken) — resolved by the boosts
// get_element_by_id precedent: NOT re-exported at the mods level;
// the canonical paths are zen::mods::lifecycle::enable_mod /
// ::disable_mod.

// --- Q2033: enableMod (ZenMods.mjs:598) ---

/// Clean-room port: the mod enabler (`enableMod(modId)`,
/// `src/zen/mods/ZenMods.mjs:598-607`, Q2033 — size 10): FOUR
/// legs — `getMods()` (Q2024 — s=28 complex NOT_STARTED; seam by
/// the unported-covering rule; the mods map is an OPAQUE handle,
/// the plain bracket `mods[modId]` — NO `?.` — a null getMods
/// result crashes host-side, recorded); `mod.name` — a PLAIN read
/// riding the argument (the serialize_tab precedent); the
/// console.warn leg with the VERBATIM template «[ZenMods]:
/// Enabling mod ${mod.name}» — port-owned (the B237 log-template
/// precedent), the name rides the leg; `mod.enabled = true` — the
/// mutation leg (the B240 w-seam precedent); the
/// `IOUtils.writeJSON(this.modsDataFile, mods)` leg — modsDataFile
/// a PLAIN value (the serialize_tab precedent). The async shape:
/// sync-port models the leg sequence; the Promise wrapper is
/// host-side (the B239 convention). Legs: 4 (probe
/// b242_probe.js P1 witnesses).
pub fn enable_mod(
    mod_id: &str,
    mod_name: &str,
    data_file: &str,
    get_mods: impl FnOnce() -> u64,
    log_warn: impl FnOnce(&str),
    set_enabled: impl FnOnce(u64, &str, bool),
    write_json: impl FnOnce(&str, u64),
) {
    // JS: const mods = await this.getMods();
    let mods = get_mods();
    // JS: const mod = mods[modId]; — the host-side lookup; the
    // mod.name read rides as the PLAIN argument.
    // JS: console.warn(`[ZenMods]: Enabling mod ${mod.name}`);
    log_warn(&format!("[ZenMods]: Enabling mod {}", mod_name));
    // JS: mod.enabled = true;
    set_enabled(mods, mod_id, true);
    // JS: await IOUtils.writeJSON(this.modsDataFile, mods);
    write_json(data_file, mods);
}

// --- Q2034: disableMod (ZenMods.mjs:609) ---

/// Clean-room port: the mod disabler (`disableMod(modId)`,
/// `src/zen/mods/ZenMods.mjs:609-618`, Q2034 — size 10): the
/// EXACT MIRROR of enable_mod — the same four-leg order; the
/// template flips to «[ZenMods]: Disabling mod ${mod.name}» and
/// the mutation to `mod.enabled = false`. Legs: 4 (probe
/// b242_probe.js P2 witnesses).
pub fn disable_mod(
    mod_id: &str,
    mod_name: &str,
    data_file: &str,
    get_mods: impl FnOnce() -> u64,
    log_warn: impl FnOnce(&str),
    set_enabled: impl FnOnce(u64, &str, bool),
    write_json: impl FnOnce(&str, u64),
) {
    // JS: const mods = await this.getMods();
    let mods = get_mods();
    // JS: const mod = mods[modId]; — the host-side lookup.
    // JS: console.warn(`[ZenMods]: Disabling mod ${mod.name}`);
    log_warn(&format!("[ZenMods]: Disabling mod {}", mod_name));
    // JS: mod.enabled = false;
    set_enabled(mods, mod_id, false);
    // JS: await IOUtils.writeJSON(this.modsDataFile, mods);
    write_json(data_file, mods);
}

// --- Q2035: updateMods (ZenMods.mjs:620) ---

/// Clean-room port: the mods writer (`updateMods(mods =
/// undefined)`, `src/zen/mods/ZenMods.mjs:620-627`, Q2035 — size
/// 8): the FALSY-PARAMETER guard — `if (!mods)` — None mirrors
/// undefined/null (the JS default parameter `= undefined`); ANY
/// provided map — INCLUDING an EMPTY one (JS objects are truthy)
/// — skips the fallback (the B238 truthiness family); the
/// fallback leg `getMods()` (the Q2024 seam); then the
/// `IOUtils.writeJSON(this.modsDataFile, mods)` leg (modsDataFile
/// PLAIN); then `checkForModChanges()` (Q2038 — s=19 DEFERRED;
/// the seam by the unported-covering rule). Legs: 3 (falsy arm) /
/// 2 (truthy arm) (probe b242_probe.js P3 witnesses). Flat-
/// exported at the mods level (no twin).
pub fn update_mods(
    mods: Option<u64>,
    data_file: &str,
    get_mods: impl FnOnce() -> u64,
    write_json: impl FnOnce(&str, u64),
    check_for_mod_changes: impl FnOnce(),
) {
    // JS: if (!mods) { mods = await this.getMods(); }
    let mods = match mods {
        Some(handle) => handle,
        None => get_mods(),
    };
    // JS: await IOUtils.writeJSON(this.modsDataFile, mods);
    write_json(data_file, mods);
    // JS: await this.checkForModChanges(); — the Q2038 seam.
    check_for_mod_changes();
}

// --- Q2040: isModInstalled (ZenMods.mjs:708) ---

/// Clean-room port: the install predicate (`isModInstalled(modId)`,
/// `src/zen/mods/ZenMods.mjs:708-711`, Q2040 — size 4): the
/// `getMods()` seam returns Option — None mirrors a NULL result;
/// the `mods?.[modId]` OPTIONAL-CHAIN short-circuit — null mods →
/// undefined WITHOUT the lookup leg (the read seam NEVER runs);
/// present mods → the entry read seam — None for an absent key OR
/// a falsy entry (null — the checkForModChanges `if (!mod)` guard
/// witnesses that entries CAN be null), Some(handle) for a truthy
/// entry; the return is the JS `Boolean(...)` truthiness mirror
/// (`is_some()`). Legs: 1 (null mods) / 2 (the lookup runs)
/// (probe b242_probe.js P4 witnesses). Flat-exported at the mods
/// level (no twin).
pub fn is_mod_installed(
    mod_id: &str,
    get_mods: impl FnOnce() -> Option<u64>,
    read_mod_entry: impl FnOnce(u64, &str) -> Option<u64>,
) -> bool {
    // JS: const mods = await this.getMods();
    let mods = match get_mods() {
        // JS: mods?.[modId] — the optional-chain short-circuit.
        None => return false,
        Some(handle) => handle,
    };
    // JS: return Boolean(mods?.[modId]); — the truthiness mirror.
    read_mod_entry(mods, mod_id).is_some()
}

// --- B202: the mod-data lifecycle quartet #2 (:428/:580/:629/:661) ---
//
// Module note (B202): the B242 DEFERRED list continuation
// (QUESTIONS #37) — the SAME family module: all four canonical
// names are ALREADY carried by the scaffold mock methods inside
// `impl ZenMods` (lib.rs — the B242 per-file collision lesson,
// the B242 note (4) prescribes the family module for exactly
// these heads). The twins rule: remove_mod joins enable_mod /
// disable_mod — marketplace.rs carries the flat name (Q0009
// zen-settings.js:167, the B061 era) — NOT re-exported at the
// mods level, the canonical path zen::mods::lifecycle::remove_mod;
// get_mods / trigger_mods_update / check_for_mod_changes carry NO
// twin — flat-exported (the is_mod_installed / update_mods
// precedent).

// The corrupted-file toast id — VERBATIM («zen-themes-corrupted»).
const CORRUPTED_TOAST_ID: &str = "zen-themes-corrupted";

// The toast timeout — VERBATIM ms (8000).
const CORRUPTED_TOAST_TIMEOUT_MS: u64 = 8000;

// --- Q2024: getMods (ZenMods.mjs:428) ---

/// The readJSON answer — the JS-level verdict the port's validity
/// gate needs (the port CANNOT inspect an OPAQUE handle — the
/// verdict rides the seam): Threw (the promise rejection — `mods`
/// keeps the initial {}), Null (resolved to null — the validity
/// throw), NonObject (resolved to a non-object — the validity
/// throw; the invalid value's handle rides), Object (resolved to
/// an object — the map handle).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModsRead {
    /// JS: IOUtils.readJSON rejected — `mods` keeps its initial {}.
    Threw,
    /// JS: resolved to null — `mods === null` throws.
    Null,
    /// JS: resolved to a non-object — `typeof mods !== "object"`
    /// throws; the invalid value's handle rides.
    NonObject(u64),
    /// JS: resolved to an object — the valid map handle.
    Object(u64),
}

/// The getMods answer — the JS value shape at the RETURN point:
/// Empty (the `{}` literal — the absent-file creation OR the
/// post-catch return when the read threw), Null (the null-resolve
/// validity path), Invalid (the non-object validity path — the
/// handle rides), Map (the valid map — the handle rides).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModsAnswer {
    /// JS: `{}` — the empty object.
    Empty,
    /// JS: null.
    Null,
    /// JS: the invalid non-object value — its handle rides.
    Invalid(u64),
    /// JS: the valid map — its handle rides.
    Map(u64),
}

/// Clean-room port: the mods-map reader (`getMods()`,
/// `src/zen/mods/ZenMods.mjs:428-455`, Q2024 — size 28): the
/// file-absent guard (`exists` — the FIRST guard sits OUTSIDE any
/// try — a rejection rejects the whole promise host-side, NO port
/// leg); the absent leg writes the EMPTY object literal and
/// returns it; the read leg — the validity gate (`mods === null ||
/// typeof mods !== "object"` — the verdict rides the ModsRead
/// seam; the thrown Error("Mods data file is invalid") NEVER
/// surfaces — the BARE catch swallows it); the catch leg (the
/// reset-write + the toast — the chain
/// Services.wm.getMostRecentWindow("navigator:browser").
/// gZenUIManager.showToast is HOST-SIDE, the id + timeout ride
/// port-owned VERBATIM). THE RETURN QUIRK VERTICAL: the throw
/// paths return what `mods` HOLDS at the catch — Threw keeps the
/// initial {} (the assignment never ran — Empty), Null returns
/// null (the reassignment DID run — NOT {}), NonObject returns
/// the invalid value verbatim. Legs: 2 (absent — exists +
/// write_empty) / 2 (valid — exists + read) / 4 (the three throw
/// paths — exists + read + write_empty + toast) (probe
/// b202_probe.js P1 witnesses).
#[must_use]
pub fn get_mods(
    data_file: &str,
    exists: impl FnOnce(&str) -> bool,
    read_json: impl FnOnce(&str) -> ModsRead,
    write_json_empty: impl FnOnce(&str),
    show_toast: impl FnOnce(&str, u64),
) -> ModsAnswer {
    // JS: if (!(await IOUtils.exists(this.modsDataFile))) {
    if !exists(data_file) {
        // JS: await IOUtils.writeJSON(this.modsDataFile, {}); —
        // the empty-object literal; the port owns the WRITE
        // INTENT, the host owns the JSON.
        write_json_empty(data_file);
        // JS: return {};
        return ModsAnswer::Empty;
    }
    // JS: let mods = {}; — the initial value the QUIRK vertical
    // below turns on; JS: try { mods = await IOUtils.readJSON
    // (this.modsDataFile); if (mods === null || typeof mods !==
    // "object") { throw new Error("Mods data file is invalid"); }
    // } catch { ... } — the verdict mapping:
    match read_json(data_file) {
        // JS: the valid object — NO throw, NO catch; return mods.
        ModsRead::Object(handle) => ModsAnswer::Map(handle),
        // JS: the rejection — mods KEEPS the initial {}; the
        // catch fires: the reset-write + the toast; return {}.
        ModsRead::Threw => {
            write_json_empty(data_file);
            show_toast(CORRUPTED_TOAST_ID, CORRUPTED_TOAST_TIMEOUT_MS);
            ModsAnswer::Empty
        }
        // JS: null — the validity throw — the catch; mods HOLDS
        // null: the QUIRK — the error path returns null, NOT {}.
        ModsRead::Null => {
            write_json_empty(data_file);
            show_toast(CORRUPTED_TOAST_ID, CORRUPTED_TOAST_TIMEOUT_MS);
            ModsAnswer::Null
        }
        // JS: a non-object — the validity throw — the catch; mods
        // HOLDS the invalid value: the QUIRK — returned verbatim.
        ModsRead::NonObject(handle) => {
            write_json_empty(data_file);
            show_toast(CORRUPTED_TOAST_ID, CORRUPTED_TOAST_TIMEOUT_MS);
            ModsAnswer::Invalid(handle)
        }
    }
}

// --- Q2032: removeMod (ZenMods.mjs:580) ---

/// Clean-room port: the mod remover (`removeMod(modId,
/// triggerUpdate = true)`, `src/zen/mods/ZenMods.mjs:580-596`,
/// Q2032 — size 17): the mod-folder computation rides as the
/// PLAIN argument (getModFolder Q2023 — the PRIVATE scaffold
/// method, B165: RECORDED not wired; the get_stylesheet_path_for_mod
/// mod_folder precedent); the console.warn leg VERBATIM «[ZenMods]:
/// Removing mod ${modPath}»; the IOUtils.remove leg — the options
/// literal {recursive: true, ignoreAbsent: true} is HOST-WIRING
/// detail (the boosts makeDirectory precedent); then getMods →
/// delete → writeJSON (the B242 leg shapes); the conditional
/// trigger tail — the JS default parameter `= true` fires ONLY on
/// undefined (None mirrors it → TRUE; Some rides verbatim — QUIRK:
/// a null argument would be falsy WITHOUT the default — the
/// Option shape cannot express null, recorded); triggerModsUpdate
/// rides the seam (Q2036 — ported THIS batch; the seam keeps the
/// B242 host-wiring boundary). Legs: 6 (trigger on) / 5 (off)
/// (probe b202_probe.js P2 witnesses).
#[allow(clippy::too_many_arguments)]
pub fn remove_mod(
    mod_id: &str,
    mod_path: &str,
    data_file: &str,
    trigger_update: Option<bool>,
    log_warn: impl FnOnce(&str),
    remove_path: impl FnOnce(&str),
    get_mods: impl FnOnce() -> u64,
    delete_mod: impl FnOnce(u64, &str),
    write_json: impl FnOnce(&str, u64),
    trigger_mods_update: impl FnOnce(),
) {
    // JS: const modPath = this.getModFolder(modId); — the folder
    // computation is host-side (Q2023 RECORDED); it rides the
    // PLAIN argument.
    // JS: console.warn(`[ZenMods]: Removing mod ${modPath}`);
    log_warn(&format!("[ZenMods]: Removing mod {}", mod_path));
    // JS: await IOUtils.remove(modPath, { recursive: true,
    //     ignoreAbsent: true }); — the options literal host-side.
    remove_path(mod_path);
    // JS: const mods = await this.getMods();
    let mods = get_mods();
    // JS: delete mods[modId];
    delete_mod(mods, mod_id);
    // JS: await IOUtils.writeJSON(this.modsDataFile, mods);
    write_json(data_file, mods);
    // JS: if (triggerUpdate) { this.triggerModsUpdate(); } — the
    // default parameter: None (undefined) → TRUE.
    if trigger_update.unwrap_or(true) {
        trigger_mods_update();
    }
}

// --- Q2036: triggerModsUpdate (ZenMods.mjs:629) ---

/// Clean-room port: the update-pref toggler (`triggerModsUpdate()`,
/// `src/zen/mods/ZenMods.mjs:629-634`, Q2036 — size 6): ONE
/// toggle hop — `Services.prefs.setBoolPref(this.updatePref,
/// !Services.prefs.getBoolPref(this.updatePref))`; the JS argument
/// evaluation runs getBoolPref BEFORE setBoolPref (the order
/// pinned); Services is a bare chrome global (FFI-side — the kbs
/// conflictsEnabled precedent); the key rides as the PLAIN
/// argument (the updatePref member read — the B242 data_file
/// precedent; the update_pref() port Q2020 is the host-side
/// supply). Legs: 2 (get → set) (probe b202_probe.js P3
/// witnesses).
pub fn trigger_mods_update(
    pref_key: &str,
    set_bool_pref: impl FnOnce(&str, bool),
    get_bool_pref: impl FnOnce(&str) -> bool,
) {
    // JS: !Services.prefs.getBoolPref(this.updatePref) — the
    // second argument evaluates FIRST.
    let current = get_bool_pref(pref_key);
    // JS: Services.prefs.setBoolPref(this.updatePref, ...);
    set_bool_pref(pref_key, !current);
}

// --- Q2038: checkForModChanges (ZenMods.mjs:661) ---

/// Clean-room port: the changes sweeper (`checkForModChanges()`,
/// `src/zen/mods/ZenMods.mjs:661-679`, Q2038 — size 19): getMods →
/// the Object.entries walk (the insertion order rides the seam's
/// ordered slice — the kbs Object.entries precedent; the entry
/// value Option mirrors a FALSY entry — null — the is_mod_installed
/// doc witnesses); the per-entry try/catch — the falsy guard
/// continues WITHOUT legs; the getModFolder computation per-entry
/// rides the seam (Q2023 RECORDED); the exists leg — Err carries
/// the stringified thrown value (the welcome_ops seam contract);
/// QUIRK: installMod NEVER throws (its FULL internal try/catch —
/// Q2037 DEFERRED, the unported-covering seam) — the only throw
/// source is the exists leg; the catch logs «[ZenMods]: Error
/// checking for mod changes» + the detail; the trigger tail fires
/// UNCONDITIONALLY after the loop. Legs: 3 (empty entries —
/// get_mods + entries + trigger) / 5 (one present entry) / 6 (one
/// absent entry — install) / 6 (one throwing entry — error)
/// (probe b202_probe.js P4 witnesses).
pub fn check_for_mod_changes(
    get_mods: impl FnOnce() -> u64,
    entries: impl FnOnce(u64) -> Vec<(String, Option<u64>)>,
    mut get_mod_folder: impl FnMut(&str) -> String,
    mut exists: impl FnMut(&str) -> Result<bool, String>,
    mut install_mod: impl FnMut(u64),
    mut log_error: impl FnMut(&str, String),
    trigger_mods_update: impl FnOnce(),
) {
    // JS: const mods = await this.getMods();
    let mods = get_mods();
    // JS: for (const [modId, mod] of Object.entries(mods)) { —
    // the seam delivers the ORDERED slice (insertion order); the
    // JS `mod` binding rides `mod_entry` (keyword escape).
    for (mod_id, mod_entry) in entries(mods) {
        // JS: try { if (!mod) { continue; } — the falsy guard;
        // the continue skips the entry WITHOUT legs.
        let Some(mod_handle) = mod_entry else {
            continue;
        };
        // JS: if (!(await IOUtils.exists(this.getModFolder(modId)))) {
        //     await this.installMod(mod); }
        // } catch (e) { console.error(template, e); } — the seam
        // contract: Err = the stringified thrown value.
        match exists(&get_mod_folder(&mod_id)) {
            // JS: exists — the installed mod; NO install leg.
            Ok(true) => {}
            // JS: absent — the installer leg (NEVER throws — its
            // internal catch owns every failure).
            Ok(false) => install_mod(mod_handle),
            // JS: the throw — the catch arm; the VERBATIM
            // template + the detail ride the log leg.
            Err(detail) => log_error("[ZenMods]: Error checking for mod changes", detail),
        }
    }
    // JS: this.triggerModsUpdate(); — UNCONDITIONAL after the loop.
    trigger_mods_update();
}

// --- B203: the install/update cluster (:326/:533/:537/:575/:636/:681) ---
//
// Module note (B203): the B242 DEFERRED list continuation
// (QUESTIONS #37) — the install/update heads of ZenMods.mjs:
// downloadUrlToFile (Q2016) + checkForModsUpdates (Q2029) + the
// Q2030 map / Q2031 filter lambdas + installMod (Q2037) +
// requestMod (Q2039). The lambda rows OCCUPY the literal names
// map / filter IN THIS MODULE (the spring_ops.rs / callbacks_ops.rs
// precedent) — the FUTURE ZenMods lambda rows (Q2008/Q2012/Q2026/
// Q2028) MUST NOT reuse them here (E0428) — a separate ops module
// (QUESTIONS B203); map/filter are NOT flat-re-exported (the full
// paths zen::mods::lifecycle::map / ::filter). The pure DONE
// ports Q2014 compare_versions / Q2015 compose_mod_api_url ride
// the DIRECT call (the marketplace precedent — the header use).

// The fetch verdict of download_url_to_file — the JS response
// shape the port needs (the seam resolves fetch + text into ONE
// answer: the JS catch leg cannot tell a fetch rejection from a
// text rejection from the port-owned !ok throw — they CONVERGE).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadFetch {
    /// JS: response.ok — the response.text() body rides (the
    /// TextEncoder-encode is HOST-SIDE — the port owns the WRITE
    /// INTENT, the B202 get_mods write-empty precedent).
    Ok(String),
    /// JS: !response.ok — the status rides; the port THROWS the
    /// VERBATIM «HTTP error!...» Error (the retry catch owns it —
    /// NOT an out-throw).
    Http(u64),
    /// JS: fetch() or response.text() REJECTED — the stringified
    /// value rides (the catch leg logs it).
    Threw(String),
}

// --- Q2016: downloadUrlToFile (ZenMods.mjs:326) ---

/// Clean-room port: the asset downloader (`#downloadUrlToFile(url,
/// path, maxRetries = 3, retryDelayMs = 500)`,
/// `src/zen/mods/ZenMods.mjs:326-377`, Q2016 — size 52): the
/// HTTPS guard sits BEFORE the retry loop — BOTH throw sources
/// ESCAPE the function (the Result Err — the VERBATIM messages
/// port-owned; the URL-parse detail is DISCARDED — the original
/// parse message NEVER surfaces, QUIRK); the protocol compare is
/// VERBATIM «https:» (the WHATWG protocol string carries the
/// colon); the retry loop (`attempt < maxRetries` — the defaults
/// 3/500 fire ONLY on undefined — the Option None mirrors, the
/// B202 remove_mod precedent); the !ok answer — the port-owned
/// VERBATIM «HTTP error! status: {status} for url: {url}» throw
/// INSIDE the try (the retry catch owns it — NOT an immediate
/// failure); the success leg — text → write → `return; // to exit
/// the loop`; the catch leg — attempt++; the LAST attempt logs
/// VERBATIM and RETURNS SILENTLY (QUIRK: the exhaustion NEVER
/// throws — installMod sees NOTHING); otherwise the VERBATIM warn
/// template + the setTimeout sleep. maxRetries=0 — the loop never
/// runs (unreachable via installMod — recorded). Legs: 1 (each
/// guard) / 2 (success — fetch + write) / 2 per failed attempt
/// (warn + sleep; the last — error) (probe b203_probe.js P1
/// witnesses).
#[allow(clippy::too_many_arguments)]
pub fn download_url_to_file(
    url: &str,
    path: &str,
    max_retries: Option<u32>,
    retry_delay_ms: Option<u64>,
    parse_protocol: impl FnOnce(&str) -> Result<String, String>,
    mut fetch: impl FnMut(&str) -> DownloadFetch,
    write_file: impl FnOnce(&str, &str),
    mut log_error: impl FnMut(&str, &str, String),
    mut log_warn: impl FnMut(&str, &str, String),
    mut sleep: impl FnMut(u64),
) -> Result<(), String> {
    // JS: try { parsed = new URL(url); } catch { throw new Error(
    //     `[ZenMods]: Invalid mod asset URL: ${url}`); } — the
    // parse detail is DISCARDED (the port owns the VERBATIM throw).
    let protocol = match parse_protocol(url) {
        Ok(protocol) => protocol,
        Err(_) => return Err(format!("[ZenMods]: Invalid mod asset URL: {}", url)),
    };
    // JS: if (parsed.protocol !== "https:") { throw new Error(
    //     `[ZenMods]: Refusing non-HTTPS mod asset URL: ${url}`); }
    if protocol != "https:" {
        return Err(format!(
            "[ZenMods]: Refusing non-HTTPS mod asset URL: {}",
            url
        ));
    }
    // JS: let attempt = 0; — the defaults ride ONLY on undefined.
    let max_retries = max_retries.unwrap_or(3);
    let retry_delay_ms = retry_delay_ms.unwrap_or(500);
    let mut attempt = 0u32;
    // JS: while (attempt < maxRetries) { try { ... } catch (e) { ... } }
    while attempt < max_retries {
        // JS: try { const response = await fetch(url); if
        //     (!response.ok) { throw new Error(`HTTP error! status:
        //     ${response.status} for url: ${url}`); } const data =
        //     await response.text(); ... } catch (e) { ... } — the
        // THREE failure sources CONVERGE into ONE detail.
        let detail = match fetch(url) {
            // JS: the success leg — the body rides; the encode is
            // HOST-SIDE; JS: return; // to exit the loop
            DownloadFetch::Ok(text) => {
                write_file(path, &text);
                return Ok(());
            }
            // JS: the port-owned VERBATIM throw — the catch owns it.
            DownloadFetch::Http(status) => {
                format!("HTTP error! status: {} for url: {}", status, url)
            }
            // JS: the fetch/text rejection — the stringified value.
            DownloadFetch::Threw(detail) => detail,
        };
        // JS: attempt++;
        attempt += 1;
        // JS: if (attempt >= maxRetries) { console.error(
        //     "[ZenMods]: Error downloading file after retries", url, e); }
        if attempt >= max_retries {
            // QUIRK: the exhaustion logs and RETURNS — no throw.
            log_error(
                "[ZenMods]: Error downloading file after retries",
                url,
                detail,
            );
        } else {
            // JS: console.warn(`[ZenMods]: Download failed (attempt
            //     ${attempt} of ${maxRetries}), retrying in
            //     ${retryDelayMs}ms...`, url, e); — the template
            // interpolates the EFFECTIVE (post-default) values.
            log_warn(
                &format!(
                    "[ZenMods]: Download failed (attempt {} of {}), retrying in {}ms...",
                    attempt, max_retries, retry_delay_ms
                ),
                url,
                detail,
            );
            // JS: await new Promise(res => setTimeout(res, retryDelayMs));
            sleep(retry_delay_ms);
        }
    }
    // JS: the loop exit (exhaustion) — silent undefined (QUIRK).
    Ok(())
}

// The per-mod input of the Q2030 map callback — the host-side
// field reads of `currentMod` ride as PLAIN values (the B242
// serialize_tab precedent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModUpdateInput {
    /// JS: currentMod.id — the requestMod arg + the removeMod arg
    /// + the warn template + the mods-assignment key.
    pub mod_id: String,
    /// JS: currentMod.name — the warn template ride.
    pub mod_name: String,
    /// JS: currentMod.version — the ?? "0.0.0" substitution + the
    /// loose != leg + the warn template ride (None = undefined).
    pub version: Option<String>,
    /// JS: currentMod.enabled — the w-seam mutation value (B240).
    pub enabled: bool,
}

// The map callback answer — the JS return shape at the RETURN
// points of the Q2030 lambda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapOutcome {
    /// JS: return possibleNewModVersion — the update object's
    /// handle rides (the filter seam keeps it).
    Updated(u64),
    /// JS: return null — the !guard / the comparison / the catch
    /// legs (all three CONVERGE — the filter seam drops it).
    Null,
}

// --- Q2029: checkForModsUpdates (ZenMods.mjs:533) ---

/// Clean-room port: the updates checker (`checkForModsUpdates()`,
/// `src/zen/mods/ZenMods.mjs:533-578`, Q2029 — size 46): getMods
/// → the Object.values walk (the insertion order rides the
/// seam's ordered slice — the B202 check_for_mod_changes
/// precedent; the Null/Invalid getMods answers — Object.values
/// THROWS → the promise rejects HOST-SIDE, NO port leg — the B202
/// get_mods vertical precedent) → Promise.all over the Q2030 map
/// seam (the lambda NEVER rejects — its internal catch owns every
/// failure; the Vec order = the values order) → updateMods runs
/// ALWAYS (the MUTATED mods map — QUIRK CASCADE: Q2035 →
/// write_json + check_for_mod_changes → the trigger tail — host
/// wiring) → the Q2031 filter seam keeps the strict-null
/// survivors IN ORDER. The per-mod body rides the map seam (the
/// host closure encapsulates lifecycle::map with the request /
/// version / mutation / remove / set seams — the B202 same-batch
/// seam precedent). Legs: 3 (empty — get_mods + values +
/// update_mods + filter) / 3 per mod (map + update_mods + the
/// filter decision) (probe b203_probe.js P4 witnesses).
#[must_use]
pub fn check_for_mods_updates(
    get_mods: impl FnOnce() -> u64,
    values: impl FnOnce(u64) -> Vec<ModUpdateInput>,
    map_one: impl FnMut(ModUpdateInput) -> MapOutcome,
    update_mods: impl FnOnce(u64),
    mut keep: impl FnMut(MapOutcome) -> bool,
) -> Vec<MapOutcome> {
    // JS: const mods = await this.getMods();
    let mods = get_mods();
    // JS: const updates = await Promise.all(Object.values(mods).map(
    //     async currentMod => {...})); — the map lambda NEVER
    // rejects (internal catch) → every answer settles; the Vec
    // order = the Object.values order.
    let updates: Vec<MapOutcome> = values(mods).into_iter().map(map_one).collect();
    // JS: await this.updateMods(mods); — ALWAYS (the mutated map).
    update_mods(mods);
    // JS: return updates.filter(update => { return update !== null; });
    updates.into_iter().filter(|update| keep(*update)).collect()
}

// --- Q2030: map (ZenMods.mjs:537) ---

/// Clean-room port: the update-check callback (the Q2030 `map`
/// lambda of checkForModsUpdates, `src/zen/mods/ZenMods.mjs:537-571`,
/// Q2030 — size 35): the per-mod body of Promise.all — the
/// requestMod seam (Q2039 — ported THIS batch; the seam keeps the
/// B202 host-wiring boundary); the !guard — the falsy answer
/// (Falsy/Null) returns Null WITHOUT the compare leg; the
/// response-version read — the seam Err carries the stringified
/// TypeError (undefined → toString throws; null → the index
/// throws — QUIRK: the missing version field is an ERROR path,
/// NOT a no-update); the compare — the DIRECT call of the pure
/// Q2014 port (true ONLY for new<cur — NEVER equality); the
/// ?? "0.0.0" leg VERBATIM (the None substitutes); the update
/// condition — !compare && the loose != (the string-vs-string leg
/// IS the string compare — the Q2014 doc; the string-vs-undefined
/// leg is ALWAYS unequal — recorded); the order: warn (the
/// VERBATIM port-owned template — the undefined current version
/// interpolates as «undefined») → mutation (the w-seam, B240) →
/// removeMod(id, false) seam (the reject rides the catch) →
/// mods[id] = obj (the set seam) → return obj; the catch leg —
/// the VERBATIM «[ZenMods]: Error checking for mod updates» + the
/// stringified detail → Null. QUIRK: the removeMod reject leaves
/// the mutation DONE and the set leg SKIPPED. Legs: 1 (!guard) /
/// 2 (no update — request + compare) / 5 (update — request +
/// compare + warn + remove + set) / 2+ (the catch paths) (probe
/// b203_probe.js P4 witnesses).
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn map(
    mods: u64,
    input: ModUpdateInput,
    request_mod: impl FnOnce(&str) -> RequestOutcome,
    response_version: impl FnOnce(u64) -> Result<String, String>,
    set_enabled: impl FnOnce(u64, bool),
    remove_mod: impl FnOnce(&str, bool) -> Result<(), String>,
    set_mod: impl FnOnce(u64, &str, u64),
    log_warn: impl FnOnce(&str),
    mut log_error: impl FnMut(&str, String),
) -> MapOutcome {
    // JS: const possibleNewModVersion = await this.requestMod(currentMod.id);
    let possible = request_mod(&input.mod_id);
    // JS: if (!possibleNewModVersion) { return null; } — the falsy
    // guard (the Falsy primitive AND the null CONVERGE — the handle
    // rides nowhere).
    let possible_handle = match possible {
        RequestOutcome::Value(handle) => handle,
        RequestOutcome::Falsy(_) => return MapOutcome::Null,
        RequestOutcome::Null => return MapOutcome::Null,
    };
    // JS: this.#compareVersions(possibleNewModVersion.version, ...)
    // — inside the try: the missing version field THROWS
    // (undefined.toString() / the null-index TypeError — the
    // stringified detail rides the seam Err).
    let new_version = match response_version(possible_handle) {
        Ok(version) => version,
        // JS: catch (e) { console.error("[ZenMods]: Error checking
        //     for mod updates", e); return null; }
        Err(detail) => {
            log_error("[ZenMods]: Error checking for mod updates", detail);
            return MapOutcome::Null;
        }
    };
    // JS: currentMod.version ?? "0.0.0" — the nullish substitution
    // VERBATIM (the ?? fires ONLY on null/undefined).
    let current_version = input.version.as_deref().unwrap_or("0.0.0");
    // JS: if (!this.#compareVersions(new.version, cur ?? "0.0.0")
    //     && new.version != cur.version) {
    if !compare_versions(&new_version, current_version) {
        // JS: the loose != leg — the RAW current version (NOT the
        // substituted one); the string-vs-undefined answer is
        // ALWAYS unequal (a string NEVER loose-equals undefined).
        let unequal = match input.version.as_deref() {
            Some(current) => new_version != current,
            None => true,
        };
        if unequal {
            // JS: console.warn(`[ZenMods]: Mod update found for mod
            //     ${currentMod.name} (${currentMod.id}), current:
            //     ${currentMod.version}, new: ${possibleNewModVersion.version}`);
            // — the undefined current version interpolates as
            // «undefined» (the JS template semantics).
            let current_display = input.version.as_deref().unwrap_or("undefined");
            log_warn(&format!(
                "[ZenMods]: Mod update found for mod {} ({}) current: {}, new: {}",
                input.mod_name, input.mod_id, current_display, new_version
            ));
            // JS: possibleNewModVersion.enabled = currentMod.enabled;
            set_enabled(possible_handle, input.enabled);
            // JS: await this.removeMod(currentMod.id, false); — the
            // reject rides the catch (the mutation ABOVE already ran).
            if let Err(detail) = remove_mod(&input.mod_id, false) {
                log_error("[ZenMods]: Error checking for mod updates", detail);
                return MapOutcome::Null;
            }
            // JS: mods[currentMod.id] = possibleNewModVersion;
            set_mod(mods, &input.mod_id, possible_handle);
            // JS: return possibleNewModVersion;
            return MapOutcome::Updated(possible_handle);
        }
    }
    // JS: return null; (the comparison leg died).
    MapOutcome::Null
}

// --- Q2031: filter (ZenMods.mjs:575) ---

/// Clean-room port: the updates filter callback (the Q2031
/// `filter` lambda of checkForModsUpdates,
/// `src/zen/mods/ZenMods.mjs:575-577`, Q2031 — size 3): the
/// STRICT !== null verdict — the Null answer dies; Updated
/// survives. QUIRK: strict null (NOT falsy) — an undefined answer
/// WOULD survive the JS filter, but the Q2030 map NEVER produces
/// one (only Updated/Null — recorded, unreachable). Legs: 1 / 1
/// (probe b203_probe.js P4-S9 witnesses).
#[must_use]
pub fn filter(update: MapOutcome) -> bool {
    // JS: return update !== null; — the strict-null verdict.
    !matches!(update, MapOutcome::Null)
}

// --- Q2037: installMod (ZenMods.mjs:636) ---

/// Clean-room port: the mod installer (`installMod(mod)`,
/// `src/zen/mods/ZenMods.mjs:636-659`, Q2037 — size 24): the
/// NEVER-THROWS shape — the FULL internal try/catch owns every
/// failure (the CONVENTIONS §9 line, B202); the modPath join +
/// the three asset joins — the PathUtils.join seam (the family
/// path precedent); IOUtils.makeDirectory — the options literal
/// {ignoreExisting: true} is HOST-WIRING detail (the B242
/// remove_mod precedent; the Result Err = the stringified
/// rejection); the THREE download legs — the asset names VERBATIM
/// («chrome.css» / «readme.md» / «preferences.json»); the
/// preferences falsy guard (None = undefined/null SKIPS;
/// Some("") — the empty string is FALSY — SKIPS too, the B238
/// truthiness family); the download seam carries the guard throw
/// as Err (the host closure encapsulates download_url_to_file
/// with the defaults + its own seams — the B202 same-batch seam
/// precedent); QUIRK: a retry-exhausted download returns
/// SILENTLY (Q2016 — the exhaustion never throws) — installMod
/// sees NOTHING and finishes "ok". The catch leg — the VERBATIM
/// console.error + mod.id + the stringified detail. Legs: 4
/// (happy — make_dir + 3 downloads) / 3 (no preferences) / 2+
/// (the catch paths) (probe b203_probe.js P2 witnesses).
#[allow(clippy::too_many_arguments)]
pub fn install_mod(
    mod_id: &str,
    style_url: &str,
    readme_url: &str,
    preferences_url: Option<&str>,
    mods_root_path: &str,
    mut join_path: impl FnMut(&str, &str) -> String,
    make_directory: impl FnOnce(&str) -> Result<(), String>,
    mut download: impl FnMut(&str, &str) -> Result<(), String>,
    log_error: impl FnOnce(&str, &str, String),
) {
    // JS: try { ... } catch (e) { console.error(...) } — the WHOLE
    // body sits in the try; the catch owns every throw.
    let outcome: Result<(), String> = (|| {
        // JS: const modPath = PathUtils.join(this.modsRootPath, mod.id);
        let mod_path = join_path(mods_root_path, mod_id);
        // JS: await IOUtils.makeDirectory(modPath, { ignoreExisting: true });
        make_directory(&mod_path)?;
        // JS: await this.#downloadUrlToFile(mod.style, PathUtils.join(
        //     modPath, "chrome.css"));
        download(style_url, &join_path(&mod_path, "chrome.css"))?;
        // JS: await this.#downloadUrlToFile(mod.readme, PathUtils.join(
        //     modPath, "readme.md"));
        download(readme_url, &join_path(&mod_path, "readme.md"))?;
        // JS: if (mod.preferences) { await this.#downloadUrlToFile(
        //     mod.preferences, PathUtils.join(modPath, "preferences.json")); }
        if let Some(prefs) = preferences_url {
            // JS: "" is FALSY — the guard SKIPS the leg.
            if !prefs.is_empty() {
                download(prefs, &join_path(&mod_path, "preferences.json"))?;
            }
        }
        Ok(())
    })();
    // JS: catch (e) { console.error("[ZenMods]: Error installing mod", mod.id, e); }
    if let Err(detail) = outcome {
        log_error("[ZenMods]: Error installing mod", mod_id, detail);
    }
}

// --- Q2039: requestMod (ZenMods.mjs:681) ---

// The fetch verdict of request_mod — the JS response shape the
// port needs. The fetch AWAIT sits OUTSIDE any try — a rejection
// rejects the whole promise HOST-SIDE (the B202 get_mods exists
// precedent): the seam NEVER answers a rejection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RequestFetch {
    /// JS: data.ok — json() resolved to a TRUTHY value — the
    /// handle rides (the return value).
    Json(u64),
    /// JS: data.ok — json() resolved to a FALSY primitive (0 / ""
    /// / false) — the handle rides (requestMod returns the value
    /// AS-IS — QUIRK; the map !guard turns it null).
    JsonFalsy(u64),
    /// JS: data.ok — json() REJECTED — the stringified detail
    /// rides (the catch leg logs it).
    JsonThrew(String),
    /// JS: !data.ok — the status rides (the error leg logs it).
    NotOk(u64),
}

// The request_mod answer — the JS return shape at the RETURN
// points (:694 obj / :705 null).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RequestOutcome {
    /// JS: the parsed TRUTHY object — the handle rides (map
    /// consumes it: the version read + the mutation + the set).
    Value(u64),
    /// JS: the falsy resolved value returned AS-IS — the handle
    /// rides (the map !guard → null; QUIRK recorded — the
    /// theme.json object is truthy in practice).
    Falsy(u64),
    /// JS: null — the explicit return after the logged failure
    /// (!ok leg / json-reject leg) or the null-resolved json
    /// (downstream !null — indistinguishable, merged).
    Null,
}

/// Clean-room port: the store requester (`requestMod(modId)`,
/// `src/zen/mods/ZenMods.mjs:681-706`, Q2039 — size 26): the URL
/// compose — the DIRECT call of the pure Q2015 port (the
/// marketplace precedent; the RAW mod_id rides — NO
/// encodeURIComponent — the Q2015 QUIRK); the console.warn leg
/// VERBATIM port-owned; the fetch await sits OUTSIDE any try — a
/// rejection rejects the whole promise HOST-SIDE (the B202
/// get_mods exists precedent — the seam NEVER answers a
/// rejection; the options literal {mode: "no-cors"} is
/// HOST-WIRING detail — QUIRK recorded: a strict no-cors answer
/// is OPAQUE (ok=false) — the runtime territory, NOT fixed); the
/// ok leg — json() — a rejection logs VERBATIM and FALLS THROUGH
/// to the shared `return null` (QUIRK: NOT a re-throw); the !ok
/// leg — logs VERBATIM + the STATUS (the stringified detail);
/// the resolved value rides AS-IS — the truthiness verdict splits
/// Value / Falsy. Legs: 2 (the ok path — warn + fetch) / 2 (the
/// !ok path) / 3 (the json-threw path) (probe b203_probe.js P3
/// witnesses).
#[must_use]
pub fn request_mod(
    mod_id: &str,
    fetch: impl FnOnce(&str) -> RequestFetch,
    log_warn: impl FnOnce(&str),
    log_error: impl FnOnce(&str, String),
) -> RequestOutcome {
    // JS: const url = this.#composeModApiUrl(modId); — the Q2015
    // pure port (the DIRECT call — the family precedent).
    let url = compose_mod_api_url(mod_id);
    // JS: console.warn(`[ZenMods]: Fetching mod ${modId} info from ${url}`);
    log_warn(&format!(
        "[ZenMods]: Fetching mod {} info from {}",
        mod_id, url
    ));
    // JS: const data = await fetch(url, { mode: "no-cors" }); —
    // OUTSIDE the try; the options literal is host-side.
    match fetch(&url) {
        // JS: if (data.ok) { try { const obj = await data.json();
        //     return obj; } — the value rides AS-IS.
        RequestFetch::Json(handle) => RequestOutcome::Value(handle),
        RequestFetch::JsonFalsy(handle) => RequestOutcome::Falsy(handle),
        // JS: catch (e) { console.error(`[ZenMods]: Error parsing
        //     mod ${modId} info:`, e); } — the FALL-THROUGH to the
        // shared return null.
        RequestFetch::JsonThrew(detail) => {
            log_error(
                &format!("[ZenMods]: Error parsing mod {} info:", mod_id),
                detail,
            );
            RequestOutcome::Null
        }
        // JS: else { console.error(`[ZenMods]: Error fetching mod
        //     ${modId} info:`, data.status); }
        RequestFetch::NotOk(status) => {
            log_error(
                &format!("[ZenMods]: Error fetching mod {} info:", mod_id),
                status.to_string(),
            );
            RequestOutcome::Null
        }
    }
}

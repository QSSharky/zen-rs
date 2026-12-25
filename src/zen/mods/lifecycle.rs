// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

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

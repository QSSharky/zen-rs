// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B205: the «preferences ops» family (Q2008/Q2025/Q2026/Q2027/
// Q2028) ---
//
// Module note (B205): the ops module is the QUESTIONS B203
// prescription — the FUTURE ZenMods lambda rows (Q2008 map :87 /
// Q2012 map :185 / Q2026 filter :471 / Q2028 map :500) may NOT
// reuse the literal names `map`/`filter` in lifecycle.rs (the
// «one canonical name per name» policy — lifecycle.rs OCCUPIES
// them since B203); the zen:: glob collision check came back clean
// (the B401 manager_ops lesson). Q2008 and Q2028 are IDENTICAL
// map-lambda bodies (ZenMods.mjs:87-95 inside #rebuildModsStylesheet
// == :500-508 inside init) — ONE port `map` serves BOTH attributions
// (the B203 alternative (1) — prefixed twins like `rebuild_map` —
// is REJECTED: the literal-name precedent for lambda rows). The
// names `map`/`filter`/`init` carry twins (lifecycle::map /
// lifecycle::filter / marketplace::init — the last FLAT-exported at
// the mods level) — ops::map / ::filter / ::init are NON-FLAT (the
// B242/twins rule + the mod.rs B203 NOTE; full paths
// zen::mods::ops::map / ::filter / ::init). `get_mod_preferences` +
// the ModsMapInput / ModsMapOutput / PreferenceEntry carriers carry
// NO twin — FLAT-exported (the B202 no-twin precedent). The
// Q2027 init port joins the family — it consumes the Q2028 map
// chain (the family glue). The updatePref getter rides the DIRECT
// lib::update_pref pure-port call (the Q2004 get_stylesheet_path_for_mod
// precedent). DIVERGENCE LEDGER (all RECORDED, none fixed):
// (1) Promise.all concurrency — the port runs the workers
//     SEQUENTIALLY and answers the INPUT-ORDER-FIRST reject (the JS
//     time-order-first reject + unhandled-later-rejects are
//     host-side — the host owns the concurrency); (2) a JSON null
//     `disabledOn` THROWS a TypeError in JS (the destructuring
//     default fires on undefined ONLY) — the whole read falls into
//     the Q2025 catch; the port carrier models None = undefined
//     ONLY (the null deserialization is host-side — the B204
//     ModPrefsEntry precedent); (3) the exists rejection of Q2025
//     rides a RESULT leg (the catch that owns it — the Q2027 init
//     catch — sits INSIDE the ported chain; the B204 chrome.css
//     host-side precedent covers rejects whose catch is OUTSIDE
//     the family).

use super::lib::update_pref;
use super::stylesheet::ModPrefsEntry;

// The VERBATIM pref literal «zen.themes.disable-all» (:490 getBoolPref
// + :520 addObserver + :524 removeObserver — THREE occurrences, the
// port owns the literal — the stylesheet.rs kZen-constants PRIVATE
// precedent).
const DISABLE_ALL_PREF: &str = "zen.themes.disable-all";

// JS template stringification: undefined interpolates as
// «undefined» (the B203 warn-template / B204 stylesheet.rs
// precedent — the port-owned rendering of the JS leg).
fn js_undefined_str(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("undefined")
}

/// The mod carrier of the preferences family — the mod objects the
/// #getEnabledMods answer feeds to the map lambda (:87/:500) and the
/// fields getModPreferences consumes: `mod.id` (the :459 join key),
/// `mod.name` (the :91/:504 output leg + the :478 catch template —
/// Option: the undefined leg interpolates «undefined»), `mod.enabled`
/// (the :92/:505 output leg — Option: the undefined-vs-falsy domain),
/// `mod.preferences` (the :464 falsy guard — Option<String>). The
/// lib.rs `Mod` carrier carries the stylesheet-family fields too
/// (style/readme) — the family-minimal carrier rides here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModsMapInput {
    /// JS: `mod.id` — the :459 PathUtils.join key.
    pub id: String,
    /// JS: `mod.name` — the :91/:504 output + the :478 template leg.
    pub name: Option<String>,
    /// JS: `mod.enabled` — the :92/:505 output leg.
    pub enabled: Option<bool>,
    /// JS: `mod.preferences` — the :464 falsy guard leg.
    pub preferences: Option<String>,
}

/// The Q2008/Q2028 map-lambda answer — the JS `{ name, enabled,
/// preferences }` literal (:90-94 == :503-507): the mod identity
/// fields ride + the getModPreferences result as the REAL filtered
/// entry list (the B204 ModPrefsEntry rides an OPAQUE u64 handle —
//  that port kept the lambda body host-side behind the map_one seam;
/// the B205 ops::map PORTS the lambda body, so the entries ride —
/// the other JSON fields of an entry (type/property/defaultValue —
/// the Q2010/Q2011 consumer legs) stay HOST-SIDE, the B204
/// ModPrefsEntry precedent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModsMapOutput {
    /// JS: `name: mod.name` (:91/:504).
    pub name: Option<String>,
    /// JS: `enabled: mod.enabled` (:92/:505).
    pub enabled: Option<bool>,
    /// JS: `preferences` — the getModPreferences answer (:93/:506).
    pub preferences: Vec<PreferenceEntry>,
}

/// One element of the preferences.json array — the Q2026 filter
/// consumes `disabledOn` ALONE (:471-473); the remaining entry
/// fields (type/property/defaultValue — the Q2010/Q2011 consumer
/// legs) ride HOST-SIDE (the B204 ModPrefsEntry precedent — the
/// port models the observable filter domain ONLY).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreferenceEntry {
    /// JS: `disabledOn` — the :471 destructuring default `= []`
    /// fires on undefined ONLY (None — keeps); a JSON null THROWS
    /// in JS (the TypeError → the Q2025 catch — the DIVERGENCE
    /// RECORDED in the module note; the null deserialization is
    /// host-side).
    pub disabled_on: Option<Vec<String>>,
}

// --- Q2026: the filter lambda (ZenMods.mjs:471) ---

/// Clean-room port: the per-entry OS filter lambda
/// (`({ disabledOn = [] }) => !disabledOn.includes(currentOS)`,
/// `src/zen/mods/ZenMods.mjs:471-475`, Q2026 — size 5): the
/// destructuring default `= []` fires ONLY on undefined (the carrier
/// None — the entry KEEPS); the includes check is EXACT-match
/// («linux-extra» does NOT match «linux» — probe b205_probe.js P2-F5
/// pins it); the ambient `gZenOperatingSystemCommonUtils
/// .currentOperatingSystem` read (:473) rides as a parameter — the
/// host-conducted read (the B360 trigger_display precedent; the Q0727
/// currentOperatingSystem getter port takes the OS id as a seam
/// parameter the same way). Legs: 2 (None-keep / contains-check)
/// (probe b205_probe.js P2 witnesses). PURE port — the Q2025
/// get_mod_preferences calls it DIRECTLY (the B203 compare_versions /
/// compose_mod_api_url precedent). NON-FLAT (the literal name is
/// occupied in lifecycle.rs — the QUESTIONS B203 prescription).
#[must_use]
pub fn filter(entry: &PreferenceEntry, current_os: &str) -> bool {
    // JS: const { disabledOn = [] } = entry; return
    //     !disabledOn.includes(currentOS);
    match &entry.disabled_on {
        // JS: the destructuring default `= []` — undefined KEEPS
        // ([] .includes(anything) is false → !false is true).
        None => true,
        // JS: !disabledOn.includes(currentOS) — the EXACT match.
        Some(list) => !list.iter().any(|item| item == current_os),
    }
}

// --- Q2025: getModPreferences (ZenMods.mjs:457) ---

/// Clean-room port: the mod-preferences reader (`getModPreferences(mod)`,
/// `src/zen/mods/ZenMods.mjs:457-483`, Q2025 — size 27): the path
/// composition `PathUtils.join(this.modsRootPath, mod.id,
/// "preferences.json")` (:458-462) — the VERBATIM file literal is
/// port-owned over the 3-arg join seam (the lib.rs mods_root_path
/// precedent); the guard `!(await IOUtils.exists(modPath)) ||
/// !mod.preferences` (:464) — the exists leg sits OUTSIDE the try
/// (:468): its rejection PROPAGATES as the port Err (the catch that
/// owns it — the Q2027 init catch — sits INSIDE the ported chain;
/// the B204 chrome.css host-side precedent covers rejects whose
/// catch is OUTSIDE the family); the falsy guard `!mod.preferences`
/// — None AND Some("") (the B238 family — the empty string is
/// falsy in JS); the try — the readJSON leg + the DIRECT Q2026
/// filter call (the pure-port precedent); the catch — the VERBATIM
/// template «[ZenMods]: Error reading mod preferences for {name}:»
/// (:477-480 — the undefined name leg interpolates «undefined», the
/// B203 warn-template precedent) + the stringified detail (the host
/// owns the stringification) + []. Legs: 2 (guard legs) / 2 (the
/// catch) / 3 (the happy path) (probe b205_probe.js P1 witnesses —
/// P1-S1 pins readJSON-never-called, P1-S6 pins the join args, P1-S7
/// pins the exists path). NON-FLAT name check: `get_mod_preferences`
/// carries NO twin — FLAT-exported (the mod.rs B205 NOTE).
#[allow(clippy::too_many_arguments)]
pub fn get_mod_preferences(
    mods_root_path: &str,
    mod_input: &ModsMapInput,
    current_os: &str,
    join: impl FnOnce(&str, &str, &str) -> String,
    exists: impl FnOnce(&str) -> Result<bool, String>,
    read_json: impl FnOnce(&str) -> Result<Vec<PreferenceEntry>, String>,
    log_error: impl FnOnce(&str, String),
) -> Result<Vec<PreferenceEntry>, String> {
    // JS: const modPath = PathUtils.join(this.modsRootPath, mod.id,
    //     "preferences.json"); — the VERBATIM file literal rides.
    let mod_path = join(mods_root_path, &mod_input.id, "preferences.json");

    // JS: if (!(await IOUtils.exists(modPath)) || !mod.preferences) {
    //     return []; } — the exists leg is OUTSIDE the try (:464):
    //     its rejection propagates (the module-note ledger item 3).
    let exists_answer = exists(&mod_path)?;
    // JS: !mod.preferences — the falsy guard: undefined (None) AND
    // the empty string (the B238 family).
    let preferences_missing = match &mod_input.preferences {
        None => true,
        Some(value) => value.is_empty(),
    };
    if !exists_answer || preferences_missing {
        return Ok(Vec::new());
    }

    // JS: try { const preferences = await IOUtils.readJSON(modPath);
    //     return preferences.filter(({ disabledOn = [] }) =>
    //     !disabledOn.includes(currentOperatingSystem)); }
    let try_outcome = (|| -> Result<Vec<PreferenceEntry>, String> {
        // JS: const preferences = await IOUtils.readJSON(modPath);
        let preferences = read_json(&mod_path)?;
        // JS: return preferences.filter(...) — the DIRECT Q2026 pure
        // call; the order PRESERVES (Array.prototype.filter).
        Ok(preferences
            .into_iter()
            .filter(|entry| filter(entry, current_os))
            .collect())
    })();

    // JS: catch (e) { console.error(`[ZenMods]: Error reading mod
    //     preferences for ${mod.name}:`, e); return []; } — the
    // stringified detail rides (the host owns the stringification).
    match try_outcome {
        Ok(preferences) => Ok(preferences),
        Err(detail) => {
            log_error(
                &format!(
                    "[ZenMods]: Error reading mod preferences for {}:",
                    js_undefined_str(&mod_input.name)
                ),
                detail,
            );
            Ok(Vec::new())
        }
    }
}

// --- Q2008 / Q2028: the map lambda (ZenMods.mjs:87 / :500) ---

/// Clean-room port: the preferences map lambda — ONE port for BOTH
/// attributions: `mods.map(async mod => { const preferences = await
/// this.getModPreferences(mod); return { name: mod.name, enabled:
/// mod.enabled, preferences }; })` — `src/zen/mods/ZenMods.mjs:87-95`
/// (Q2008 — inside #rebuildModsStylesheet) and
/// `src/zen/mods/ZenMods.mjs:500-508` (Q2028 — inside init) — the
/// bodies are IDENTICAL (the module note; the B203 literal-name
/// policy rejects prefixed twins — the ops module owns `map`). The
/// getModPreferences worker rides the seam — the ported non-pure
/// worker precedent (the B204 insert_stylesheet read_stylesheet
/// seam / the B203 lifecycle::map request_mod seam; the host wires
/// ops::get_mod_preferences into it). The Promise.all semantics
/// (:86/:499): EVERY worker runs (the side effects happen — probe
/// b205_probe.js P3-M3 pins both-legs-ran); the FIRST reject settles
/// the whole — the port answers the INPUT-ORDER-FIRST reject (the JS
/// time-order divergence RECORDED — the module-note ledger item 1;
/// the host owns the concurrency); a reject DISCARDS the outputs (no
/// partial answer — Promise.all semantics); on success the outputs
/// preserve the input order. Legs: 1 per mod + the reject leg
/// (probe b205_probe.js P3 witnesses). NON-FLAT (the literal name is
/// occupied in lifecycle.rs — the QUESTIONS B203 prescription).
pub fn map(
    mods: &[ModsMapInput],
    mut get_mod_preferences: impl FnMut(&ModsMapInput) -> Result<Vec<PreferenceEntry>, String>,
) -> Result<Vec<ModsMapOutput>, String> {
    // JS: await Promise.all(mods.map(async mod => {...})) — the
    // sequential port: every worker runs; the first reject (input
    // order) settles the whole; the outputs discard on a reject.
    let mut outputs = Vec::with_capacity(mods.len());
    let mut first_error: Option<String> = None;
    for entry in mods {
        match get_mod_preferences(entry) {
            // JS: return { name: mod.name, enabled: mod.enabled,
            //     preferences };
            Ok(preferences) => outputs.push(ModsMapOutput {
                name: entry.name.clone(),
                enabled: entry.enabled,
                preferences,
            }),
            // JS: the rejection propagates out of the lambda into
            // Promise.all — the FIRST one settles (the port: input
            // order — the ledger item 1).
            Err(detail) => {
                if first_error.is_none() {
                    first_error = Some(detail);
                }
            }
        }
    }
    match first_error {
        // JS: Promise.all rejects — the outputs discard (no partial).
        Some(detail) => Err(detail),
        None => Ok(outputs),
    }
}

// --- Q2027: init (ZenMods.mjs:485) ---

// The init try-block verdict — the early return (disable-all /
// safe-mode) EXITS init BEFORE the observer tail (probe I1/I2), while
// the catch path FALLS THROUGH to it (probe I5) — the closure-with-?
// form cannot carry the three-way answer (the B203 RequestOutcome
// verdict precedent — the enum is port-INTERNAL: init answers ()).
enum InitOutcome {
    Done,
    Disabled,
    Err(String),
}

/// Clean-room port: the ZenMods bootstrap (`init()`,
/// `src/zen/mods/ZenMods.mjs:485-531`, Q2027 — size 47): the
/// try-block — `SessionStore.promiseInitialized` FIRST (:487 — the
/// ambient promise await rides the Result leg; no port precedent —
/// the host owns the promise machinery); the disable-all guard
/// (:489-495 — `Services.prefs.getBoolPref("zen.themes.disable-all",
/// false)` — the VERBATIM literal port-owned + the false default —
/// `|| Services.appinfo.inSafeMode` — the host-conducted read rides
/// as a parameter, the B360 precedent) → the VERBATIM warn
/// «[ZenMods]: Mods disabled by user or in safe mode.» + EARLY
/// RETURN — the observer tail BELOW the try/catch is SKIPPED (the
/// early return exits the WHOLE method — probe I1/I2);
/// `#getEnabledMods()` (Q2009 — NOT ported, the §9 seam — the
/// rejection rides Result into the catch) + the Q2028 map chain
/// (rides the map_mods seam — the host wires ops::map +
/// ops::get_mod_preferences) + `#writeToDom` (Q2011 — NOT ported,
/// the seam); the catch — the VERBATIM «[ZenMods]: Error loading Zen
/// Mods:» + the stringified detail (:516-518) — the catch does NOT
/// skip the observer tail (probe I5/I6); the observer tail (:520-530)
/// — `this.updatePref` via the DIRECT lib::update_pref pure-port call
/// and the VERBATIM «zen.themes.disable-all» (x2 — add :520 + remove
/// :524); the bound observer identities (#rebuildModsStylesheet
/// .bind / #handleDisableMods.bind — :511-512) ride opaque u64
/// handles (the B202 map-handle precedent — the host wires the bound
/// methods); the unload listener (:525-530 — "unload",
/// { once: true }) — the cleanup box removes BOTH observers (the
/// marketplace::init unload precedent — the Box<dyn FnMut()> + 'static
/// form). init NEVER calls setDefaults (the contrast with
/// #rebuildModsStylesheet :98 — probe I8). Legs: 2 (the guard) /
/// 5+2 (the happy: promiseInit + guard + getEnabledMods + map +
/// writeToDom + the catch) / the observer tail (probe b205_probe.js
/// P4 witnesses — I7 pins the promiseInit-FIRST order). NON-FLAT
/// (`init` — the literal name is occupied by marketplace::init,
/// FLAT-exported — the QUESTIONS B203 / B401 precedent).
#[allow(clippy::too_many_arguments)]
pub fn init(
    in_safe_mode: bool,
    promise_initialized: impl FnOnce() -> Result<(), String>,
    get_bool_pref: impl FnOnce(&str, bool) -> bool,
    get_enabled_mods: impl FnOnce() -> Result<Vec<ModsMapInput>, String>,
    map_mods: impl FnOnce(&[ModsMapInput]) -> Result<Vec<ModsMapOutput>, String>,
    write_to_dom: impl FnOnce(&[ModsMapOutput]),
    log_warn: impl FnOnce(&str),
    log_error: impl FnOnce(&str, String),
    mut add_observer: impl FnMut(&str, u64),
    mut remove_observer: impl FnMut(&str, u64) + 'static,
    add_unload_listener: impl FnOnce(&str, bool, Box<dyn FnMut()>),
    rebuild_observer: u64,
    disable_observer: u64,
) {
    // JS: try { ... } catch (e) { console.error(...) } — the
    // closure form; the verdict enum carries the early-return leg
    // (the InitOutcome note above).
    let outcome = (|| -> InitOutcome {
        // JS: await SessionStore.promiseInitialized;
        if let Err(detail) = promise_initialized() {
            return InitOutcome::Err(detail);
        }
        // JS: if (Services.prefs.getBoolPref("zen.themes.disable-all",
        //     false) || Services.appinfo.inSafeMode) {
        if get_bool_pref(DISABLE_ALL_PREF, false) || in_safe_mode {
            // JS: console.warn(...); return; — the early return.
            return InitOutcome::Disabled;
        }
        // JS: const mods = await this.#getEnabledMods();
        let mods = match get_enabled_mods() {
            Ok(mods) => mods,
            Err(detail) => return InitOutcome::Err(detail),
        };
        // JS: const modsWithPreferences = await Promise.all(mods.map(
        //     async mod => {...})); — the Q2028 map chain rides the
        // seam (the host wires ops::map).
        let mod_with_preferences = match map_mods(&mods) {
            Ok(value) => value,
            Err(detail) => return InitOutcome::Err(detail),
        };
        // JS: this.#writeToDom(modsWithPreferences);
        write_to_dom(&mod_with_preferences);
        InitOutcome::Done
    })();

    match outcome {
        // JS: console.warn("[ZenMods]: Mods disabled by user or in
        //     safe mode."); return; — the EARLY RETURN exits init
        //     BEFORE the observer tail (the tail is SKIPPED — probe
        //     I1/I2 witnesses).
        InitOutcome::Disabled => {
            log_warn("[ZenMods]: Mods disabled by user or in safe mode.");
            return;
        }
        // JS: catch (e) { console.error("[ZenMods]: Error loading Zen
        //     Mods:", e); } — the catch does NOT skip the tail (probe
        //     I5 — the observers still register).
        InitOutcome::Err(detail) => {
            log_error("[ZenMods]: Error loading Zen Mods:", detail);
        }
        InitOutcome::Done => {}
    }

    // JS: const rebuildObserver = this.#rebuildModsStylesheet.bind(this);
    // const disableObserver = this.#handleDisableMods.bind(this); —
    // the bound identities ride the opaque u64 handles (the parameters).
    // JS: Services.prefs.addObserver(this.updatePref, rebuildObserver);
    // — the DIRECT lib::update_pref pure-port call (:412-414 getter —
    // «zen.mods.updated-value-observer»).
    add_observer(update_pref(), rebuild_observer);
    // JS: Services.prefs.addObserver("zen.themes.disable-all",
    //     disableObserver); — the VERBATIM literal (const).
    add_observer(DISABLE_ALL_PREF, disable_observer);
    // JS: window.addEventListener("unload", () => { removeObserver x2 },
    //     { once: true }); — the cleanup box (the marketplace::init
    //     unload precedent — the Box form; the 'static remove_observer
    //     rides moved into it).
    let cleanup = Box::new(move || {
        // JS: Services.prefs.removeObserver(this.updatePref,
        //     rebuildObserver);
        remove_observer(update_pref(), rebuild_observer);
        // JS: Services.prefs.removeObserver("zen.themes.disable-all",
        //     disableObserver);
        remove_observer(DISABLE_ALL_PREF, disable_observer);
    });
    add_unload_listener("unload", true, cleanup);
}

// --- Q2009: getEnabledMods (ZenMods.mjs:104) ---

/// Clean-room port: the enabled-mods selector
/// (`async #getEnabledMods`, `src/zen/mods/ZenMods.mjs:104-126`,
/// Q2009 — size 23): the `zen.themes.disable-all` pref guard (the
/// DISABLE_ALL_PREF constant — the init twin at :501 reads the SAME
/// key with the SAME seam shape), the `Object.values(...).filter`
/// selection (the `enabled === undefined || enabled` domain — the
/// Option<bool> carrier: None/Some(true) KEEP, Some(false) DROPS —
/// the B205 ModsMapInput domain), the `map(({ name }) => name).join
/// (", ")` message leg — the JOIN QUIRK: an undefined name rides the
/// EMPTY string (Array.join semantics — NOT the «undefined» template
/// interpolation of the B203/B204 warn templates; probe
/// b207_probe.js P1.4 pins it) — and the message ternary (both
/// templates VERBATIM). Legs: guard / filter / join / ternary /
/// reject. The getMods leg carries NO catch in the port: the Err
/// PROPAGATES (the `?` mirrors the async rejection — the §9
/// «getMods-нога без порта catch»; the init seam
/// `Result<Vec<ModsMapInput>, String>` passes the port answer
/// through). The `await this.getMods()` + `Object.values` legs ride
/// ONE seam: the host resolves the lifecycle answer and
/// materializes the values — the exotic Object.values coercions on
/// the null/primitive getMods answers (:440-454 — the catch returns
/// the STALE `mods` binding: null for a null read, the primitive
/// for a non-object) are HOST-SIDE domain, recorded (the values leg
/// answers Err where the original would throw). NON-FLAT (the
/// ops-family precedent — full path zen::mods::ops::get_enabled_mods;
/// the §9 rebuild seam `Vec<StylesheetModInput>` adapts the carrier
/// host-side). Complexity 23 > 20 — the per-branch witness set
/// (probe P1.1-P1.8).
pub fn get_enabled_mods(
    get_bool_pref: impl FnOnce(&str, bool) -> bool,
    mods_values: impl FnOnce() -> Result<Vec<ModsMapInput>, String>,
    log_info: impl FnOnce(&str),
    log_warn: impl FnOnce(&str),
) -> Result<Vec<ModsMapInput>, String> {
    // JS: if (Services.prefs.getBoolPref("zen.themes.disable-all",
    //     false)) { console.info(...); return []; }
    if get_bool_pref(DISABLE_ALL_PREF, false) {
        // JS: console.info("[ZenMods]: Mods are disabled by user
        //     preference."); — VERBATIM template.
        log_info("[ZenMods]: Mods are disabled by user preference.");
        return Ok(Vec::new());
    }

    // JS: const modsObject = await this.getMods();
    //     const mods = Object.values(modsObject).filter(...)
    let mods = mods_values()?;

    // JS: .filter(mod => mod.enabled === undefined || mod.enabled)
    let enabled_mods: Vec<ModsMapInput> = mods
        .into_iter()
        .filter(|m| m.enabled.is_none() || m.enabled == Some(true))
        .collect();

    // JS: const modList = mods.map(({ name }) => name).join(", ");
    // — the undefined-name leg rides "" (the join quirk above).
    let mod_list: String = enabled_mods
        .iter()
        .map(|m| m.name.clone().unwrap_or_default())
        .collect::<Vec<String>>()
        .join(", ");

    // JS: const message = modList !== ""
    //     ? `[ZenMods]: Loading enabled Zen mods: ${modList}.`
    //     : "[ZenMods]: No enabled Zen mods.";
    let message = if !mod_list.is_empty() {
        format!("[ZenMods]: Loading enabled Zen mods: {mod_list}.")
    } else {
        "[ZenMods]: No enabled Zen mods.".to_owned()
    };

    // JS: console.warn(message);
    log_warn(&message);

    // JS: return mods; — the FILTERED array (identity: the filter
    // keeps the element references — probe P1.8).
    Ok(enabled_mods)
}

// --- Q2010: setDefaults (ZenMods.mjs:128) ---

/// One element of the mod preferences array AS CONSUMED by the
/// defaults writer — the FULL entry fields (`type`/`property`/
/// `defaultValue`) that the B205 filter/map ports left HOST-SIDE
/// (the B205 PreferenceEntry models the disabledOn domain ALONE —
/// the «the Q2010/Q2011 consumer legs» note).
#[derive(Debug, Clone, PartialEq)]
pub struct PrefDefaultsInput {
    /// JS: `type` — compared VERBATIM against «checkbox» (:140/:144).
    pub pref_type: String,
    /// JS: `property` — the pref key (:149/:167).
    pub property: String,
    /// JS: `defaultValue` — the dynamic domain (:135/:152/:156-158).
    pub default_value: PrefDefault,
}

/// The `defaultValue` domain of a preference entry — the JS dynamic
/// typing made explicit: the :135 undefined guard, the :156-158
/// typeof triple (boolean/string/number — the VALID set that rides
/// to the set leg) and the invalid remainder (the :160-162 skip leg
/// — the host carries the typeof LABEL and the `${}` DISPLAY: an
/// object interpolates as «[object Object]», probe b207_probe.js
/// P2.7 pins it).
#[derive(Debug, Clone, PartialEq)]
pub enum PrefDefault {
    /// JS: `undefined` — the silent :135 skip.
    Undefined,
    /// JS: `typeof === "boolean"` — the RAW passthrough (:168-169).
    Bool(bool),
    /// JS: `typeof === "string"` — the .toString() identity.
    Str(String),
    /// JS: `typeof === "number"` — the .toString() leg (:170; the
    /// f64 Display matches the JS number stringification for the
    /// ordinary magnitudes — the 1e21-style exponent edge is
    /// unreachable for pref values, recorded).
    Num(f64),
    /// The invalid domain — (typeof label, `${}` display), both
    /// host-provided (the JS stringification domain).
    Other(String, String),
}

impl PrefDefault {
    /// JS: `typeof defaultValue` — the :152/:156-158/:161 labels.
    pub fn type_of(&self) -> String {
        match self {
            Self::Undefined => "undefined".to_string(),
            Self::Bool(_) => "boolean".to_string(),
            Self::Str(_) => "string".to_string(),
            Self::Num(_) => "number".to_string(),
            Self::Other(label, _) => label.clone(),
        }
    }

    /// JS: the `${defaultValue}` template interpolation (:152) —
    /// the boolean/number stringification (the bool Display
    /// «true»/«false» matches) + the string identity; the invalid
    /// domain rides the host display.
    pub fn display(&self) -> String {
        match self {
            Self::Undefined => "undefined".to_string(),
            Self::Bool(value) => value.to_string(),
            Self::Str(value) => value.clone(),
            Self::Num(value) => value.to_string(),
            Self::Other(_, display) => display.clone(),
        }
    }
}

/// Clean-room port: the defaults writer (`#setDefaults`,
/// `src/zen/mods/ZenMods.mjs:128-175`, Q2010 — size 48): the
/// enabled guard (`enabled !== undefined && !enabled` — the
/// Option<bool> carrier: Some(false) skips; the guard is DEAD on
/// the rebuild path — the getEnabledMods filter already dropped
/// the falsy domain — RECORDED, mirrored AS-IS), the per-entry
/// probe (`getProperty(property)` — the type-selected leg throws
/// on the unset pref: the Err IS the catch trigger; the REASON is
/// discarded — the JS `catch {}` binds NOTHING), the template-1
/// warn, the typeof validity guard (template-2 warn + skip) and
/// the set leg. The leg SELECTION is by `type === "checkbox"`
/// VERBATIM (both the probe and the set — :139-146); the value
/// conversion: the boolean rides RAW to the BOOL leg, everything
/// else rides .toString() TEXT (the bool Display «true»/«false»
/// for the text-type leg — probe P2.13 pins the oracle). The
/// pathological mixed pairs (checkbox + text/number default) reach
/// the XPConnect boundary in the ORIGINAL — setBoolPref with a
/// STRING (probe P2.12 pins the oracle); the typed bool seam
/// cannot carry text — the TEXT rides the string leg (DIVERGENCE
/// RECORDED — unreachable: mod schemas are type-consistent). The
/// preferences HANDLE expands host-side (the B204 ModPrefsEntry
/// u64 precedent — the §9 seam `&[ModPrefsEntry]` rides the input
/// slice; the full entry fields ride the expansion seam).
/// Complexity 48 > 20 — the per-branch witness set (probe
/// P2.1-P2.13). NON-FLAT (family precedent — full path
/// zen::mods::ops::set_defaults).
pub fn set_defaults(
    mods: &[ModPrefsEntry],
    mut preferences_of: impl FnMut(u64) -> Vec<PrefDefaultsInput>,
    mut get_bool_pref: impl FnMut(&str) -> Result<(), ()>,
    mut get_string_pref: impl FnMut(&str) -> Result<(), ()>,
    mut set_bool_pref: impl FnMut(&str, bool),
    mut set_string_pref: impl FnMut(&str, String),
    mut log_warn: impl FnMut(&str),
) {
    // JS: for (const { preferences, enabled } of modsWithPreferences) {
    for entry in mods {
        // JS: if (enabled !== undefined && !enabled) { continue; }
        if entry.enabled == Some(false) {
            continue;
        }

        // JS: for (const { type, property, defaultValue } of
        //     preferences) { — the handle expansion leg (host-side).
        let preferences = preferences_of(entry.preferences);

        for pref in &preferences {
            // JS: if (defaultValue === undefined) { continue; }
            if matches!(pref.default_value, PrefDefault::Undefined) {
                continue;
            }

            // JS: const getProperty = type === "checkbox"
            //     ? Services.prefs.getBoolPref
            //     : Services.prefs.getStringPref;
            //     (setProperty — the SAME selection, :143-146).
            let is_checkbox = pref.pref_type == "checkbox";

            // JS: try { getProperty(property); } catch { ... }
            let probed = if is_checkbox {
                get_bool_pref(&pref.property)
            } else {
                get_string_pref(&pref.property)
            };
            if probed.is_ok() {
                continue;
            }

            // JS: console.warn(`[ZenMods]: Setting default value for
            //     ${property} to ${defaultValue} (${typeof
            //     defaultValue})`) — template 1 VERBATIM.
            log_warn(&format!(
                "[ZenMods]: Setting default value for {} to {} ({})",
                pref.property,
                pref.default_value.display(),
                pref.default_value.type_of()
            ));

            // JS: if (typeof defaultValue !== "boolean" &&
            //     typeof defaultValue !== "string" &&
            //     typeof defaultValue !== "number") { ... continue; }
            if !matches!(
                pref.default_value,
                PrefDefault::Bool(_) | PrefDefault::Str(_) | PrefDefault::Num(_)
            ) {
                // JS: console.warn(`[ZenMods]: Warning, invalid data
                //     type received (${typeof defaultValue}),
                //     skipping.`); — template 2 VERBATIM.
                log_warn(&format!(
                    "[ZenMods]: Warning, invalid data type received ({}), skipping.",
                    pref.default_value.type_of()
                ));
                continue;
            }

            // JS: setProperty(property, typeof defaultValue ===
            //     "boolean" ? defaultValue : defaultValue.toString());
            match (is_checkbox, &pref.default_value) {
                (true, PrefDefault::Bool(value)) => set_bool_pref(&pref.property, *value),
                // JS: the boolean .toString() «true»/«false» rides
                // the string leg (the boundary coerces — the Display
                // matches; probe P2.13).
                (false, PrefDefault::Bool(value)) => {
                    set_string_pref(&pref.property, value.to_string());
                }
                // JS: the TEXT value — the .toString() identity for
                // strings, the f64 Display for numbers. For a
                // checkbox type the ORIGINAL reaches the boundary
                // with setBoolPref (the P2.12 oracle); the typed
                // seam routes the TEXT to the string leg (the
                // DIVERGENCE RECORDED in the fn doc).
                (_, PrefDefault::Str(value)) => set_string_pref(&pref.property, value.clone()),
                (_, PrefDefault::Num(value)) => {
                    set_string_pref(&pref.property, value.to_string());
                }
                // The :135 undefined guard + the validity guard
                // above filtered these domains — the arm keeps the
                // match exhaustive without a panic (the lib
                // discipline).
                (_, PrefDefault::Undefined) | (_, PrefDefault::Other(..)) => {}
            }
        }
    }
}

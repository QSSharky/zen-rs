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

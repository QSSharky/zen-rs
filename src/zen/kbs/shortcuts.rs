// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Clean-room units of the `nsZenKeyboardShortcuts` family
//! (`src/zen/kbs/ZenKeyboardShortcuts.sys.mjs`), module-level helpers and
//! class methods alike.
//!
//! Queue positions covered here:
//! - Q1015 `bindingFromAttributes` -> `binding_from_attributes`
//! - Q1018 `legacyFilePath` -> `legacy_file_path`
//! - Q1024 `getDefaultConflict` -> `get_default_conflict`
//!   (the three numbers above are the OLD queue numbering —
//!   the B177 stale-numbering lesson, recorded not fixed)
//! - Q1303 `bindingFrom` -> `binding_from` (B182)
//! - Q1304 `bindingFromLegacy` -> `binding_from_legacy` (B182)
//! - Q1313 `conflictsEnabled` -> `conflicts_enabled` (B182)
//! - Q1321 `getShortcut` -> `get_shortcut` (B182)
//! - Q1314 `getConflict` -> `get_conflict` (B183)
//! - Q1316 `setConflict` -> `set_conflict` (B183)
//! - Q1317 `applyDefaultConflicts` -> `apply_default_conflicts` (B183)
//! - Q1302 `normalizeModifiers` -> `normalize_modifiers` (B184)
//! - Q1306 `sameBinding` -> `same_binding` (B184)
//! - Q1307 `defaultBindingOf` -> `default_binding_of` (B186)

/// The binding object shape the family builds (observed: the
/// `bindingFrom` target contract at `ZenKeyboardShortcuts.sys.mjs:199-212`
/// — `{ modifiers, key, keycode }`, each field present only when set).
/// The presence folding itself happens in the `bindingFrom` target
/// (host side at the seam), not in the units below.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomKeysBinding {
    pub modifiers: Option<String>,
    pub key: Option<String>,
    pub keycode: Option<String>,
}

/// The legacy shortcuts file name constant (observed:
/// `ZenKeyboardShortcuts.sys.mjs:34`, `const LEGACY_FILE`).
pub const LEGACY_FILE: &str = "zen-keyboard-shortcuts.json";

/// The `ask` conflict value constant (observed: exported
/// `CONFLICT_ASK` at `ZenKeyboardShortcuts.sys.mjs:45`).
pub const CONFLICT_ASK: &str = "ask";

/// The `zen` conflict value constant (observed: exported
/// `CONFLICT_ZEN` at `ZenKeyboardShortcuts.sys.mjs:43`; B183).
pub const CONFLICT_ZEN: &str = "zen";

/// The `website` conflict value constant (observed: exported
/// `CONFLICT_WEBSITE` at `ZenKeyboardShortcuts.sys.mjs:44`; B183).
pub const CONFLICT_WEBSITE: &str = "website";

/// The membership table (observed: `CONFLICT_VALUES` at
/// `ZenKeyboardShortcuts.sys.mjs:46` — `[zen, website, ask]`,
/// the SAME order as the export block; B183). The JS
/// `Array.prototype.includes` uses SameValueZero — for strings
/// that is plain equality (the port's `contains`).
const CONFLICT_VALUES: [&str; 3] = [CONFLICT_ZEN, CONFLICT_WEBSITE, CONFLICT_ASK];

/// The port-owned default-conflict table (observed:
/// `CONFLICT_DEFAULT_BY_ID` at `ZenKeyboardShortcuts.sys.mjs:48-99`
/// — `new Map(Object.entries({zen: [17 ids], website: [27 ids]}
/// ).flatMap(([value, ids]) => ids.map(id => [id, value])))`;
/// B183). 44 entries; the iteration order is the INSERTION order
/// (the JS Map keeps it — the 17 zen ids FIRST, then the 27
/// website ids; the B181 KEPT-table precedent — JS object/map
/// iteration order equals the table order). A duplicate id would
/// be last-wins in the JS Map — no duplicates exist in the
/// observed table (probe T0: 44/44). The table is DATA the port
/// owns (not a seam — the ids/values are the module's own
/// constants, like the B181 KEPT table).
pub const CONFLICT_DEFAULT_BY_ID: [(&str, &str); 44] = [
    ("zen-copy-url", CONFLICT_ZEN),
    ("zen-copy-url-markdown", CONFLICT_ZEN),
    ("key_newNavigator", CONFLICT_ZEN),
    ("key_newNavigatorTab", CONFLICT_ZEN),
    ("key_privatebrowsing", CONFLICT_ZEN),
    ("key_close", CONFLICT_ZEN),
    ("key_closeWindow", CONFLICT_ZEN),
    ("key_restoreLastClosedTabOrWindowOrSession", CONFLICT_ZEN),
    ("goBackKb", CONFLICT_ZEN),
    ("goForwardKb", CONFLICT_ZEN),
    ("goBackKb2", CONFLICT_ZEN),
    ("goForwardKb2", CONFLICT_ZEN),
    ("focusURLBar", CONFLICT_ZEN),
    ("focusURLBar2", CONFLICT_ZEN),
    ("key_minimizeWindow", CONFLICT_ZEN),
    ("key_hideThisAppCmdMac", CONFLICT_ZEN),
    ("key_quitApplication", CONFLICT_ZEN),
    ("key_find", CONFLICT_WEBSITE),
    ("key_findAgain", CONFLICT_WEBSITE),
    ("key_findPrevious", CONFLICT_WEBSITE),
    ("key_findAgain2", CONFLICT_WEBSITE),
    ("key_findPrevious2", CONFLICT_WEBSITE),
    ("key_findSelection", CONFLICT_WEBSITE),
    ("key_selectAll", CONFLICT_WEBSITE),
    ("key_reload", CONFLICT_WEBSITE),
    ("key_reload_skip_cache", CONFLICT_WEBSITE),
    ("key_reload2", CONFLICT_WEBSITE),
    ("key_reload_skip_cache2", CONFLICT_WEBSITE),
    ("key_stop", CONFLICT_WEBSITE),
    ("key_stop_mac", CONFLICT_WEBSITE),
    ("key_fullZoomReduce", CONFLICT_WEBSITE),
    ("key_fullZoomEnlarge", CONFLICT_WEBSITE),
    ("key_fullZoomReset", CONFLICT_WEBSITE),
    ("key_savePage", CONFLICT_WEBSITE),
    ("key_openDownloads", CONFLICT_WEBSITE),
    ("showAllHistoryKb", CONFLICT_WEBSITE),
    ("key_gotoHistory", CONFLICT_WEBSITE),
    ("key_toggleReaderMode", CONFLICT_WEBSITE),
    ("key_preferencesCmdMac", CONFLICT_WEBSITE),
    ("key_hideOtherAppsCmdMac", CONFLICT_WEBSITE),
    ("zen-workspace-forward", CONFLICT_WEBSITE),
    ("zen-workspace-backward", CONFLICT_WEBSITE),
    ("zen-close-all-unpinned-tabs", CONFLICT_WEBSITE),
    ("zen-library-toggle", CONFLICT_WEBSITE),
];

/// The element attribute the default-conflicts marker writes
/// (observed: `"zen-website-conflict-default"` at
/// `ZenKeyboardShortcuts.sys.mjs:384` — DASHES, not underscores;
/// B183).
pub const CONFLICT_DEFAULT_ATTRIBUTE: &str = "zen-website-conflict-default";

/// Clean-room `bindingFromAttributes(modifiers, key, keycode)` (Q1015). Original `ZenKeyboardShortcuts.sys.mjs:220-222`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn binding_from_attributes(
    modifiers: Option<&str>,
    key: Option<&str>,
    keycode: Option<&str>,
    binding_from: impl FnOnce(Vec<String>, Option<&str>, Option<&str>) -> CustomKeysBinding,
) -> CustomKeysBinding {
    let names: Vec<String> = match modifiers {
        Some(m) if !m.is_empty() => m.split(',').map(str::to_string).collect(),
        _ => Vec::new(),
    };
    binding_from(names, key, keycode)
}

/// Clean-room `get legacyFilePath()` (Q1018). Original `ZenKeyboardShortcuts.sys.mjs:268-270`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn legacy_file_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, LEGACY_FILE)
}

/// Clean-room `getDefaultConflict(id)` (Q1024). Original `ZenKeyboardShortcuts.sys.mjs:361-363`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn get_default_conflict(id: &str, conflict_of: impl FnOnce(&str) -> Option<String>) -> String {
    conflict_of(id).unwrap_or_else(|| CONFLICT_ASK.to_string())
}

// --- Q1303: bindingFrom (ZenKeyboardShortcuts.sys.mjs:199) ---

/// Clean-room port: the binding builder (`bindingFrom`,
/// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:199-212`, Q1303 —
/// size 13): normalizes the modifier names via the seam, then
/// builds the `CustomKeysBinding` with PRESENCE FOLDING (each
/// field only when set — the struct contract at the top). The
/// `normalizeModifiers` seam (the `:162` unit — NOT ported
/// here; the seam models its ALWAYS-STRING contract — "" on
/// no hits, probe BF5) — the `if (modifiers)` truthy gate
/// REDUCES to the non-empty check ("" is falsy in JS).
/// PRECEDENCE quirk (recorded, not fixed): a NON-EMPTY
/// keycode SWALLOWS the key (the JS `else if` — probe BF2);
/// both are upper-cased (the JS `toUpperCase` — ASCII-
/// identical to Rust `to_uppercase`); the empty-string gates
/// apply to keycode AND key too (probe BF6/BF7 — an ""
/// keycode FALLS THROUGH to the key leg). The
/// `binding_from_attributes` port (Q1305 — DONE, early
/// batch) takes a `binding_from`-shaped seam — THIS port
/// completes the chain (the structural sharing, the B178
/// window_size→stored precedent). Probe b182_probe.js
/// BF1-BF7, P-L, P-T2.
#[must_use]
pub fn binding_from(
    modifier_names: Vec<String>,
    key: Option<&str>,
    keycode: Option<&str>,
    normalize_modifiers: impl FnOnce(Vec<String>) -> String,
) -> CustomKeysBinding {
    // JS: const modifiers = normalizeModifiers(modifierNames);
    //     if (modifiers) binding.modifiers = modifiers;
    let normalized = normalize_modifiers(modifier_names);
    let modifiers = if normalized.is_empty() {
        None
    } else {
        Some(normalized)
    };
    // JS: if (keycode) binding.keycode = keycode.toUpperCase();
    //     else if (key) binding.key = key.toUpperCase();
    let (key_field, keycode_field) = match keycode {
        Some(k) if !k.is_empty() => (None, Some(k.to_uppercase())),
        _ => match key {
            Some(k) if !k.is_empty() => (Some(k.to_uppercase()), None),
            _ => (None, None),
        },
    };
    CustomKeysBinding {
        modifiers,
        key: key_field,
        keycode: keycode_field,
    }
}

// --- Q1304: bindingFromLegacy (ZenKeyboardShortcuts.sys.mjs:213) ---

/// Clean-room port: the legacy binding wrapper
/// (`bindingFromLegacy`, `src/zen/kbs/ZenKeyboardShortcuts.
/// sys.mjs:213-218`, Q1304 — size 6): destructures
/// `{key, keycode, modifiers}`, filters the modifier pairs by
/// the ACTIVE truthiness (the JS `filter(([, active]) =>
/// active)` — the port's `bool` IS the truthiness model:
/// probe BL3 — 0/""/false all filter OUT) PRESERVING the
/// insertion order (the JS `Object.entries` order — the port
/// takes an ORDERED pair slice), and DELEGATES to the
/// `binding_from` port DIRECTLY (the structural sharing —
/// the B178 window_size→stored precedent). The `?? {}`
/// collapse: absent modifiers = the empty slice (probe BL2).
/// The key/keycode legs pass through RAW — the `binding_from`
/// gates own the truthiness + precedence (probe BL4). Probe
/// b182_probe.js BL1-BL4, P-L, P-T2.
#[must_use]
pub fn binding_from_legacy(
    key: Option<&str>,
    keycode: Option<&str>,
    modifiers: &[(&str, bool)],
    normalize_modifiers: impl FnOnce(Vec<String>) -> String,
) -> CustomKeysBinding {
    // JS: const names = Object.entries(modifiers ?? {})
    //       .filter(([, active]) => active)
    //       .map(([name]) => name);
    let names: Vec<String> = modifiers
        .iter()
        .filter(|(_, active)| *active)
        .map(|(name, _)| name.to_string())
        .collect();
    // JS: return bindingFrom(names, key, keycode);
    binding_from(names, key, keycode, normalize_modifiers)
}

// --- Q1313: conflictsEnabled (ZenKeyboardShortcuts.sys.mjs:339) ---

/// The conflicts pref key — the port-owned DOTTED literal
/// (dots NOT underscores — the B173 M4 precedent).
const SHORTCUTS_OVERRIDE_PREF: &str = "zen.keyboard.shortcuts.override-page-shortcuts";

/// Clean-room port: the conflicts-enabled getter
/// (`get conflictsEnabled()`, `src/zen/kbs/
/// ZenKeyboardShortcuts.sys.mjs:339-344`, Q1313 — size 6):
/// ONE hop — `Services.prefs.getBoolPref(key, true)` with the
/// port-owned dotted key and the DEFAULT `true` (probe CE1 —
/// the answer passes back VERBATIM both ways, probe CE2).
/// `Services` is a bare chrome global (FFI-side — the
/// ui_migration module-header precedent); the method getter
/// becomes a free function (the migration_version getter
/// precedent). Probe b182_probe.js CE1-CE2, P-L, P-T2.
#[must_use]
pub fn conflicts_enabled(get_bool_pref: impl FnOnce(&str, bool) -> bool) -> bool {
    // JS: return Services.prefs.getBoolPref(
    //       "zen.keyboard.shortcuts.override-page-shortcuts", true);
    get_bool_pref(SHORTCUTS_OVERRIDE_PREF, true)
}

// --- Q1321: getShortcut (ZenKeyboardShortcuts.sys.mjs:507) ---

/// Clean-room port: the shortcut reader (`getShortcut`,
/// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:507-509`, Q1321
/// — size 3): the TWO-HOP delegation — `#customKeysFor
/// (window)` builds the carrier, `.getKeyData(id)` extracts
/// the answer. The carrier construction (`:451-455` —
/// `Object.create(lazy.CustomKeysParent.prototype,
/// {browsingContext: {topChromeWindow: window},
/// sendAsyncMessage: onMessage})`) is host-side plumbing —
/// RECORDED, not modelled (the `#`-private methods are NOT
/// queue units — zero rows; the B173 Services-FFI precedent).
/// The `id` forwards VERBATIM (probe GS1); the answer
/// contract is `{shortcut, isCustomized, internal}|null`
/// (the JSDoc `:500-505`) — `Option<E>` (the null contract,
/// probe GS2); E stays OPAQUE (the member surface belongs to
/// the host side — the B172/B177 precedent); exactly ONE call
/// per hop (probe GS3). Three generics: W = the window,
/// H = the carrier, E = the answer. Probe b182_probe.js
/// GS1-GS3, P-L, P-T2.
#[must_use]
pub fn get_shortcut<W: ?Sized, H, E>(
    window: &W,
    id: &str,
    custom_keys_for: impl FnOnce(&W) -> H,
    get_key_data: impl FnOnce(&H, &str) -> Option<E>,
) -> Option<E> {
    // JS: return this.#customKeysFor(window).getKeyData(id);
    let carrier = custom_keys_for(window);
    get_key_data(&carrier, id)
}

// --- Q1314: getConflict (ZenKeyboardShortcuts.sys.mjs:350) ---

/// Clean-room port: the conflict reader (`getConflict`,
/// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:350-355`, Q1314 —
/// size 6): the stored value passes back VERBATIM when it is a
/// member of `CONFLICT_VALUES` (probe GC1 — the membership
/// check runs BEFORE the table: a stored `zen` on an absent id
/// still answers `zen`, probe GC5); ANY other answer (unknown
/// string — GC2; null/undefined unset — GC3) falls back to
/// `getDefaultConflict(id)` — the ALREADY-PORTED
/// `get_default_conflict` (Q1024) called DIRECTLY (the
/// structural sharing — the B182 binding_from_legacy→
/// binding_from precedent), so the `conflict_of` seam passes
/// THROUGH to it; an absent id + unset answers `ask`
/// (`CONFLICT_DEFAULT_BY_ID.get(id) ?? CONFLICT_ASK` — GC4).
/// `lazy.CustomKeys.getZenConflict` is host-side (zero queue
/// rows — the B173 Services-FFI precedent); the stored answer
/// is `Option<String>` (None = null/undefined). Probe
/// b183_probe.js GC1-GC5, P-L, P-T2.
#[must_use]
pub fn get_conflict(
    id: &str,
    get_zen_conflict: impl FnOnce(&str) -> Option<String>,
    conflict_of: impl FnOnce(&str) -> Option<String>,
) -> String {
    // JS: const value = lazy.CustomKeys.getZenConflict(id);
    let value = get_zen_conflict(id);
    // JS: return CONFLICT_VALUES.includes(value)
    //       ? value
    //       : this.getDefaultConflict(id);
    match value {
        Some(stored) if CONFLICT_VALUES.contains(&stored.as_str()) => stored,
        _ => get_default_conflict(id, conflict_of),
    }
}

// --- Q1316: setConflict (ZenKeyboardShortcuts.sys.mjs:365) ---

/// Clean-room port: the conflict writer (`setConflict`,
/// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:365-373`, Q1316 —
/// size 9): the membership gate THROWS on an unknown value —
/// the JS `throw new Error(...)` becomes `Result<(), String>`
/// with the EXACT template-literal message
/// `Unknown shortcut conflict choice: <value>` (probe SC2 —
/// the fragment-reference lesson: the test asserts the joined
/// literal); the set is NOT called on the throw path (SC2b).
/// QUARK (recorded, not fixed): the stored answer is
/// `value == getDefaultConflict(id) ? null : value` — a value
/// EQUAL TO THE DEFAULT is stored as NULL (SC3: `website` on
/// `key_find` → null; SC5: `ask` on an ABSENT id → the default
/// IS `ask` → null — the equality quark extends to the
/// fallback); the comparison is plain string equality (the JS
/// `==` on two strings — SameValueZero). The `conflict_of`
/// seam feeds the ALREADY-PORTED `get_default_conflict`
/// (structural sharing — the B182 precedent);
/// `lazy.CustomKeys.setZenConflict` is host-side (zero queue
/// rows). Probe b183_probe.js SC1-SC5, P-L, P-T2.
pub fn set_conflict(
    id: &str,
    value: &str,
    conflict_of: impl FnOnce(&str) -> Option<String>,
    set_zen_conflict: impl FnOnce(&str, Option<&str>),
) -> Result<(), String> {
    // JS: if (!CONFLICT_VALUES.includes(value)) {
    //       throw new Error(`Unknown shortcut conflict choice: ${value}`);
    //     }
    if !CONFLICT_VALUES.contains(&value) {
        return Err(format!("Unknown shortcut conflict choice: {value}"));
    }
    // JS: lazy.CustomKeys.setZenConflict(id,
    //       value == this.getDefaultConflict(id) ? null : value);
    let default = get_default_conflict(id, conflict_of);
    set_zen_conflict(id, if value == default { None } else { Some(value) });
    Ok(())
}

// --- Q1317: applyDefaultConflicts (ZenKeyboardShortcuts.sys.mjs:380) ---

/// Clean-room port: the default-conflict marker
/// (`#applyDefaultConflicts`, `src/zen/kbs/ZenKeyboardShortcuts
/// .sys.mjs:380-387`, Q1317 — size 7): loops the port-owned
/// `CONFLICT_DEFAULT_BY_ID` table (44 entries — the JS Map
/// INSERTION order: the 17 zen ids FIRST, then the 27 website
/// ids — probe AD1/AD1b) and for each id writes the attribute
/// `zen-website-conflict-default` (DASHES — the port-owned
/// literal; probe AD3). QUARK (recorded, not fixed): the JS
/// OPTIONAL CHAINING `getElementById(id)?.setAttribute(...)` —
/// a MISSING element is SILENTLY SKIPPED (no call, no throw —
/// probe AD2); the port models it with `if let Some`. The
/// `#`-private method becomes a free function (the
/// migration_version getter precedent); `window.document` is
/// host plumbing — the seam is `get_element(window, id)`
/// (`Option<E>` = the `?.`-miss); E stays OPAQUE (the member
/// surface belongs to the host side — the B172/B177 precedent);
/// W is `?Sized` (the B182 lesson — a fat window reference).
/// MULTI-USE seams (`impl Fn` — the B181 convention: the
/// element getter runs once per table entry, the attribute
/// writer up to 44 times). Probe b183_probe.js AD1-AD4,
/// P-L, P-T2.
pub fn apply_default_conflicts<W: ?Sized, E>(
    window: &W,
    get_element: impl Fn(&W, &str) -> Option<E>,
    set_attribute: impl Fn(&E, &str, &str),
) {
    // JS: for (const [id, value] of CONFLICT_DEFAULT_BY_ID) {
    //       window.document.getElementById(id)?.setAttribute(
    //         "zen-website-conflict-default", value);
    //     }
    for (id, value) in CONFLICT_DEFAULT_BY_ID {
        if let Some(element) = get_element(window, id) {
            set_attribute(&element, CONFLICT_DEFAULT_ATTRIBUTE, value);
        }
    }
}

// --- Q1302: normalizeModifiers (ZenKeyboardShortcuts.sys.mjs:162) ---

/// Clean-room port: the modifier normalizer
/// (`normalizeModifiers`, `src/zen/kbs/ZenKeyboardShortcuts.
/// sys.mjs:162-186`, Q1302 — size 28): the platform-
/// conditional Set normalization. QUARKS (recorded, not
/// fixed): (1) `AppConstants.platform` is read TWICE in the
/// original (:163 isMac + :176 the win check) — a bare chrome
/// global constant; the port takes ONE `platform: &str`
/// snapshot (the B180 migrate_v7 data-parameter precedent —
/// injection as data; a host mutation between the reads would
/// diverge, but the global is constant); (2) the platform
/// comparisons are EXACT == (case-sensitive, no trim — "Macosx"
/// / "macosx " both read as NON-mac — probe P-T2; the B180 V2
/// quark class); (3) `meta` on `win` is DROPPED (neither leg
/// adds — probe NM3a); (4) the JS `Set` dedups at insertion —
/// the port collects, SORTS, then dedups (the final
/// `[...out].sort()` makes insertion order irrelevant —
/// sorted-unique values are IDENTICAL either way); (5)
/// trim+lowercase per name (the ASCII-identical class — the
/// B182 to_uppercase note); unknown names are DROPPED (the
/// switch has no default — NM6); the answer is ALWAYS a string
/// ("" on no hits — NM7). Probe b184_probe.js NM1-NM9, P-L,
/// P-T2.
#[must_use]
pub fn normalize_modifiers(names: &[&str], platform: &str) -> String {
    // JS: const isMac = AppConstants.platform == "macosx";
    let is_mac = platform == "macosx";
    // JS: const out = new Set(); for (let name of names) { ... }
    let mut out: Vec<&str> = Vec::new();
    for name in names {
        // JS: name = name.trim().toLowerCase();
        let lowered = name.trim().to_lowercase();
        match lowered.as_str() {
            // JS: case "ctrl": case "control":
            //       out.add(isMac ? "control" : "accel"); break;
            "ctrl" | "control" => out.push(if is_mac { "control" } else { "accel" }),
            // JS: case "accel": out.add("accel"); break;
            "accel" => out.push("accel"),
            // JS: case "meta": if (isMac) { out.add("accel"); }
            //     else if (AppConstants.platform != "win") { out.add("meta"); }
            //     break;
            "meta" => {
                if is_mac {
                    out.push("accel");
                } else if platform != "win" {
                    out.push("meta");
                }
            }
            // JS: case "alt": case "shift": out.add(name); break;
            // (name IS the trimmed-lowercased match here)
            "alt" | "shift" => out.push(if lowered == "alt" { "alt" } else { "shift" }),
            // JS: (no default — unknown names dropped)
            _ => {}
        }
    }
    // JS: return [...out].sort().join(",");
    out.sort();
    out.dedup();
    out.join(",")
}

// --- Q1306: sameBinding (ZenKeyboardShortcuts.sys.mjs:224) ---

/// The JS `modifiers?.split(",") ?? []` collapse: absent
/// modifiers → the EMPTY slice; present → the comma-split
/// (the JS `""` string splits to ONE empty string — the port's
/// `split(',')` on "" yields the same; both normalize to "" —
/// probe SB6).
fn split_modifiers(modifiers: Option<&str>) -> Vec<&str> {
    match modifiers {
        Some(m) => m.split(',').collect(),
        None => Vec::new(),
    }
}

/// Clean-room port: the binding comparer (`sameBinding`,
/// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:224-232`, Q1306 —
/// size 8): the THREE-WAY AND — (1) the normalized modifiers
/// (each side's `modifiers?.split(",") ?? []` fed to the
/// ALREADY-PORTED `normalize_modifiers` — the structural
/// sharing, the B182/B183 precedents; the platform is ONE
/// snapshot forwarded to both calls — the original reads the
/// global inside each call); (2) `(a.key ?? "").toUpperCase()`
/// equality (the null-coalescing to "" — None ≡ ""); (3) the
/// same for `keycode`. The JS `&&` SHORT-CIRCUITS left-to-
/// right (the modifiers leg decides first — the key/keycode
/// legs never run on a modifiers mismatch — recorded; the
/// legs are pure, so no observable difference). Comparisons
/// are plain string equality (the JS `==` on strings). Probe
/// b184_probe.js SB1-SB6, P-L, P-T2.
#[must_use]
pub fn same_binding(a: &CustomKeysBinding, b: &CustomKeysBinding, platform: &str) -> bool {
    // JS: normalizeModifiers(a.modifiers?.split(",") ?? []) ==
    //       normalizeModifiers(b.modifiers?.split(",") ?? []) &&
    normalize_modifiers(&split_modifiers(a.modifiers.as_deref()), platform)
        == normalize_modifiers(&split_modifiers(b.modifiers.as_deref()), platform)
    // JS: && (a.key ?? "").toUpperCase() == (b.key ?? "").toUpperCase() &&
        && a.key.as_deref().unwrap_or("").to_uppercase()
            == b.key.as_deref().unwrap_or("").to_uppercase()
    // JS: && (a.keycode ?? "").toUpperCase() == (b.keycode ?? "").toUpperCase()
        && a.keycode.as_deref().unwrap_or("").to_uppercase()
            == b.keycode.as_deref().unwrap_or("").to_uppercase()
}

// --- B186: the l10n default-binding resolver (Q1307 —
//     ZenKeyboardShortcuts.sys.mjs; kbs-моментум B182-B184).

/// The console.error prefix constant (observed:
/// `ZenKeyboardShortcuts.sys.mjs:258` — the catch leg of
/// `defaultBindingOf`).
pub const L10N_ERROR_PREFIX: &str = "Zen CKS: Could not resolve default key for";

/// Clean-room port: the default-binding resolver (`defaultBindingOf`,
/// `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:240-262`, Q1307 —
/// size 22, medium): reads `key`/`keycode`/`data-l10n-id` off
/// the element (the element itself is host-side data — the
/// `preference()` get_attribute-seam precedent), and WHEN BOTH
/// key AND keycode are FALSY (JS truthiness: null AND "" —
/// probe D10; a single SPACE is TRUTHY — D10b) AND the l10n
/// id is truthy, resolves the defaults through the l10n seam.
/// The `await keyEl.ownerDocument.l10n.formatMessages([{ id }])`
/// hop is a SYNC seam (the add_keys precedent — caller-supplied
/// l10n; NO event loop fabricated); the `[{ id }]` request
/// shape + the `[message]` destructuring + the
/// `message?.attributes ?? []` collapse are host-side (the
/// seam yields the attribute-pair list — probe D8 pins the
/// collapse equivalence across the matrix). The iteration is
/// LAST-WINS (assignment semantics — D5); unknown names are
/// IGNORED (D6). A THROW anywhere inside the try leg (the
/// rejection OR the `ownerDocument.l10n` property access)
/// travels to the console.error seam — the caught value AS
/// DATA (the welcome_ops precedent — never rethrown) — and
/// the binding CONTINUES with the original falsy values (D7).
/// The final line DELEGATES to the ALREADY-PORTED
/// `binding_from_attributes` (Q1305 — the B184 structural-
/// sharing precedent), passing its `binding_from` seam
/// through; `modifiers` is read LAST (the return line — after
/// the l10n leg — D9). Probe b186_probe.js D1-D11, P-L, P-T2.
#[must_use]
pub fn default_binding_of(
    get_attribute: impl Fn(&str) -> Option<String>,
    format_messages: impl FnOnce(&str) -> Result<Vec<(String, String)>, String>,
    log_error: impl FnOnce(&str, &str, String),
    binding_from: impl FnOnce(Vec<String>, Option<&str>, Option<&str>) -> CustomKeysBinding,
) -> CustomKeysBinding {
    // JS: let key = keyEl.getAttribute("key");
    let mut key = get_attribute("key");
    // JS: let keycode = keyEl.getAttribute("keycode");
    let mut keycode = get_attribute("keycode");
    // JS: const l10nId = keyEl.getAttribute("data-l10n-id");
    let l10n_id = get_attribute("data-l10n-id");
    // JS: if (!key && !keycode && l10nId) {
    if key.as_deref().is_none_or(str::is_empty) && keycode.as_deref().is_none_or(str::is_empty) {
        if let Some(l10n_id) = l10n_id.as_deref().filter(|s| !s.is_empty()) {
            // JS: try { const [message] = await
            //       keyEl.ownerDocument.l10n.formatMessages([
            //         { id: l10nId },
            //       ]);
            //       for (const { name, value } of message?.attributes ?? []) {
            //         if (name == "key") { key = value; }
            //         else if (name == "keycode") { keycode = value; }
            //       }
            //     } catch (e) {
            //       console.error("Zen CKS: Could not resolve default key for",
            //         l10nId, e);
            //     }
            match format_messages(l10n_id) {
                Ok(attributes) => {
                    for (name, value) in attributes {
                        if name == "key" {
                            key = Some(value);
                        } else if name == "keycode" {
                            keycode = Some(value);
                        }
                    }
                }
                Err(e) => log_error(L10N_ERROR_PREFIX, l10n_id, e),
            }
        }
    }
    // JS: return bindingFromAttributes(keyEl.getAttribute("modifiers"),
    //       key, keycode);
    binding_from_attributes(
        get_attribute("modifiers").as_deref(),
        key.as_deref(),
        keycode.as_deref(),
        binding_from,
    )
}

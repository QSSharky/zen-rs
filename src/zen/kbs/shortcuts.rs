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

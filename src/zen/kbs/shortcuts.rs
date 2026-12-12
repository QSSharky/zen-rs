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

/// Clean-room `bindingFromAttributes(modifiers, key, keycode)` (Q1015).
///
/// Original `ZenKeyboardShortcuts.sys.mjs:220-222`:
/// `return bindingFrom(modifiers ? modifiers.split(",") : [], key, keycode);`
///
/// The `modifiers` attribute string (consumer `defaultBindingOf`,
/// `:260`: `keyEl.getAttribute("modifiers")` — `string | null`) is split
/// on commas when truthy, else an empty name list is forwarded. JS truthiness
/// folds `null`/`undefined`/`""` into the empty side; `Option<&str>` with an
/// empty check is the exact fold (`"".split(",")` would give `[""]`, never
/// reached). `key`/`keycode` are `getAttribute` results too (`string | null`,
/// `:242-243`) and pass through untouched — their falsy folding belongs to
/// the `bindingFrom` target (host side). The `bindingFrom` target (Q1013,
/// own position, not yet implemented) is injected as a closure; the unit
/// returns its result unchanged. `split(",")` semantics match Rust
/// `split(',')` exactly (trailing/leading/double commas keep empty fields).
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

/// Clean-room `get legacyFilePath()` (Q1018).
///
/// Original `ZenKeyboardShortcuts.sys.mjs:268-270`:
/// `return PathUtils.join(PathUtils.profileDir, LEGACY_FILE);`
///
/// `PathUtils` is host state (XPCOM module): the profile directory and the
/// join itself are injected. The unit pins the argument order (directory
/// first, `LEGACY_FILE` second — observable through the seam's received
/// pair), the pinned constant, and passes the join result through. The
/// consumer `#migrateLegacyShortcuts` (`:557`) reads the path for
/// `IOUtils.readJSON` — host side at the seam. No instance state is read
/// (the getter body touches no `this` member), so there is no receiver.
#[must_use]
pub fn legacy_file_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, LEGACY_FILE)
}

/// Clean-room `getDefaultConflict(id)` (Q1024).
///
/// Original `ZenKeyboardShortcuts.sys.mjs:361-363`:
/// `return CONFLICT_DEFAULT_BY_ID.get(id) ?? CONFLICT_ASK;`
///
/// The `CONFLICT_DEFAULT_BY_ID` map (module data, `:48-101`: ids grouped
/// under `CONFLICT_ZEN`/`CONFLICT_WEBSITE`, flattened to id -> value) stays
/// host-side behind the `conflict_of` seam; `Map.get` misses fold to `None`.
/// The `??` default is the pinned `CONFLICT_ASK` (`"ask"`). Consumers:
/// `getConflict` (`:354`) and `setConflict` (`:371`). `id` is a `string`
/// per the JSDoc (`@param {string} id`); the unit validates nothing — a
/// present entry passes through as-is (no `CONFLICT_VALUES` filtering
/// inside this unit; that filtering lives in `getConflict`, host side).
#[must_use]
pub fn get_default_conflict(id: &str, conflict_of: impl FnOnce(&str) -> Option<String>) -> String {
    conflict_of(id).unwrap_or_else(|| CONFLICT_ASK.to_string())
}

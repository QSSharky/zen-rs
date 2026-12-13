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

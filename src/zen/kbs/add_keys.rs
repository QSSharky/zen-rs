// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pure key data; `data.title` can be updated without DOM.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyData {
    pub id: String,
    pub title: String,
}

/// `keys` category map. `BTreeMap` deterministic.
pub type KeyCategoryMap = std::collections::BTreeMap<String, Vec<KeyData>>;

/// Result of `addKeys`; no actor/DOM mutation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AddKeysResult {
    pub zen_keys: KeyCategoryMap,
    pub keys: KeyCategoryMap,
    pub output: KeyCategoryMap,
}

/// Clean-room `async addKeys(actor, keys)` core with caller-supplied localization/data.
///
/// Original `ZenKeyboardShortcuts.sys.mjs`: collect `ZEN_KEY_CATEGORIES`, `l10n`, `actor.getKeyData`, `menu.label`,
/// `entries`, skip no data, `zenKeys[label]={...keys[label],...entries}`, `delete keys[label]`, return `{...zenKeys,...keys}`.
/// No `JSWindowActorParent`, `browsingContext`, `topChromeWindow.document`, `document.getElementById`, `l10n` async,
/// `CustomKeysParent`, `getShortcuts`, `#customKeysFor`, `sendAsyncMessage`, no `ZEN_KEY_CATEGORIES` fabricated.
/// `zen_keys` caller built; `keys` not mutated; output `zen_keys` + original. no no-op.
#[must_use]
pub fn add_keys(keys: KeyCategoryMap, mut zen_keys: KeyCategoryMap) -> AddKeysResult {
    let original_keys = keys.clone();
    let mut remaining = keys;
    for (label, entries) in zen_keys.iter_mut() {
        if let Some(existing) = remaining.remove(label) {
            let mut merged = existing;
            merged.extend(entries.iter().cloned());
            *entries = merged;
        }
    }
    let mut output = zen_keys.clone();
    output.extend(
        remaining
            .iter()
            .map(|(label, entries)| (label.clone(), entries.clone())),
    );
    AddKeysResult {
        zen_keys,
        keys: original_keys,
        output,
    }
}

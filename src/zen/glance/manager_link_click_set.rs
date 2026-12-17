// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use super::manager_accessors::{LastLinkClickDataStore, LinkClickDataPayload};

// --- Q1228: set lastLinkClickData (ZenGlanceManager.mjs:502) ---

/// Clean-room port: Set the last link click data (`set lastLinkClickData(data)`,
/// `ZenGlanceManager.mjs:502-504`, Q1228 — size 3). The setter stores the
/// argument into the manager's one-slot host state VERBATIM (probe S1/S2 —
/// last-write-wins, one slot, no queue, no accumulation); the per-instance
/// slot is the host state (probe S4); NO return value is observable (probe
/// S5 — the JS assignment expression evaluates to undefined).
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
///
/// NOTE (B173/B169 precedent — the name-match audit contract): the
/// canonical name `last_link_click_data` lives in TWO modules — this
/// setter (Q1228) and the getter direction in `manager_accessors.rs`
/// (Q1229). The earlier set_-prefixed home was INVISIBLE to the audit
/// (the canonical name is the only discovery token). The parent level
/// (`glance/mod.rs`) re-exports NEITHER direction of this module — the
/// canonical path only; the tests reach this port via the FULL module
/// path (the setter-side binary cites its own row's line only).
pub fn last_link_click_data(store: &mut LastLinkClickDataStore, data: LinkClickDataPayload) {
    // JS: this.#lastLinkClickData = data;
    store.value = data;
}

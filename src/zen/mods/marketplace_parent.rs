// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use super::lib::ZenMods;

/// Clean-room port of the `modsManager` getter (`ZenModsMarketplaceParent`, `actors/ZenModsMarketplaceParent.sys.mjs:10-12` (Q2052)
/// details: archive/FUNCTIONS_modules_B054.md.
#[must_use]
pub fn mods_manager(resolve_gzen_mods: impl FnOnce() -> ZenMods) -> ZenMods {
    resolve_gzen_mods()
}

/// Fixed actor-message name used by `updateChildProcesses` (observed
/// constant, `ZenModsMarketplaceParent.sys.mjs:66`).
const MOD_CHANGED_MESSAGE: &str = "ZenModsMarketplace:ModChanged";

/// Observed payload object `{ modId }` built by `updateChildProcesses`
/// (`ZenModsMarketplaceParent.sys.mjs:66`). Only the one observed field
/// is carried; no other members are fabricated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModChangedPayload<'a> {
    /// Observed field `modId` (the mod identifier string).
    pub mod_id: &'a str,
}

/// Clean-room `async updateChildProcesses(modId)`. Original observation (`ZenModsMarketplaceParent.sys.mjs:65-67`) (Q2054)
/// details: archive/FUNCTIONS_modules_B055.md.
pub fn update_child_processes(
    mod_id: &str,
    send_async_message: impl FnOnce(&str, ModChangedPayload),
) {
    send_async_message(MOD_CHANGED_MESSAGE, ModChangedPayload { mod_id });
}

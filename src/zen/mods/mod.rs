// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub mod dom;
pub mod lib;
pub mod lifecycle;
pub mod marketplace;
pub mod marketplace_child;
pub mod marketplace_parent;
pub mod ops;
pub mod stylesheet;
pub mod tests;
pub mod timers;

pub use lib::{
    compare_versions, compose_mod_api_url, get_stylesheet_path_for_mod, handle_disable_mods,
    mods_data_file, mods_root_path, sanitize_mod_name, style_sheet_path, update_pref, ZenMods,
};
// (NOTE — B242: the twin canonical names `enable_mod`/`disable_mod`
// in lifecycle.rs are NOT re-exported at the mods level —
// marketplace.rs already carries them (the gZenMarketplaceManager
// ports of zen-settings.js:173-183, Q0010/Q0011 — the boosts
// get_element_by_id precedent); the lifecycle twins are reached by
// the FULL path zen::mods::lifecycle::enable_mod / ::disable_mod.
// NOTE — B202: `remove_mod` (Q2032, ZenMods.mjs:580) joins the
// same twins rule — marketplace.rs carries the flat name (Q0009
// zen-settings.js:167, the B061 era); the lifecycle twin is
// reached by zen::mods::lifecycle::remove_mod. The B202 additions
// WITHOUT twin — get_mods / trigger_mods_update /
// check_for_mod_changes (+ the ModsRead / ModsAnswer carriers) —
// ARE flat-exported, the is_mod_installed / update_mods precedent.)
// NOTE — B203: the lambda rows Q2030 / Q2031 OCCUPY the literal
// names `map` / `filter` in lifecycle.rs (the spring_ops.rs /
// callbacks_ops.rs precedent) — NOT flat-exported (the bare
// generic names at the mods level would collide with the FUTURE
// ZenMods lambda rows Q2008/Q2012/Q2026/Q2028 — a separate ops
// module is prescribed, QUESTIONS B203); the full paths are
// zen::mods::lifecycle::map / ::filter. The B203 cluster ports
// download_url_to_file / install_mod / request_mod /
// check_for_mods_updates (+ the DownloadFetch / RequestFetch /
// RequestOutcome / ModUpdateInput / MapOutcome carriers) carry NO
// twin — flat-exported (the B202 precedent; the lib.rs scaffold
// mock METHODS are impl-namespace — no free-fn collision, the
// B242 note).
pub use lifecycle::{
    check_for_mod_changes, check_for_mods_updates, download_url_to_file, get_mods, install_mod,
    is_mod_installed, request_mod, trigger_mods_update, update_mods, DownloadFetch, MapOutcome,
    ModUpdateInput, ModsAnswer, ModsRead, RequestFetch, RequestOutcome,
};
pub use marketplace::{
    build_mods_list, check_for_theme_updates, check_for_update_click, disable_mod, enable_mod,
    export_themes, import_themes, init, init_disable_all, init_import_export, mods_list, observe,
    promise, remove_mod, FileImportEvent, FileImportOutcome, FileImportResolution, ModEntry,
    ModOption, ModPreference, DEBOUNCE_DELAY_MS, IMPORT_TIMEOUT_MS, TOGGLE_REENABLE_TIMEOUT_MS,
};
pub use marketplace_child::{
    action_button, action_button_uninstall, add_buttons, check_for_mod_updates,
    handle_mod_installation_event, handle_mod_uninstall_event, initiate_mods_marketplace,
    is_theme_installed, ActionButton, AddButtonsOutcome, InitiateModsMarketplaceOutcome,
    InstallEventSource, InstallModPayload, ThemeButton, ThemeIdPayload, UninstallModPayload,
    ACTION_BUTTON_ID, ACTION_BUTTON_UNINSTALL_ID,
};
// NOTE — B262: the «marketplace-child actor message/event quintet»
// family (Q2042 checkForModUpdates :30 / Q2043 initiateModsMarketplace
// :36 / Q2046 isThemeInstalled :53 / Q2050 handleModUninstallEvent
// :135 / Q2051 handleModInstallationEvent :144 —
// ZenModsMarketplaceChild.sys.mjs) rides the EXISTING marketplace_child.rs
// family module (the action_button / add_buttons precedent). The FIVE fn
// names + the SIX carriers (ThemeButton / InstallEventSource /
// ThemeIdPayload / UninstallModPayload / InstallModPayload /
// InitiateModsMarketplaceOutcome) carry NO twin anywhere in the repo
// (the src/ scan came back clean — is_theme_installed is DISTINCT from
// the lifecycle is_mod_installed twin) — FLAT-exported (the B202
// precedent). The actor-message dispatch rides the boosts/child_ops.rs +
// marketplace_parent.rs seam convention (`impl FnOnce(&str, Payload)` +
// private channel-literal consts); the DOM side effects (preventDefault /
// button.disabled) are RECORDED as comments, NEVER fabricated; the
// getAttribute read rides the ThemeButton carrier. The channel literals
// + the zen-theme-id attribute name + the 0 ms delay ride VERBATIM.
pub use marketplace_parent::{mods_manager, update_child_processes, ModChangedPayload};
// NOTE — B205: the «preferences ops» family (Q2008 map :87 /
// Q2025 getModPreferences :457 / Q2026 filter :471 / Q2027 init
// :485 / Q2028 map :500 — Q2008 and Q2028 are IDENTICAL lambda
// bodies — ONE port ops::map for BOTH attributions) lives in the
// NEW ops.rs family module (the QUESTIONS B203 prescription — the
// literal names map/filter are OCCUPIED in lifecycle.rs, the «one
// canonical name per name» policy; the zen:: glob collision check
// came back clean — the B401 manager_ops lesson). The names `map` /
// `filter` / `init` carry twins (lifecycle::map / lifecycle::filter
// / marketplace::init — the latter FLAT-exported above) — NOT
// flat-exported (the B242/twins rule; the full paths
// zen::mods::ops::map / ::filter / ::init). `get_mod_preferences` +
// the ModsMapInput / ModsMapOutput / PreferenceEntry carriers carry
// NO twin — FLAT-exported (the B202 precedent).
pub use ops::{get_mod_preferences, ModsMapInput, ModsMapOutput, PreferenceEntry};
// NOTE — B204: the «Stylesheet service» family (Q2001 modsBackend /
// Q2005 readStylesheet / Q2006 insertStylesheet / Q2007
// rebuildModsStylesheet / Q2013 writeStylesheet) lives in the NEW
// stylesheet.rs family module (the marketplace-split precedent —
// the B242 lifecycle note). The names carry NO twin anywhere in
// the repo (the mods_backend / read_stylesheet / insert_stylesheet
// / rebuild_mods_stylesheet / write_stylesheet scan came back
// clean — the lib.rs handle_disable_mods SEAM PARAMETER of the
// same name is not an export) — FLAT-exported (the B202
// precedent). The kZen constants stay PRIVATE (stylesheet.rs);
// the StylesheetModInput / ModPrefsEntry carriers ride the
// family.
pub use stylesheet::{
    insert_stylesheet, mods_backend, read_stylesheet, rebuild_mods_stylesheet, write_stylesheet,
    ModPrefsEntry, StylesheetModInput,
};
// NOTE — B206: the «timer factories» family (Q2017 throttle :383 /
// Q2018 debounce :396 — ZenMods.mjs closure-factory methods) lives
// in the NEW timers.rs family module. BOTH names are NON-FLAT (no
// mods-level re-export): `throttle`'s canonical name is SHARED —
// the actions.rs ZenCommonActions::throttle MOCK METHOD (the Q0741
// stand-in, «// Mocked»-marked) + the Q0741 original row
// (ZenCommonUtils.mjs:200 — a TRAILING-edge body under the NAME,
// stays NOT_STARTED) — the B242/twins spirit keeps an ambiguous
// canonical module-scoped; `debounce` carries no twin, but the PAIR
// rides one family scope for symmetry (the decision recorded in the
// timers.rs module doc). The marketplace `debounce_handler` seam
// (:508, wired :1042 with DEBOUNCE_DELAY_MS=500) stays AS-IS —
// wiring to this port is a future integration phase (B242 form).
// Full paths: zen::mods::timers::throttle / ::debounce.
// NOTE — B207: the «prefs pipeline» family (Q2009 getEnabledMods
// :104 / Q2010 setDefaults :128 — ZenMods.mjs rebuild-pipeline
// methods) rides the EXISTING ops.rs family module (the §9
// «кандидат ops-семьи» preparation — the init seam
// Result<Vec<ModsMapInput>, String> already consumes the Q2009
// answer shape). BOTH names NON-FLAT (the ops-family precedent:
// zen::mods::ops::get_enabled_mods / ::set_defaults). The §9
// rebuild seams (get_enabled_mods: Vec<StylesheetModInput> /
// set_defaults: &[ModPrefsEntry]) adapt host-side in the future
// integration phase (B242 form) — the rebuild_mods_stylesheet
// wiring is NOT touched by this port batch.
// NOTE — B208: the «DOM writer» family (Q2011 writeToDom :177 /
// Q2012 map :185 — the ZenMods.mjs rebuild+init terminal step)
// rides the NEW dom.rs family module. The §9 seam designed handle
// carriers (ModPrefsEntry/ModsMapOutput) but BOTH lack the per-pref
// property/type the :185 lambda destructures — the port owns the
// DATA carriers DomModInput/DomPrefInput instead; the host wiring
// (B242 form) resolves the handles into them. The literal name
// `map` is the THIRD NON-FLAT instance (lifecycle::map B203 /
// ops::map B205 / dom::map B208 — the B203 literal-name policy
// rejects prefixed twins; the three ports cover DIFFERENT original
// units). Both names NON-FLAT: full paths zen::mods::dom::
// write_to_dom / ::map. The rebuild/init wiring is NOT touched by
// this port batch.

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

pub struct ZenMods {
    pub mods_data_file: PathBuf,
    pub mods_root_path: PathBuf,
    pub update_pref: String,
}

pub struct Mod {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub style: String,
    pub readme: String,
    pub preferences: Option<String>,
}

impl ZenMods {
    pub fn new(mods_data_file: PathBuf, mods_root_path: PathBuf, update_pref: String) -> Self {
        Self {
            mods_data_file,
            mods_root_path,
            update_pref,
        }
    }

    pub async fn get_mods(&self) -> Result<HashMap<String, Mod>, String> {
        // Mocked
        Ok(HashMap::new())
    }

    pub async fn remove_mod(&self, mod_id: &str, trigger_update: bool) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub async fn enable_mod(&self, mod_id: &str) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub async fn disable_mod(&self, mod_id: &str) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub async fn update_mods(&self, mods: Option<HashMap<String, Mod>>) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub fn trigger_mods_update(&self) {
        // Mocked
    }

    pub async fn install_mod(&self, mod_data: Mod) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub async fn check_for_mod_changes(&self) -> Result<(), String> {
        // Mocked
        Ok(())
    }

    pub async fn request_mod(&self, mod_id: &str) -> Result<Option<Mod>, String> {
        // Mocked
        Ok(None)
    }

    pub async fn is_mod_installed(&self, mod_id: &str) -> bool {
        // Mocked
        false
    }

    fn get_mod_folder(&self, mod_id: &str) -> PathBuf {
        self.mods_root_path.join(mod_id)
    }
}

/// Clean-room port of the private `styleSheetPath` getter
/// (`nsZenMods`, `ZenMods.mjs:52-54`, Q2002).
///
/// Original observation: `return PathUtils.join(PathUtils.profileDir,
/// "chrome", "zen-themes.css");` — the generated stylesheet that
/// aggregates all enabled mods. `PathUtils` is host state (XPCOM
/// module): the profile directory and the three-component join itself
/// are injected. The unit pins the component order (profile directory
/// first, then the literal `"chrome"` subdirectory, then
/// `"zen-themes.css"` — observable through the seam's received triple)
/// and passes the join result through. The getter body touches no
/// `this` member, so there is no receiver. Consumers (measured, same
/// file): `:69` reads the stylesheet via `IOUtils.readUTF8` and `:289`
/// writes it via `IOUtils.write` — host side at the seam.
///
/// Precedent: `legacy_file_path` (`zen/kbs/shortcuts.rs:79`) and
/// `store_path` (`zen/live_folders/lib.rs:160`) inject the same seam;
/// the arity here is three components because the original join takes
/// three arguments.
#[must_use]
pub fn style_sheet_path(
    profile_dir: &str,
    join: impl FnOnce(&str, &str, &str) -> String,
) -> String {
    join(profile_dir, "chrome", "zen-themes.css")
}

/// Clean-room port of the `updatePref` getter
/// (`nsZenMods`, `ZenMods.mjs:412-414`, Q2020).
///
/// Original observation: `get updatePref() { return
/// "zen.mods.updated-value-observer"; }` — a constant identity
/// getter: the body touches no `this` member and no host state, so
/// there is no receiver and no seam. The pref name is the channel
/// through which the preferences UI and the mod manager coordinate
/// stylesheet rebuilds; measured consumers: `zen-settings.js:36`
/// and `:40` add/remove a preference observer on it, `ZenMods.mjs:518`
/// and `:523` add/remove the rebuild observer on it, and `:631-632`
/// read it via `Services.prefs.getBoolPref`. The 31-character
/// string is ported verbatim.
///
/// Precedent: the B051/B052 identity getters (`key`, `brand_image`,
/// `display_name_l10n_id`) pin their constants the same way. The
/// carrier struct field `update_pref` (host-supplied `String`,
/// `lib.rs:13`) is separate state; a free function of the same name
/// coexists with it (different namespaces — no collision, verified
/// crate-wide).
#[must_use]
pub fn update_pref() -> &'static str {
    "zen.mods.updated-value-observer"
}

/// Clean-room port of the private method `handleDisableMods`
/// (`nsZenMods`, `ZenMods.mjs:56-58`, Q2003).
///
/// Original observation: `async handleDisableMods() { await
/// this.rebuildModsStylesheet(); }` — the disable-all observer
/// handler: pure delegation to the stylesheet rebuild, no payload,
/// no return value. Measured wiring: `:517` binds the handler to
/// the instance and `:519` registers it on the pref
/// `"zen.themes.disable-all"` (the preferences UI flips that pref
/// at `zen-settings.js:130`). The delegation target
/// `rebuildModsStylesheet` is its own queue position (Q2007,
/// not started) and reads host state — host side at this seam.
/// The call is awaited: the unit models the synchronous delegation
/// seam; the async completion is host-side (recorded — the
/// `collapse_all_folders` Q0967 and `unload_all_tabs` Q0906
/// precedents). The body reads no receiver member beyond the
/// delegation, so the seam takes no arguments.
pub fn handle_disable_mods(rebuild_mods_stylesheet: impl FnOnce()) {
    rebuild_mods_stylesheet()
}

/// Clean-room port of the private method `getStylesheetPathForMod`
/// (`nsZenMods`, `ZenMods.mjs:60-62`, Q2004).
///
/// Original observation: `return PathUtils.join(this.getModFolder(mod.id),
/// "chrome.css");` — the per-mod stylesheet path inside the mod's
/// folder. `getModFolder` is already ported (private method
/// `get_mod_folder` at `lib.rs:83`, Q2023 done, `PathBuf::join`);
/// its output enters this unit as the seam argument `mod_folder` —
/// the unit does not re-fabricate the mod-folder semantics.
/// `PathUtils` is host state (XPCOM module): the join itself is
/// injected as a two-argument seam (precedents: `legacy_file_path`
/// Q1018 at `zen/kbs/shortcuts.rs:79` and `store_path` at
/// `zen/live_folders/lib.rs:160` — the two-component join shape;
/// B052's `style_sheet_path` is the three-component sibling). The
/// unit pins the second component verbatim (`"chrome.css"`, 10
/// characters — observable through the seam's received pair) and
/// passes the join result through. Sole measured consumer: `:260`
/// (the private stylesheet writer assigns `mod._filePath` — host
/// side at the seam). Recorded quirk: the ported `get_mod_folder`
/// uses `PathBuf::join`, which appends a trailing separator for an
/// empty mod id — the seam passes through whatever the host
/// computed (not fixed here).
#[must_use]
pub fn get_stylesheet_path_for_mod(
    mod_folder: &str,
    join: impl FnOnce(&str, &str) -> String,
) -> String {
    join(mod_folder, "chrome.css")
}

/// Clean-room port of the `modsRootPath` getter
/// (`nsZenMods`, `ZenMods.mjs:416-418`, Q2021).
///
/// Original observation: `return PathUtils.join(PathUtils.profileDir,
/// "chrome", "zen-themes");` — the root directory that holds every
/// installed mod's folder. `PathUtils` is host state (XPCOM module):
/// the profile directory and the three-component join itself are
/// injected — the same seam shape as `style_sheet_path` above, whose
/// sibling getter (`:52-54`) joins `"chrome"`, `"zen-themes.css"`;
/// the third component here is `"zen-themes"` without the `.css`
/// suffix (10 characters, pinned — observable through the seam's
/// received triple). The unit pins the component order (profile
/// directory first, then the literal `"chrome"` subdirectory, then
/// `"zen-themes"`) and passes the join result through. The getter
/// body touches no `this` member, so there is no receiver. Measured
/// consumers: `:65` (the private stylesheet reader's existence
/// check), `:425` (`getModFolder` — already ported as
/// `get_mod_folder`, which joins the host-supplied `mods_root_path`
/// struct field; the getter's computed value is what the host
/// injects there), `:459` (`getModPreferences` three-component join
/// with `"preferences.json"`) and `:638` (`installMod` mod-folder
/// join). Coexistence note: the carrier struct field
/// `mods_root_path: PathBuf` (`lib.rs:12`) and this free function
/// live in different namespaces (field access vs module-level fn),
/// no collision — the same pattern B053 verified for `update_pref`.
#[must_use]
pub fn mods_root_path(profile_dir: &str, join: impl FnOnce(&str, &str, &str) -> String) -> String {
    join(profile_dir, "chrome", "zen-themes")
}

/// Clean-room port of the `modsDataFile` getter
/// (`nsZenMods`, `ZenMods.mjs:420-422`, Q2022).
///
/// Original observation: `return PathUtils.join(PathUtils.profileDir,
/// "zen-themes.json");` — the JSON data file that indexes all
/// installed mods. `PathUtils` is host state (XPCOM module): the
/// profile directory and the two-component join are injected (the
/// two-component join shape — precedents: `get_stylesheet_path_for_mod`
/// above, `legacy_file_path` Q1018 at `zen/kbs/shortcuts.rs:79` and
/// `store_path` at `zen/live_folders/lib.rs:160`). The unit pins the
/// second component verbatim (`"zen-themes.json"`, 15 characters —
/// observable through the seam's received pair) and passes the join
/// result through. The getter body touches no `this` member, so
/// there is no receiver. Measured consumers: `:429`/`:430`
/// (`getMods` existence check and initial `{}` write), `:438`
/// (`readJSON`), `:445` (fallback `{}` write) and `:591`/`:606`/
/// `:617`/`:625` (`writeJSON` of the updated mod map — all host
/// side at the seam). Coexistence note: the carrier struct field
/// `mods_data_file: PathBuf` (`lib.rs:11`) and this free function
/// live in different namespaces, no collision — the same pattern
/// B053 verified for `update_pref`.
#[must_use]
pub fn mods_data_file(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, "zen-themes.json")
}

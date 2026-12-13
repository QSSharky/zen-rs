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

/// Clean-room port of the private `styleSheetPath` getter (`nsZenMods`, `ZenMods.mjs:52-54`, Q2002)
/// details: archive/FUNCTIONS_modules_B052.md.
#[must_use]
pub fn style_sheet_path(
    profile_dir: &str,
    join: impl FnOnce(&str, &str, &str) -> String,
) -> String {
    join(profile_dir, "chrome", "zen-themes.css")
}

/// Clean-room port of the `updatePref` getter (`nsZenMods`, `ZenMods.mjs:412-414`, Q2020)
/// details: archive/FUNCTIONS_modules_B053.md.
#[must_use]
pub fn update_pref() -> &'static str {
    "zen.mods.updated-value-observer"
}

/// Clean-room port of the private method `handleDisableMods` (`nsZenMods`, `ZenMods.mjs:56-58`, Q2003)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn handle_disable_mods(rebuild_mods_stylesheet: impl FnOnce()) {
    rebuild_mods_stylesheet()
}

/// Clean-room port of the private method `getStylesheetPathForMod` (`nsZenMods`, `ZenMods.mjs:60-62`, Q2004)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn get_stylesheet_path_for_mod(
    mod_folder: &str,
    join: impl FnOnce(&str, &str) -> String,
) -> String {
    join(mod_folder, "chrome.css")
}

/// Clean-room port of the `modsRootPath` getter (`nsZenMods`, `ZenMods.mjs:416-418`, Q2021)
/// details: archive/FUNCTIONS_modules_B054.md.
#[must_use]
pub fn mods_root_path(profile_dir: &str, join: impl FnOnce(&str, &str, &str) -> String) -> String {
    join(profile_dir, "chrome", "zen-themes")
}

/// Clean-room port of the `modsDataFile` getter (`nsZenMods`, `ZenMods.mjs:420-422`, Q2022)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn mods_data_file(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, "zen-themes.json")
}

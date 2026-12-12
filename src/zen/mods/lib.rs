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

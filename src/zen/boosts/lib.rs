// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZenBoost {
    pub color_enabled: bool,
    pub auto_theme: bool,
    pub smart_invert: bool,
    pub hue_deg: f32,
    pub saturation: f32,
    pub brightness: f32,
    pub contrast: f32,
    pub complementary_rotation: f32,
    pub style_sheet: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ZenBoostStyle {
    pub font_family: String,
    pub text_transform: String,
    pub zap_selectors: Vec<String>,
    pub focus_selectors: Vec<String>,
    pub custom_css: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Boost {
    pub id: String,
    pub name: String,
    pub data: ZenBoost,
    pub style: ZenBoostStyle,
}

pub struct ZenBoostsManager {
    // Mocked or actual state
}

impl ZenBoostsManager {
    pub fn new() -> Self {
        Self {}
    }

    pub fn is_safe_shared_selector(&self, selector: &str) -> bool {
        selector.trim().len() > 0 && !selector.contains('{') && !selector.contains('}')
    }

    pub fn export_boost(&self, _parent_window: &str, boost_data: &Boost) -> Result<String, String> {
        // Mocked
        Ok("path/to/file.json".to_string())
    }

    pub fn import_boost(&self, _parent_window: &str) -> Result<Option<Boost>, String> {
        // Mocked
        Ok(None)
    }

    pub fn make_boost_active_for_domain(&self, _domain: &str, _boost_id: &str) {
        // Mocked
    }

    pub fn read_boost_data(boost_data: &serde_json::Value) -> Result<ZenBoost, String> {
        let boost: ZenBoost =
            serde_json::from_value(boost_data.clone()).map_err(|e| e.to_string())?;
        Ok(boost)
    }
}

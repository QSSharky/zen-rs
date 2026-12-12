// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenSettings {
    pub window_url: String,
    pub window_type: String,
}

impl ZenSettings {
    pub fn new() -> Self {
        Self {
            window_url: "chrome://browser/content/zen-components/windows/zen-settings-window.xhtml"
                .to_string(),
            window_type: "Zen:Settings".to_string(),
        }
    }

    pub fn open(&self, pane: Option<String>) -> String {
        // Mocked
        "window_id".to_string()
    }

    pub async fn search_firefox_settings(&self, _query: &str) {
        // Mocked
    }
}

pub struct ZenSettingsWindow {
    pub sections: std::collections::HashMap<String, Box<dyn ZenSettingsSection>>,
    pub filter: ZenSettingsFilter,
}

impl ZenSettingsWindow {
    pub fn new() -> Self {
        // Mocked
        Self {
            sections: std::collections::HashMap::new(),
            filter: ZenSettingsFilter::new(),
        }
    }

    pub fn show_pane(&self, _pane: &str) {
        // Mocked
    }

    pub fn destroy(&self) {
        // Mocked
    }
}

pub trait ZenSettingsSection {
    fn on_pane_shown(&self, _pane: &str) {}
    fn actions(&self) -> std::collections::HashMap<String, fn()>;
}

pub struct ZenSettingsFilter;

impl ZenSettingsFilter {
    pub fn new() -> Self {
        Self {}
    }

    pub fn clear(&self) {}
    pub fn focus(&self) {}
}

const SETTINGS_WINDOW_URL: &str =
    "chrome://browser/content/zen-components/windows/zen-settings-window.xhtml";

/// Clean-room port of the `windowURL` getter
/// (`ZenSettings.sys.mjs:16-18`, Q2165).
///
/// Original observation:
/// ```js
/// get windowURL() {
///     return SETTINGS_WINDOW_URL;
/// }
/// ```
/// No JSDoc. The getter returns the module-level constant
/// `SETTINGS_WINDOW_URL` (`:11-12`) verbatim — the settings window
/// URL. The constant is ported as a private `const` (module-private
/// in the original, not exported). Measured consumers (2 occurrence
/// lines): the getter definition itself (`:16`) and the test
/// `src/zen/tests/settings/head.js:38` (`win.location.href ==
/// ZenSettings.windowURL`); the constant itself is also used
/// directly at `:76` (the openPreferences flow, host side).
/// Siblings (observed only, not ported): the `windowType` getter
/// (Q2166, returns `SETTINGS_WINDOW_TYPE`) and the `window` getter
/// (`:26-32`, enumerates open settings windows). The initial-import
/// mock struct field `ZenSettings.window_url` carries the same
/// literal — coexistence recorded, not unified. No DOM, no FFI, no
/// unsafe, no panic. Queue note: canonical name `windowURL` covers
/// 1 original position (Q2165).
#[must_use]
pub fn window_url() -> &'static str {
    SETTINGS_WINDOW_URL
}

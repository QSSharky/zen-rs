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

/// Clean-room port of the `windowURL` getter (`ZenSettings.sys.mjs:16-18`, Q2165)
/// details: archive/FUNCTIONS_modules_B058.md.
#[must_use]
pub fn window_url() -> &'static str {
    SETTINGS_WINDOW_URL
}

const SETTINGS_WINDOW_TYPE: &str = "Zen:Settings";

/// Clean-room port of the `windowType` getter (`ZenSettings.sys.mjs:20-22`, Q2166)
/// details: archive/FUNCTIONS_modules_B058.md.
#[must_use]
pub fn window_type() -> &'static str {
    SETTINGS_WINDOW_TYPE
}

/// Clean-room port of the `isToggle` getter (`ZenSettingsWindow.mjs:38-40`, Q2171)
/// details: archive/FUNCTIONS_modules_B058.md.
#[must_use]
pub fn is_toggle(element_local_name: &str) -> bool {
    element_local_name == "moz-toggle"
}

/// ECMAScript `\s` membership, spec-level (engine-independent):
/// the WhiteSpace and LineTerminator productions of ECMA-262.
/// Measured witness set (node v24.22.1, independent reference):
/// U+0085 (NEL) and U+200B (ZWSP) are NOT whitespace for `\s`
/// (Rust `char::is_whitespace` diverges on U+0085 — recorded, not
/// followed); U+FEFF (ZWNBSP) IS whitespace (Rust diverges the
/// other way — recorded). The set: TAB, LF, VT, FF, CR, SP, NBSP,
/// U+1680, U+2000-U+200A, U+2028, U+2029, U+202F, U+205F,
/// U+3000, U+FEFF.
fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n'
            | '\u{000B}'
            | '\u{000C}'
            | '\r'
            | ' '
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            | '\u{2001}'
            | '\u{2002}'
            | '\u{2003}'
            | '\u{2004}'
            | '\u{2005}'
            | '\u{2006}'
            | '\u{2007}'
            | '\u{2008}'
            | '\u{2009}'
            | '\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

/// Clean-room port of the private `words` getter (`ZenSettingsFilter.mjs:52-54`, Q2212)
/// details: archive/FUNCTIONS_modules_B058.md.
#[must_use]
pub fn words(input_value: &str, lower: impl FnOnce(&str) -> String) -> Vec<String> {
    lower(input_value)
        .split(|c: char| is_js_whitespace(c))
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// Clean-room port of the module-level `matches(text, words)` function (`ZenSettingsFilter.mjs:154-156`, Q2219)
/// details: archive/FUNCTIONS_modules_B058.md.
#[must_use]
pub fn matches(text: &str, words: &[&str]) -> bool {
    words.iter().all(|word| text.contains(*word))
}

/// Clean-room port of the local closure `setDisabled` (`ZenSettingsGeneral.mjs:346-348`, Q2238)
/// details: archive/FINDINGS_batches_B058.md.
pub fn set_disabled(disabled: bool, set_list_disabled: impl FnOnce(bool)) {
    set_list_disabled(disabled);
}

/// Clean-room port of the private `shortcutsWindow` getter (`ZenSettingsShortcuts.mjs:179-181`, Q2264)
/// details: archive/FINDINGS_batches_B058.md.
#[must_use]
pub fn shortcuts_window<W>(get_top_window: impl FnOnce() -> Option<W>) -> Option<W> {
    get_top_window()
}

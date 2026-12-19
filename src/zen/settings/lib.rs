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

// --- B364: Q2221 isHiddenWithin (ZenSettingsFilter.mjs:165) ---

/// Clean-room port: the module-level hidden-walk predicate
/// (`isHiddenWithin(element, ancestor)`,
/// `src/zen/settings/sections/ZenSettingsFilter.mjs:165-171`,
/// Q2221 — size 8): the JS loop walks the parentNode chain
/// from element toward ancestor (:166) — the guard
/// `node && node != ancestor` tests the ancestor BEFORE the
/// body, so the ancestor's OWN hidden is NEVER checked; a
/// hidden node answers true (:167); the walk ending at null
/// (or the chain end) answers false (:170). The host seam
/// extracts the chain as (hidden, is_ancestor) pairs in visit
/// order — the ancestor INCLUDED as the final pair when
/// reached (the DOM walk is host-side; the decision logic —
/// guard order, hidden check, stop — is the port's). QUIRKS:
/// element == ancestor -> false (the guard fires first —
/// probe H4); the empty chain -> false (probe H5); the `!=`
/// on DOM nodes is reference identity (the host seam).
/// Probe b364_probe.js 21/21 (pins H1-H9).
#[must_use]
pub fn is_hidden_within(chain: &[(bool, bool)]) -> bool {
    // JS :166 — for (let node = element; node && node != ancestor;
    // node = node.parentNode): the guard runs BEFORE the body.
    for &(hidden, is_ancestor) in chain {
        // JS :166 — the ancestor guard stops the walk BEFORE the
        // body: the ancestor's own hidden is never read (probe
        // H3/H4/H7).
        if is_ancestor {
            return false;
        }
        // JS :167 — if (node.hidden) { return true; }
        if hidden {
            return true;
        }
    }
    // JS :170 — return false; (the walk reached null / the chain end).
    false
}

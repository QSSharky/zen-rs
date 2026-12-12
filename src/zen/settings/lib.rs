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

const SETTINGS_WINDOW_TYPE: &str = "Zen:Settings";

/// Clean-room port of the `windowType` getter
/// (`ZenSettings.sys.mjs:20-22`, Q2166).
///
/// Original observation:
/// ```js
/// get windowType() {
///     return SETTINGS_WINDOW_TYPE;
/// }
/// ```
/// No JSDoc. The getter returns the module-level constant
/// `SETTINGS_WINDOW_TYPE` (`:13`) verbatim — the window type token
/// used with `Services.wm.getEnumerator`. The constant is ported as
/// a private `const` (module-private in the original, not exported).
/// Measured consumers (3 occurrence lines):
/// `src/zen/tests/settings/browser_settings_window.js:11`
/// (argument) and `src/zen/tests/settings/head.js:18`/`:27`
/// (`getEnumerator(ZenSettings.windowType)`); the constant itself
/// is used directly at `:26` (the `window` getter, host side).
/// Siblings (observed only, not ported): the `windowURL` getter
/// (Q2165, ported in B057 — distinct literal, 73 chars) and the
/// `window` getter (`:26-32`, enumerates open settings windows).
/// The initial-import mock struct field `ZenSettings.window_type`
/// carries the same literal — coexistence recorded, not unified.
/// No DOM, no FFI, no unsafe, no panic. Queue note: canonical name
/// `windowType` covers 1 original position (Q2166).
#[must_use]
pub fn window_type() -> &'static str {
    SETTINGS_WINDOW_TYPE
}

/// Clean-room port of the `isToggle` getter
/// (`ZenSettingsWindow.mjs:38-40`, Q2171).
///
/// Original observation:
/// ```js
/// get isToggle() {
///     return this.element.localName == "moz-toggle";
/// }
/// ```
/// No JSDoc. Class `ZenSettingsPref` (constructor `:32-36` stores
/// `element`, `name`, `type`): the getter compares the element's
/// `localName` against the literal "moz-toggle" (10 chars). The DOM
/// read is host-side — the localName value is injected as the seam
/// parameter (no DOM fabricated). JS `==` between two strings is
/// byte equality; "moz-toggle" is ASCII, so Rust `==` on `&str` is
/// exact. A null `element` would throw in the original (no guard) —
/// host-side, recorded, not fabricated. Measured consumers (3
/// occurrence lines including the definition): `:81`/`:95`
/// (`if (!this.isToggle)` branches) and `:280`
/// (`pref.isToggle ? "toggle" : "command"` listener choice).
/// Siblings of the class (observed only, not ported): the `value`
/// getter (`:42-52`, Services.prefs switch), the `value` setter
/// (`:54-70`), `render` (`:72`), `commit` (`:93`). The class-member
/// form is a visibility detail of the original class; the carrier
/// exposes the module-level function (B055 precedent). No DOM, no
/// FFI, no unsafe, no panic. Queue note: canonical name `isToggle`
/// covers 1 original position (Q2171).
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

/// Clean-room port of the private `words` getter
/// (`ZenSettingsFilter.mjs:52-54`, Q2212).
///
/// Original observation:
/// ```js
/// get #words() {
///     return this.#input.value.toLowerCase().split(/\s+/).filter(Boolean);
/// }
/// ```
/// No JSDoc. Class `ZenSettingsFilter`: `#input` is
/// `document.getElementById("zen-settings-filter")` (`:16`, DOM,
/// host-side). The chain has three steps: the DOM value read
/// (injected as the `input_value` parameter), the engine
/// `toLowerCase()` (injected as the `lower` closure — engine
/// semantics, NOT fabricated: node/V8 evidence shows contextual
/// final-sigma mapping ("ΑΣ" becomes alpha+final-sigma; word-final
/// small sigma becomes final sigma) while Rust `to_lowercase` does
/// simple per-char mapping; the original runs on Firefox/
/// SpiderMonkey, whose `toLowerCase` was not probe-able locally,
/// so the step stays host-side), and the spec-level
/// `split(/\s+/)` + `filter(Boolean)` (ported exactly: maximal
/// whitespace runs separate tokens; leading, trailing and
/// run-boundary empty strings are dropped by the filter — Rust
/// reproduces this with a per-char split plus a non-empty filter,
/// the same token sequence). Measured consumers: `#onInput`
/// (`:67-68`, `const words = this.#words; if (!words.length)`) and
/// `#filter` (`:87`, `:96-132`, token matching against pane
/// labels). No DOM, no FFI, no unsafe, no panic. Queue note:
/// canonical name `words` covers 1 original position (Q2212).
#[must_use]
pub fn words(input_value: &str, lower: impl FnOnce(&str) -> String) -> Vec<String> {
    lower(input_value)
        .split(|c: char| is_js_whitespace(c))
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

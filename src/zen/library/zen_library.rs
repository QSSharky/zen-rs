// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

use std::collections::HashMap;
use std::collections::HashSet;

pub struct ZenLibrary {
    pub id: String,
    pub active_tab: String,
    pub hidden_tabs: HashSet<String>,
    pub customizing: bool,
    pub mounted_sections: Vec<String>,
    pub zen_library_sections: HashMap<String, Box<dyn ZenLibrarySection>>,
    /// `#progress` (number, init `0` — `ZenLibrary.mjs:70`); read by `get openProgress()` (Q1048).
    pub progress: f64,
    /// `#originalButtonsNextSibling` (init `null` — `:64`; set `:414`; reset `:450`); presence is
    /// the whole observable of `get #hasAdoptedButtons()` (Q1050).
    pub original_buttons_next_sibling: Option<AdoptedButtons>,
}

/// Observed shape of `#originalButtonsNextSibling` (set `ZenLibrary.mjs:414-418`):
/// `{ isNext: realButtons.nextSibling, sibling: nextSibling || previousSibling,
/// clone: cloneNode(true) }`. `isNext`/`sibling` are DOM nodes or `null` (hence `Option`);
/// `clone` is always a node. Opaque host node handles (seam convention, identity only) — no
/// member is read by `has_adopted_buttons`; the adopt/restore consumers (`:407`/`:437`) are
/// absent from the queue (`#`-prefixed-line blanking quirk — FINDINGS B021 notes).
pub struct AdoptedButtons {
    pub is_next: Option<u64>,
    pub sibling: Option<u64>,
    pub clone: u64,
}

/// Clean-room port: Observed scalar members of the `motion.animate` config literal (`ZenLibrary.mjs:606-609`): `type: "spring"`, `stiffness: 720`, `damping: 47`, `mass: 1.2`. The values are pinned by the (Q1056)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub struct SpringConfig {
    pub kind: &'static str,
    pub stiffness: f64,
    pub damping: f64,
    pub mass: f64,
}

/// Opaque host spring-controls handle — the result of the external `gZenUIManager.motion.animate`
/// call (`ZenLibrary.mjs:604`), stored into `#springControls` (init `null` — `:60`). Observed
/// member: `stop()` (`:569`/`:687`/`:935`); falsy-checked at `:554`/`:800`. `handle` is an
/// identity stand-in (seam convention); nothing here dereferences a host object.
pub struct SpringControls {
    pub handle: u64,
}

pub trait ZenLibrarySection {
    fn id(&self) -> String;
    fn label(&self) -> String;
    fn tab_label(&self) -> Option<String>;
    fn render(&self, library: &ZenLibrary) -> String;
}

impl ZenLibrary {
    pub fn new() -> Self {
        Self {
            id: "zen-library".to_string(),
            active_tab: String::new(),
            hidden_tabs: HashSet::new(),
            customizing: false,
            mounted_sections: Vec::new(),
            zen_library_sections: HashMap::new(),
            progress: 0.0,
            original_buttons_next_sibling: None,
        }
    }

    pub fn tell_section(&self, _hook: &str) {
        // Implementation of tellSection
    }

    pub fn render(&self) -> String {
        // Implementation of render
        String::new()
    }

    pub fn toggle_tab_hidden(&mut self, section_id: &str) {
        if self.hidden_tabs.contains(section_id) {
            self.hidden_tabs.remove(section_id);
        } else {
            self.hidden_tabs.insert(section_id.to_string());
        }
    }
}

/// Clean-room `get activeSection()` (Q1047). Original `ZenLibrary.mjs:229-231`: `return this.zenLibrarySections[this.activeTab];` — a plain
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn active_section(library: &ZenLibrary) -> Option<&dyn ZenLibrarySection> {
    library
        .zen_library_sections
        .get(library.active_tab.as_str())
        .map(|section| &**section)
}

/// Clean-room `get activeTab()` without `this`. Original `ZenLibrary.mjs` `_activeTab`; no `Services.prefs`/`_mounted`; `set activeTab` not included
/// details: FUNCTIONS.md (active_tab).
#[must_use]
pub fn active_tab(library: &ZenLibrary) -> &str {
    library.active_tab.as_str()
}

/// Clean-room `static get libraryProgress()` (Q1040). Original `ZenLibrary.mjs:191-193`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn library_progress(
    instance: Option<&ZenLibrary>,
    open_progress_of: impl FnOnce(&ZenLibrary) -> f64,
) -> Option<f64> {
    instance.map(open_progress_of)
}

/// Clean-room `static get libraryOnRight()` (Q1041). Original `ZenLibrary.mjs:195-197`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn library_on_right(
    instance: Option<&ZenLibrary>,
    on_right_of: impl FnOnce(&ZenLibrary) -> bool,
) -> Option<bool> {
    instance.map(on_right_of)
}

/// Clean-room `get openProgress()` (Q1048). Original `ZenLibrary.mjs:233-235`: `return this.progress;` — a plain private field read
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn open_progress(library: &ZenLibrary) -> f64 {
    library.progress
}

/// Clean-room `get hasAdoptedButtons()` (Q1050). Original `ZenLibrary.mjs:300-302`: `return this.originalButtonsNextSibling !== null;`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn has_adopted_buttons(library: &ZenLibrary) -> bool {
    library.original_buttons_next_sibling.is_some()
}

/// Clean-room `createRenderRoot()` (Q1067). Original `ZenLibrary.mjs:845-847`: `return this;` — the MozLitElement render root is the host
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn create_render_root(library: &ZenLibrary) -> &ZenLibrary {
    library
}

/// Clean-room `gZenUIManager.motion.animate` call boundary. Original `ZenLibrary.mjs:604-622` (inside `static animateProgress` — Q1362, :547; queue row Q1364 "animate" :604 is a call-site artifact — FINDINGS «Пред-B143: расследование animate»)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn animate(
    from: f64,
    to: f64,
    config: SpringConfig,
    run: impl FnOnce(f64, f64, SpringConfig) -> SpringControls,
) -> SpringControls {
    run(from, to, config)
}

// --- B188: the ZenLibrary static open-state getter pair (Q1336+Q1337
//     — ZenLibrary.mjs; the static-getter cluster — the siblings
//     libraryProgress (Q1338) / libraryOnRight (Q1339) are ported
//     above; the FAMILY TEMPLATE: instance Option + field-reader
//     seam + `instance.map` — the JS optional chaining IS the map).

/// Clean-room port: `static get isLibraryOpen()`
/// (Q1336 — `src/zen/library/ZenLibrary.mjs:181-184`, size 4):
/// the open-state reader — the getInstance hop is host-side
/// (the singleton + `??=` querySelector — plumbing; the
/// instance arrives as `Option<&ZenLibrary>` data — the
/// sibling template); `lib?.#isOpen` — the `?.` chain
/// PROPAGATES the absence: a null instance yields UNDEFINED
/// (`None`) — NOT `Some(false)` (the field value is never
/// invented for an absent instance — probe IO2/AS1); the
/// `#isOpen` field is the BOOL domain (init `false` — `:71`;
/// assignments `true`/`false` — `:575`/`:577`; `=== (target
/// === 1)` strict-bool comparison — `:553`), read through the
/// field-reader seam (the struct carries no is_open field —
/// the early-batch struct is KEPT UNTOUCHED; the sibling
/// `library_on_right` seam precedent); the `static get` →
/// free function (the migration_version precedent). Probe
/// b188_probe.js IO1-IO3/AS1, P-L, P-T2.
#[must_use]
pub fn is_library_open(
    instance: Option<&ZenLibrary>,
    is_open_of: impl FnOnce(&ZenLibrary) -> bool,
) -> Option<bool> {
    // JS: const lib = this.getInstance();
    //     return lib?.#isOpen;
    instance.map(is_open_of)
}

/// Clean-room port: `static get isLibrarySlightlyOpen()`
/// (Q1337 — `src/zen/library/ZenLibrary.mjs:186-189`, size 4):
/// the HOMOGENEOUS pair member — the SAME getInstance hop +
/// field read, but the answer is the COMPARISON RESULT
/// (`lib?.openProgress > 0.001`): a null instance yields
/// UNDEFINED which the `>` comparison COERCES to `false`
/// (the undefined-vs-number comparison is false — NaN-class;
/// probe SO3/AS1 — THE asymmetry with `is_library_open`:
/// absent → None there, false here); the threshold `0.001`
/// is STRICT `>` (exactly 0.001 → FALSE — probe P-T2); the
/// openProgress domain is f64 (`#progress` init `0` — `:70`;
/// NaN → false via the comparison); the field-reader seam
/// mirrors the sibling template. Probe b188_probe.js
/// SO1-SO4/AS1, P-L, P-T2.
#[must_use]
pub fn is_library_slightly_open(
    instance: Option<&ZenLibrary>,
    open_progress_of: impl FnOnce(&ZenLibrary) -> f64,
) -> bool {
    // JS: const lib = this.getInstance();
    //     return lib?.openProgress > 0.001;
    instance.map(open_progress_of).is_some_and(|p| p > 0.001)
}

/// Clean-room port: the hidden-tabs set getter (`get #hiddenTabs()`,
/// `src/zen/library/ZenLibrary.mjs:126-134`, Q1332 — size 9):
/// `new Set(Services.prefs.getStringPref(HIDDEN_TABS_PREF, "").split(",")
/// .map(id => id.trim()).filter(Boolean))` — the PREF-NAME literal
/// `zen.library.hidden-tabs` and the `""` default VERBATIM in the
/// port (the B115/B118 precedent; the const `HIDDEN_TABS_PREF` —
/// `:38`); the pipeline: comma-split → per-part trim → falsy-filter
/// (the empty string after trim is the only falsy one) → `new Set`
/// (UNIQUE values, INSERTION order — the first occurrence wins,
/// probe P1). The leading-`#` convention is DROPPED (B171).
pub fn hidden_tabs(get_string_pref: impl FnOnce(&str, &str) -> String) -> Vec<String> {
    // JS: Services.prefs.getStringPref(HIDDEN_TABS_PREF, "")
    let raw = get_string_pref("zen.library.hidden-tabs", "");
    // JS: .split(",").map(id => id.trim()).filter(Boolean)
    // then: new Set(...) — unique values in insertion order.
    let mut out: Vec<String> = Vec::new();
    for part in raw.split(',') {
        // JS: .map(id => id.trim()) — the JS trim (whitespace).
        let trimmed = part.trim();
        // JS: .filter(Boolean) — the empty string is the only falsy.
        if trimmed.is_empty() {
            continue;
        }
        // JS: new Set(...) — the duplicate insertion is a no-op.
        if !out.contains(&trimmed.to_string()) {
            out.push(trimmed.to_string());
        }
    }
    out
}

/// Clean-room port: the rail-sections getter (`get #railSections()`,
/// `src/zen/library/ZenLibrary.mjs:137-142`, Q1333 — size 6):
/// `const hidden = this.#hiddenTabs; return
/// Object.values(this.zenLibrarySections).filter(Section =>
/// this.customizing || !hidden.has(Section.id))` — the Q1332 getter
/// result is computed FIRST (host-wired into the `hidden_contains`
/// seam); `Object.values` yields the slice (the B195
/// first_synced_window yielded-slice precedent); the filter predicate
/// `customizing || !hidden.has(id)` SHORT-CIRCUITS in order —
/// `customizing` true means `hidden.has` NEVER runs (probe P2
/// witness: the call-counter stays 0). Order preserved (filter).
pub fn rail_sections<T>(
    sections: &[T],
    customizing: bool,
    mut get_section_id: impl FnMut(&T) -> &str,
    mut hidden_contains: impl FnMut(&str) -> bool,
) -> Vec<&T> {
    // JS: const hidden = this.#hiddenTabs; — computed BEFORE the
    // filter; the host wires the Q1332 result into hidden_contains.
    // JS: return Object.values(this.zenLibrarySections).filter(...)
    let mut out: Vec<&T> = Vec::new();
    for section in sections {
        // JS: Section => this.customizing || !hidden.has(Section.id)
        // the || short-circuits: customizing true → the hidden leg
        // NEVER runs.
        if customizing || !hidden_contains(get_section_id(section)) {
            out.push(section);
        }
    }
    out
}

/// Clean-room port: the customizing toggle (`#toggleCustomizing()`,
/// `src/zen/library/ZenLibrary.mjs:144-150`, Q1334 — size 7):
/// `this.customizing = !this.customizing; this.toggleAttribute(
/// "customizing", this.customizing); if (this.#customizeButton) {
/// this.#customizeButton.toggleAttribute("checked", this.customizing);
/// }` — the FLIP happens FIRST (probe P3 order witness), then the
/// element `toggleAttribute` with the VERBATIM `"customizing"`
/// literal, then the OPTIONAL button leg (None = null — the seam
/// NEVER runs) with the VERBATIM `"checked"` literal; both toggles
/// see the NEW value. The `#customizeButton` handle is host-resolved.
pub fn toggle_customizing(
    customizing: &mut bool,
    toggle_attribute: impl FnOnce(&str, bool),
    customize_button: Option<u64>,
    customize_button_toggle_attribute: impl FnOnce(u64, &str, bool),
) {
    // JS: this.customizing = !this.customizing; — the flip FIRST.
    *customizing = !*customizing;
    // JS: this.toggleAttribute("customizing", this.customizing);
    toggle_attribute("customizing", *customizing);
    // JS: if (this.#customizeButton) { ... } — the optional leg.
    if let Some(button) = customize_button {
        // JS: this.#customizeButton.toggleAttribute("checked",
        //     this.customizing);
        customize_button_toggle_attribute(button, "checked", *customizing);
    }
}

/// Clean-room port: the isHidden setter (`set isHidden(value)`,
/// `src/zen/library/ZenLibrary.mjs:210-213`, Q1342 — size 4):
/// `this.requestUpdate(); this.hidden = value;` — the
/// `requestUpdate()` seam runs FIRST (probe P4 order witness), then
/// the `hidden` field takes the value (the JS property is
/// SETTER-ONLY — no getter pair exists in the original; the writes
/// `this.isHidden = false` (`:884`) / `= true` (`:948`) are the
/// consumers). The leading convention: the canonical name follows
/// the queue row Q1342 (`isHidden`).
pub fn is_hidden(hidden: &mut bool, request_update: impl FnOnce(), value: bool) {
    // JS: this.requestUpdate(); — FIRST.
    request_update();
    // JS: this.hidden = value;
    *hidden = value;
}

/// Clean-room port: the compact-mode getter (`get #isCompactMode()`,
/// `src/zen/library/ZenLibrary.mjs:308-315`, Q1350 — size 7):
/// `window.gZenCompactModeManager.preference &&
/// (Services.prefs.getBoolPref("zen.view.compact.hide-tabbar") ||
/// Services.prefs.getBoolPref("zen.view.use-single-toolbar"))` —
/// the ambient manager read is the host-side bool input; the &&
/// SHORT-CIRCUITS (preference false → the prefs NEVER read — probe
/// P5 witness) and the || SHORT-CIRCUITS (hide-tabbar true →
/// single-toolbar NEVER read — probe P5 witness); BOTH pref-name
/// literals VERBATIM in the port (the B115/B118 precedent).
pub fn is_compact_mode(
    manager_preference: bool,
    mut get_bool_pref: impl FnMut(&str) -> bool,
) -> bool {
    // JS: window.gZenCompactModeManager.preference &&
    //     (Services.prefs.getBoolPref("zen.view.compact.hide-tabbar") ||
    //      Services.prefs.getBoolPref("zen.view.use-single-toolbar"))
    manager_preference
        && (get_bool_pref("zen.view.compact.hide-tabbar")
            || get_bool_pref("zen.view.use-single-toolbar"))
}

/// Clean-room port: the covers-window-buttons getter
/// (`get #coversWindowButtons()`,
/// `src/zen/library/ZenLibrary.mjs:319-326`, Q1351 — size 6):
/// `if (!gZenVerticalTabsManager.isWindowsStyledButtons) { return
/// !this.#libraryOnRight; } return this.#libraryOnRight &&
/// !this.#isCompactMode;` — the BRANCH on the ambient
/// `isWindowsStyledButtons` read (host-side bool); the first branch
/// returns the negated `#libraryOnRight` (the Q1349 getter — an
/// ambient field read, host-resolved input); the second leg's &&
/// SHORT-CIRCUITS (library_on_right false → the Q1350 getter seam
/// NEVER runs — probe P6 witness).
pub fn covers_window_buttons(
    is_windows_styled_buttons: bool,
    library_on_right: bool,
    is_compact_mode: impl FnOnce() -> bool,
) -> bool {
    // JS: if (!gZenVerticalTabsManager.isWindowsStyledButtons) {
    //       return !this.#libraryOnRight;
    //     }
    if !is_windows_styled_buttons {
        return !library_on_right;
    }
    // JS: return this.#libraryOnRight && !this.#isCompactMode;
    // the && short-circuits: library_on_right false → the Q1350
    // getter seam NEVER runs.
    library_on_right && !is_compact_mode()
}

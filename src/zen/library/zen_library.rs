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

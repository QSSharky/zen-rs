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

/// Observed scalar members of the `motion.animate` config literal (`ZenLibrary.mjs:606-609`):
/// `type: "spring"`, `stiffness: 720`, `damping: 47`, `mass: 1.2`. The values are pinned by the
/// future `animateProgress` unit (Q1056) — this carrier records the shape. The callback members
/// `onUpdate`/`onComplete` stay on the caller's seam side (closures captured there).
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

/// Clean-room `get activeSection()` (Q1047).
///
/// Original `ZenLibrary.mjs:229-231`: `return this.zenLibrarySections[this.activeTab];` — a plain
/// key lookup; a missing key folds `undefined` -> `None` (the constructor pins the key at `:117`,
/// but the getter must not assume it). Zero consumers observed in `src/` (recorded). The
/// non-generic signature keeps the audit's `RS_FUNC_RE` visible — the scaffold's generic
/// `active_section<'a, T>` was invisible to the canonical-name match (generic-blindness
/// workaround, B004/B007 precedent; TODO.md:191 was already `[DONE]` while Q1047 stayed
/// `[NOT STARTED]`).
#[must_use]
pub fn active_section(library: &ZenLibrary) -> Option<&dyn ZenLibrarySection> {
    library
        .zen_library_sections
        .get(library.active_tab.as_str())
        .map(|section| &**section)
}

/// Clean-room `get activeTab()` without `this`.
///
/// Original `ZenLibrary.mjs` `_activeTab`; no `Services.prefs`/`_mounted`; `set activeTab` not included.
#[must_use]
pub fn active_tab(library: &ZenLibrary) -> &str {
    library.active_tab.as_str()
}

/// Clean-room `static get libraryProgress()` (Q1040).
///
/// Original `ZenLibrary.mjs:191-193`:
/// `return this.getInstance()?.openProgress;`
///
/// `getInstance()` (static, `:52-55`: `this.instance ??= document.
/// querySelector("zen-library")`) is folded host-side into the
/// `Option<&ZenLibrary>` parameter; the `?.` short-circuit is observable:
/// the `open_progress_of` seam fires only for `Some`. The `openProgress`
/// getter (Q1048, own position, `:233-235`) reads the `#progress` field
/// (number; init `0` at `:70`); `f64` is the exact JS number fold. Tests
/// consume `Library.libraryProgress === 1 / === 0` (number comparisons).
#[must_use]
pub fn library_progress(
    instance: Option<&ZenLibrary>,
    open_progress_of: impl FnOnce(&ZenLibrary) -> f64,
) -> Option<f64> {
    instance.map(open_progress_of)
}

/// Clean-room `static get libraryOnRight()` (Q1041).
///
/// Original `ZenLibrary.mjs:195-197`:
/// `return this.getInstance()?.#libraryOnRight;`
///
/// The private `#libraryOnRight` getter (Q1051, own position, `:304-306`)
/// reads host state `gZenVerticalTabsManager._prefsRightSide` (lazy pref
/// getter for `zen.tabs.vertical.right-side`, default `false` — observed
/// `ZenVerticalTabsManager.mjs:264-270`); it stays behind the `on_right_of`
/// seam. The `?.` short-circuit is observable: the seam fires only for
/// `Some`. The same canonical name covers queue positions Q1041 (this
/// static getter) and Q1051 (the private instance getter, name-matched —
/// equivalence unverified there); instance consumers `:247/:254/:273` read
/// the private getter directly.
#[must_use]
pub fn library_on_right(
    instance: Option<&ZenLibrary>,
    on_right_of: impl FnOnce(&ZenLibrary) -> bool,
) -> Option<bool> {
    instance.map(on_right_of)
}

/// Clean-room `get openProgress()` (Q1048).
///
/// Original `ZenLibrary.mjs:233-235`: `return this.#progress;` — a plain private field read;
/// `#progress` is a number, init `0` (`:70`); the carrier field `progress` is that member. The
/// setter (Q1049, `:237`, size 62, medium — window-button-stealing logic) shares the canonical
/// name `open_progress`: name-matched via the canonical name, equivalence unverified there
/// (multi-position rule, Q1051 precedent). Consumers: `:188` (`> 0.001`), `:192`
/// (`libraryProgress`), `:552`/`:600`/`:605`/`:614`/`:664`/`:749` (the `animateProgress` family).
#[must_use]
pub fn open_progress(library: &ZenLibrary) -> f64 {
    library.progress
}

/// Clean-room `get #hasAdoptedButtons()` (Q1050).
///
/// Original `ZenLibrary.mjs:300-302`: `return this.#originalButtonsNextSibling !== null;`.
/// Domain: `null` (init `:64`, reset `:450`) or an object (`:414`) — `undefined` never occurs,
/// so `!== null` folds exactly to `Option::is_some` (no falsy-vs-strict subtlety: the stored
/// value is either `null` or a truthy object). Consumers: `:408`/`:438` — the adopt/restore
/// guards (those methods' own positions are absent from the queue; hash-prefixed lines get
/// blanked by the audit's comment filter).
#[must_use]
pub fn has_adopted_buttons(library: &ZenLibrary) -> bool {
    library.original_buttons_next_sibling.is_some()
}

/// Clean-room `createRenderRoot()` (Q1067).
///
/// Original `ZenLibrary.mjs:845-847`: `return this;` — the MozLitElement render root is the host
/// element itself (light DOM, no shadow root; the class extends `MozLitElement`, `:50`). The
/// identity is the whole observable: the same object comes back, never a copy. Consumer: the
/// external LitElement/MozLitElement render pipeline. Multi-position coverage (recorded):
/// Q1067 (this unit — implemented as the model), Q1195 (`ZenLibrarySearchSection.mjs:47`) and
/// Q1227 (`ZenLibrarySpacesSection.mjs:158`) — name-matched via the canonical name, bodies
/// observed identical (`return this;`), equivalence unverified there.
#[must_use]
pub fn create_render_root(library: &ZenLibrary) -> &ZenLibrary {
    library
}

/// Clean-room `gZenUIManager.motion.animate` call boundary (Q1058).
///
/// Original `ZenLibrary.mjs:604-622` (inside `static animateProgress`, Q1056):
/// `lib.#springControls = gZenUIManager.motion.animate(lib.openProgress, target, {...})` — three
/// observed arguments (start, target, config literal); the result is stored as-is. `motion` is
/// the lazily-imported vendored minified library (`ZenUIManager.mjs:111-114`,
/// `chrome://browser/content/zen-vendor/motion.min.mjs`) — external to the audited `src/`, so
/// the service sits behind the `run` seam and this unit forwards arguments and result as-is.
/// Multi-position coverage (recorded): Q1058 (this unit — the library call site, concrete shape)
/// and Q2117 (`ZenWelcome.mjs:73-75`: `function animate(...args) { return getMotion().animate(...args); }`
/// — a variadic forwarder to the same service) — name-matched via the canonical name, equivalence
/// unverified there.
#[must_use]
pub fn animate(
    from: f64,
    to: f64,
    config: SpringConfig,
    run: impl FnOnce(f64, f64, SpringConfig) -> SpringControls,
) -> SpringControls {
    run(from, to, config)
}

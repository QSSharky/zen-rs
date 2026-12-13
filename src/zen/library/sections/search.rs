// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

pub struct ZenLibrarySearchSection {
    pub id: String,
    pub label: String,
}

impl ZenLibrarySearchSection {
    pub fn new() -> Self {
        Self {
            id: "search".to_string(),
            label: "library-search-section-title".to_string(),
        }
    }

    pub fn render(&self, library: &crate::zen::library::ZenLibrary) -> String {
        format!("<zen-library-search-section data-section=\"{}\" .library=\"{}\"></zen-library-search-section>", self.id, library.id)
    }
}

/// Original `WHEN_DAYS`, insertion order.
pub const WHEN_DAYS: [(&str, i64); 3] = [("today", 1), ("week", 7), ("month", 30)];

/// Clean-room `get activeWhenDays()`. Original `ZenLibrarySearchSection.mjs`: first `WHEN_DAYS` entry with `isFilterActive("when",id)`, `null`
/// details: FUNCTIONS.md (active_when_days).
#[must_use]
pub fn active_when_days(is_filter_active: impl Fn(&str) -> bool) -> Option<i64> {
    WHEN_DAYS
        .iter()
        .find(|(id, _days)| is_filter_active(id))
        .map(|(_id, days)| *days)
}

/// Disposition of base-class search-section hook calls; observed no base behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SectionHookDisposition {
    /// Base class defines the hook with an empty body; subclasses override.
    NoBaseBehavior,
}

/// Clean-room `onSearchChanged()`. Original `src/zen/library/sections/ZenLibrarySearchSection.mjs:77`
/// details: FUNCTIONS.md (on_search_changed).
#[must_use]
pub fn on_search_changed() -> SectionHookDisposition {
    SectionHookDisposition::NoBaseBehavior
}

/// Clean-room `onFiltersChanged()`. Original `src/zen/library/sections/ZenLibrarySearchSection.mjs:78`
/// details: FUNCTIONS.md (on_filters_changed).
#[must_use]
pub fn on_filters_changed() -> SectionHookDisposition {
    SectionHookDisposition::NoBaseBehavior
}

/// Original `PAGE_SIZE`, `ZenLibrarySearchSection.mjs:10`
/// (`export const PAGE_SIZE = 100;`), imported by the Downloads/History sections.
pub const PAGE_SIZE: usize = 100;

/// Clean-room `onListScrolledToEnd()` — base-class empty hook. Original `src/zen/library/sections/ZenLibrarySearchSection.mjs:79`
/// details: FUNCTIONS.md (on_list_scrolled_to_end).
#[must_use]
pub fn on_list_scrolled_to_end() -> SectionHookDisposition {
    SectionHookDisposition::NoBaseBehavior
}

// --- Q1630: filterGroups (ZenLibrarySearchSection.mjs:69) ---

/// One filter option. Modeled strictly from the JSDoc contract at the
/// original position (`src/zen/library/sections/ZenLibrarySearchSection.mjs:59-68`,
/// the block documenting the getter below): `options: {id: string,
/// l10nId?: string, label?: string, icon?: string, disabled?: boolean}[]`.
/// Observed documentation, not fabricated; the optionals stay optional
/// (`Option`); field names follow the project snake_case convention
/// (`l10n_id` — the `downloads.rs` carrier precedent). The optionals
/// `icon`/`disabled` are documented but were not observed constructed
/// in the base or any sister — carried as contract, not as data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterOption {
    pub id: String,
    pub l10n_id: Option<String>,
    pub label: Option<String>,
    pub icon: Option<String>,
    pub disabled: Option<bool>,
}

/// One filter group. Modeled from the same JSDoc contract:
/// `{id: string, titleL10nId: string, exclusive?: boolean, options: ...}`.
/// The JSDoc (verbatim): "An `exclusive` group behaves like a radio
/// group where the active option can also be toggled back off."
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FilterGroup {
    pub id: String,
    pub title_l10n_id: String,
    pub exclusive: Option<bool>,
    pub options: Vec<FilterOption>,
}

/// Clean-room port: The base-class `get filterGroups()` getter (`src/zen/library/sections/ZenLibrarySearchSection.mjs:69`, Q1630)
/// details: archive/FUNCTIONS_modules_B041.md.
#[must_use]
pub fn filter_groups() -> Vec<FilterGroup> {
    Vec::new()
}

// --- Q1631: renderItems (ZenLibrarySearchSection.mjs:73) ---

/// Clean-room port: The base-class `renderItems()` method (`src/zen/library/sections/ZenLibrarySearchSection.mjs:73`, Q1631)
/// details: archive/FUNCTIONS_modules_B041.md.
#[must_use]
pub fn render_items() -> Option<String> {
    None
}

// --- Q1635: isFilterActive (ZenLibrarySearchSection.mjs:81) ---

/// Clean-room port: The base-class `isFilterActive(groupId, optionId)` method (`src/zen/library/sections/ZenLibrarySearchSection.mjs:81-83`, Q1635)
/// details: archive/FUNCTIONS_modules_B042.md.
#[must_use]
pub fn is_filter_active(
    active_filters: &std::collections::HashSet<String>,
    group_id: &str,
    option_id: &str,
) -> bool {
    active_filters.contains(&format!("{}:{}", group_id, option_id))
}

// --- Q1644: renderPanel (ZenLibrarySearchSection.mjs:217) ---

/// Clean-room port: The base-class `renderPanel()` method (`src/zen/library/sections/ZenLibrarySearchSection.mjs:217-219`, Q1644)
/// details: archive/FUNCTIONS_modules_B042.md.
#[must_use]
pub fn render_panel(render_filter_panel: impl Fn() -> String) -> String {
    render_filter_panel()
}

// --- Q1645: renderFooter (ZenLibrarySearchSection.mjs:221) ---

/// Clean-room port: The base-class `renderFooter()` method (`src/zen/library/sections/ZenLibrarySearchSection.mjs:221-223`, Q1645)
/// details: archive/FUNCTIONS_modules_B042.md.
#[must_use]
pub fn render_footer() -> Option<String> {
    None
}

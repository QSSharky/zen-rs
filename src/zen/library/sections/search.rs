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

/// Clean-room `get activeWhenDays()`.
///
/// Original `ZenLibrarySearchSection.mjs`: first `WHEN_DAYS` entry with `isFilterActive("when",id)`, `null`.
/// no DOM/`activeFilters` mutation; `None` no active when option; `active_days_old` handles `??`.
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

/// Clean-room `onSearchChanged()`.
///
/// Original `src/zen/library/sections/ZenLibrarySearchSection.mjs:77`:
/// `onSearchChanged() {}` — empty base-class hook (override point; no base
/// behavior). The disposition models the observed contract explicitly; no
/// state, no DOM, no events, no arguments, no injection surface.
/// `on_filters_changed` separate original position.
#[must_use]
pub fn on_search_changed() -> SectionHookDisposition {
    SectionHookDisposition::NoBaseBehavior
}

/// Clean-room `onFiltersChanged()`.
///
/// Original `src/zen/library/sections/ZenLibrarySearchSection.mjs:78`:
/// `onFiltersChanged() {}` — empty base-class hook. Same contract as
/// `on_search_changed`; separate original position, separate base behavior.
#[must_use]
pub fn on_filters_changed() -> SectionHookDisposition {
    SectionHookDisposition::NoBaseBehavior
}

/// Original `PAGE_SIZE`, `ZenLibrarySearchSection.mjs:10`
/// (`export const PAGE_SIZE = 100;`), imported by the Downloads/History sections.
pub const PAGE_SIZE: usize = 100;

/// Clean-room `onListScrolledToEnd()` — base-class empty hook.
///
/// Original `src/zen/library/sections/ZenLibrarySearchSection.mjs:79`:
/// `onListScrolledToEnd() {}` — empty base-class hook (override point; no base
/// behavior); internal call site `:117` (`this.onListScrolledToEnd()`). The
/// Downloads/History subclass overrides model real pagination behavior in
/// `downloads_on_list_scrolled_to_end` / `history_on_list_scrolled_to_end`.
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

/// The base-class `get filterGroups()` getter
/// (`src/zen/library/sections/ZenLibrarySearchSection.mjs:69`, Q1630).
///
/// Original observation:
/// ```js
/// get filterGroups() {
///   return [];
/// }
/// ```
/// The base contract: an empty group list. The JSDoc above the getter
/// (`:59-68`): "Sections without filters keep this empty, which also
/// hides the filter button" — confirmed by the consumers `:197`
/// (`if (!this.filterGroups.length) { return null; }` in
/// `renderTopButton`) and `:239` (`this.filterGroups.map(...)`).
/// Divergent family (B038 rule — canonical name at the queue head,
/// sisters module-prefixed when their own rows reach the head):
/// Downloads `:112` (Q1505), History `:288` (Q1571), Media `:112`
/// (Q1603). The `whenFilterGroup` helper the sisters build on
/// (`:19-29`) is Q1626 (pending) — not ported here, not fabricated.
#[must_use]
pub fn filter_groups() -> Vec<FilterGroup> {
    Vec::new()
}

// --- Q1631: renderItems (ZenLibrarySearchSection.mjs:73) ---

/// The base-class `renderItems()` method
/// (`src/zen/library/sections/ZenLibrarySearchSection.mjs:73`, Q1631).
///
/// Original observation:
/// ```js
/// renderItems() {
///   return null;
/// }
/// ```
/// The base contract: render nothing — JS `null` ⇔ Rust `None` (direct
/// value modeling; distinct from the `SectionHookDisposition` enum,
/// which models the empty-body hooks returning `undefined`). `String`
/// is the opaque render-output stand-in (the same seam convention as
/// the `render_visits` seam) — subclasses return lit templates (DOM,
/// not ported); the base never yields `Some`. Consumer `:309`
/// (`${this.renderItems()}` — lit renders `null` as nothing).
/// Divergent family ×5 (B038 rule): Boosts `:281` (Q1497), Downloads
/// `:807` (Q1555), History `:758` (Q1597), Media `:436` (Q1623),
/// SpaceRouting `:499` (Q1682).
#[must_use]
pub fn render_items() -> Option<String> {
    None
}

// --- Q1635: isFilterActive (ZenLibrarySearchSection.mjs:81) ---

/// The base-class `isFilterActive(groupId, optionId)` method
/// (`src/zen/library/sections/ZenLibrarySearchSection.mjs:81-83`, Q1635).
///
/// Original observation:
/// ```js
/// isFilterActive(groupId, optionId) {
///   return this.activeFilters.has(`${groupId}:${optionId}`);
/// }
/// ```
/// The base membership check over the filter state. `activeFilters` is a
/// `Set` (`:44`, `new Set()`) of composite `` `${groupId}:${optionId}` ``
/// keys written by the private toggle (`:163-172`, same format; exclusive
/// groups first delete every sibling key). The Rust carrier is the set
/// itself — the original `Set` modeled directly as `HashSet<String>`; the
/// pure observable logic at this position is the composite-key build plus
/// the membership test. The key format is NOT escaped: ids containing `:`
/// can collide across groups (e.g. ("a:b","c") and ("a","b:c") share the
/// key "a:b:c") — quirk of the original, recorded, not fixed (pinned in
/// tests). Consumers: the base serves every subclass — Search `:91`
/// (`activeWhenDays`, whose Rust port already takes this check as an
/// `impl Fn(&str) -> bool` seam, `search.rs:33`) and `:182` (template
/// `?active=`); Downloads `:251`; History `:277`/`:325`/`:333`/`:337`/
/// `:344`; Media `:426`. Family ×1 (the only definition; every other
/// occurrence in `src/` is a call site).
#[must_use]
pub fn is_filter_active(
    active_filters: &std::collections::HashSet<String>,
    group_id: &str,
    option_id: &str,
) -> bool {
    active_filters.contains(&format!("{}:{}", group_id, option_id))
}

// --- Q1644: renderPanel (ZenLibrarySearchSection.mjs:217) ---

/// The base-class `renderPanel()` method
/// (`src/zen/library/sections/ZenLibrarySearchSection.mjs:217-219`, Q1644).
///
/// Original observation:
/// ```js
/// renderPanel() {
///   return this.#renderFilterPanel();
/// }
/// ```
/// Pure delegation to the private panel renderer. The seam is an opaque
/// `String` stand-in for `#renderFilterPanel` (Q1646, `:225`, pending —
/// DOM/lit-heavy: html template with `?inert=${!this.filtersOpen}`,
/// `data-l10n-id=${this.filterTitleL10nId}`, a done button wired to
/// `filtersOpen = false`); no DOM type fabricated. Consumer `:306`
/// (`${when(!!topButton, () => this.renderPanel())}`). Divergent family
/// (B038 rule — canonical name at the queue head): sister SpaceRouting
/// `:352` (Q1678, rank 1353) builds its own draft-based template at its
/// own position.
#[must_use]
pub fn render_panel(render_filter_panel: impl Fn() -> String) -> String {
    render_filter_panel()
}

// --- Q1645: renderFooter (ZenLibrarySearchSection.mjs:221) ---

/// The base-class `renderFooter()` method
/// (`src/zen/library/sections/ZenLibrarySearchSection.mjs:221-223`, Q1645).
///
/// Original observation:
/// ```js
/// renderFooter() {
///   return null;
/// }
/// ```
/// The base contract: render nothing — JS `null` ⇔ Rust `None` (the same
/// direct value modeling as `render_items` above). `String` is the opaque
/// render-output stand-in; the subclass's real lit template lives at its
/// own position. Consumer `:312` (`${this.renderFooter()}` — lit renders
/// `null` as nothing); the base never yields `Some`. Divergent family
/// (B038 rule — canonical name at the queue head): sister SpaceRouting
/// `:580` (Q1684, rank 932) returns an html template at its own position.
#[must_use]
pub fn render_footer() -> Option<String> {
    None
}

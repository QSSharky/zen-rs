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

/// Original `MS_PER_DAY`, `ZenLibrarySearchSection.mjs:11`
/// (`export const MS_PER_DAY = 86400000;`), imported by the Downloads
/// section (the when-cutoff arithmetic — Q1552). f64: the JS integer
/// literal is a double; the B110 `format_relative_time` clock-body
/// precedent models Date.now arithmetic in f64 milliseconds.
pub const MS_PER_DAY: f64 = 86_400_000.0;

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

// --- Q1655: whenFilterGroup (ZenLibrarySearchSection.mjs:19) ---

/// One option of the «when» filter group — the `{ id, l10nId }`
/// literal shape (exactly TWO fields; the days NUMBER is NOT part
/// of the option — probe W5).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhenFilterOption {
    /// The day id (`WHEN_DAYS` key — insertion order).
    pub id: String,
    /// The `library-filter-${id}` template literal (port-owned
    /// prefix, the id interpolated verbatim — probe W4).
    pub l10n_id: String,
}

/// The exclusive «when» filter group — the builder's return shape
/// (exactly FOUR fields in the literal order: id, titleL10nId,
/// exclusive, options — probe W6).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WhenFilterGroup {
    /// The port-owned literal «when».
    pub id: String,
    /// The `titleL10nId` argument — forwarded VERBATIM (probe W2).
    pub title_l10n_id: String,
    /// The port-owned literal TRUE (the exclusive group).
    pub exclusive: bool,
    /// The per-day options (probe W3–W5).
    pub options: Vec<WhenFilterOption>,
}

/// Clean-room port: the exclusive «when» filter group builder
/// (`whenFilterGroup`, `src/zen/library/sections/ZenLibrarySearchSection.mjs:19-29`,
/// Q1655). The port-owned literals: the group `id` «when» and
/// `exclusive` TRUE; the `titleL10nId` argument forwards VERBATIM
/// (probe W2 — the builder stores, never evaluates: inert payloads
/// pass through, probe W7 in the probe file). The options walk the
/// module const `WHEN_DAYS` ABOVE (the original reads the same
/// module-scope const — `Object.keys` insertion order; the Rust
/// mirror `[("today",1),("week",7),("month",30)]` is pinned by the
/// `active_when_days`/`is_filter_active` test binaries — the
/// coupling is the file's own established pattern) and build the
/// `library-filter-${id}` template literal per entry (probe W3–W4).
/// Probe b166_probe.js W1–W7, P-W.
#[must_use]
pub fn when_filter_group(title_l10n_id: &str) -> WhenFilterGroup {
    WhenFilterGroup {
        id: "when".to_string(),
        title_l10n_id: title_l10n_id.to_string(),
        exclusive: true,
        options: WHEN_DAYS
            .iter()
            .map(|(id, _days)| WhenFilterOption {
                id: id.to_string(),
                l10n_id: format!("library-filter-{id}"),
            })
            .collect(),
    }
}

// --- Q1657: searchPlaceholderL10nId (ZenLibrarySearchSection.mjs:51) ---

/// Clean-room port: the search-section placeholder l10n id
/// (`get searchPlaceholderL10nId()`, `src/zen/library/sections/ZenLibrarySearchSection.mjs:51-53`,
/// Q1657 — size 3). ZERO-SEAM literal getter — THE EMPTY LITERAL:
/// the body IS «» (the empty string — probe L2 pin; a port that
/// «helpfully» returned a non-empty default would fail it); no
/// host state, no arguments (probe L4); PURE (probe P-L). FAMILY:
/// the third of the THREE pairwise-DISTINCT same-name placeholders
/// (downloads Q1531 + media Q1630 — their own binaries; probe L3).
#[must_use]
pub fn search_placeholder_l10n_id() -> String {
    // JS: return "";
    String::new()
}

// --- Q1658: filterTitleL10nId (ZenLibrarySearchSection.mjs:55) ---

/// Clean-room port: the search-section filter-title l10n id
/// (`get filterTitleL10nId()`, `src/zen/library/sections/ZenLibrarySearchSection.mjs:55-57`,
/// Q1658 — size 3). ZERO-SEAM literal getter — THE EMPTY LITERAL:
/// the body IS «» (probe L1/L2 pin — an empty-string getter; a
/// «helpful» non-empty default would fail it); no host state, no
/// arguments; PURE (probe P-L). FAMILY: the SECOND filter-title
/// port — the history one (Q1598) carries «library-history-filter-
/// title» and the downloads home (Q1532/Q1631) carries
/// «library-downloads-filter-title»; this EMPTY one never shares a
/// value (probe L2). The sections-level glob re-export is NOT
/// touched (the canonical name stays shadow-bound to the downloads
/// module — the B174 precedent); the full module path is the
/// reached one.
#[must_use]
pub fn filter_title_l10n_id() -> String {
    // JS: return "";
    String::new()
}

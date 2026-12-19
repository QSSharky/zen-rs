// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::HashMap;

pub struct ZenSessionManager {
    sidebar_without_cloning: Option<HashMap<String, String>>,
}

impl ZenSessionManager {
    pub fn new() -> Self {
        Self {
            sidebar_without_cloning: None,
        }
    }

    pub fn on_new_empty_session(&self, _window: &str) {
        // Mocked
    }

    pub fn get_cloned_spaces(&self) -> Vec<String> {
        // Mocked
        vec![]
    }

    pub async fn refresh_restored_tabs_state(&self, _window: &str, _session_store_internal: &str) {
        // Mocked
    }
}

/// Opaque carrier for the session-state object stored in the
/// `nsZenSidebarObject` private `#sidebar` slot
/// (`ZenSessionManager.sys.mjs:66`: `#sidebar = {};`).
///
/// The `identity` tag stands for JS reference identity of the stored
/// object; its shape (the session-state fields — spaces, pinned tabs, ...)
/// is unobserved at the `dataWithoutCloning` positions (the getter answers
/// the slot contents as-is, opaque). Model-level carrier: the tag is not an
/// original member — recorded (B013 `GlanceNode` precedent). The observed
/// initial value `{}` (an empty object) is not observable through these
/// getters — the slot always holds an object (the `set data` guard at
/// `:76-77` rejects non-objects), recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ZenSidebarState {
    /// Model-level identity tag for the stored object's reference identity
    /// (not an observed member; recorded).
    pub identity: u64,
}

/// Carrier for `nsZenSidebarObject` (`ZenSessionManager.sys.mjs:65-77`),
/// the type of the session manager's `#sidebarObject` field (`:96`:
/// `#sidebarObject = new nsZenSidebarObject();`).
///
/// Observed member: the private `#sidebar` slot (`:66`). The class getters
/// (`data` `:68-70` — clones via `Cu.cloneInto`; `dataWithoutCloning`
/// `:72-74` — as-is) and the `data` setter (`:76-77`) are separate queue
/// positions; this carrier models the instance domain they read.
pub struct ZenSidebarObject {
    sidebar: ZenSidebarState,
}

impl ZenSidebarObject {
    /// Construct from the `#sidebar` slot contents (the injected value —
    /// the initial `{}` is an empty object whose shape is unobserved
    /// through these getters; recorded).
    #[must_use]
    pub const fn new(sidebar: ZenSidebarState) -> Self {
        Self { sidebar }
    }
}

/// Clean-room port: `dataWithoutCloning` getter (`dataWithoutCloning`, `ZenSessionManager.sys.mjs:72-74`, Q2056)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn data_without_cloning(sidebar_object: &ZenSidebarObject) -> ZenSidebarState {
    sidebar_object.sidebar
}

/// Clean-room port: `sidebarWithoutCloning` getter (`sidebarWithoutCloning`, `ZenSessionManager.sys.mjs:471-473`, Q2072)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn sidebar_without_cloning(sidebar_object: &ZenSidebarObject) -> ZenSidebarState {
    data_without_cloning(sidebar_object)
}

/// Clean-room port: `data` getter (`data`, `ZenSessionManager.sys.mjs:68-70`, Q2055). Original observation
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn data(
    sidebar_object: &ZenSidebarObject,
    clone_into: impl FnOnce(ZenSidebarState) -> ZenSidebarState,
) -> ZenSidebarState {
    clone_into(sidebar_object.sidebar)
}

/// Clean-room port: The `data` setter's input domain (`nsZenSidebarObject` `set data`, `ZenSessionManager.sys.mjs:76-81`, Q2057)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarDataValue {
    /// The guard's pass side: `typeof data === "object"` — written to the
    /// `#sidebar` slot.
    Object(ZenSidebarState),
    /// The guard's fail side: a non-object JS value — the original throws
    /// `Error("Sidebar data must be an object")`.
    NotObject,
}

/// The `data` setter's throw side (`ZenSessionManager.sys.mjs:78`),
/// modeled as a `Result` error — the unit itself never panics (the original
/// `throw new Error("Sidebar data must be an object")` becomes `Err`; the
/// observed message is the constant, pinned in tests).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SidebarDataTypeError;

impl SidebarDataTypeError {
    /// The observed error message (`:78`: `throw new Error("Sidebar data
    /// must be an object")`).
    #[must_use]
    pub const fn message(&self) -> &'static str {
        "Sidebar data must be an object"
    }
}

/// Clean-room port: `data` setter (`data`, `ZenSessionManager.sys.mjs:76-81`, Q2057). Original observation
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn set_data(
    sidebar_object: &mut ZenSidebarObject,
    data: SidebarDataValue,
) -> Result<(), SidebarDataTypeError> {
    match data {
        SidebarDataValue::Object(state) => {
            sidebar_object.sidebar = state;
            Ok(())
        }
        SidebarDataValue::NotObject => Err(SidebarDataTypeError),
    }
}

/// Fixed session-store file name (observed constant,
/// `ZenSessionManager.sys.mjs:49`).
const FILE_NAME: &str = "zen-sessions.jsonlz4";

/// Clean-room port of the private `storeFilePath` getter (`ZenSessionManager.sys.mjs:130-132`, Q2060)
/// details: archive/FUNCTIONS_modules_B055.md.
#[must_use]
pub fn store_file_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, FILE_NAME)
}

/// Clean-room port of the private `backupFolderPath` getter (`ZenSessionManager.sys.mjs:134-136`, Q2061)
/// details: archive/FUNCTIONS_modules_B055.md.
#[must_use]
pub fn backup_folder_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, "zen-sessions-backup")
}

/// Clean-room port of the private `debounceRegeneration` method (`ZenSessionManager.sys.mjs:651-653`, Q2080)
/// details: archive/FUNCTIONS_modules_B056.md.
pub fn debounce_regeneration(arm: impl FnOnce()) {
    arm()
}

// --- B326: tab-data predicate trio (Q2085/Q2086/Q2087) ---

/// Clean-room carrier for the collected tab-data object the trio
/// consumes (`ZenSessionManager.sys.mjs:766-812`, Q2085/Q2086/Q2087).
/// Host-extracted: every field the original reads in truthiness or
/// `==`-string position is pre-resolved here, so the three ports stay
/// pure boolean/string logic. Extraction contract, pinned by probe
/// b326_probe.js (32/32): (1) the four `bool`s are the JS truthiness
/// of `zenIsEmpty` (:767), `groupId` (:767), `zenSyncId` (:771, `!!`)
/// and `splitViewId` (:790-791, `!`) — falsy includes `0` and `""`
/// (probe `blank:about-home-split0`); (2) `entry_urls` mirrors the
/// `entries` array's `.url` fields in order (:781/:786): a missing or
/// falsy `entries` is the empty vec (the `|| []` at :781), and an
/// entry without a string `url` is `None` — every `==` against the
/// four literal URLs then fails identically (probe
/// `blank:url-undef`); (3) `zen_is_active_tab` is the truthiness of
/// `_zenIsActiveTab` (:811, `!!`). Non-array `entries` and non-object
/// entries are out of domain: collected session data always carries an
/// array of entry objects (the original throws on a `null` entry at
/// `entries[0].url`).
#[derive(Clone, Debug)]
pub struct TabDataParts {
    pub zen_is_empty: bool,
    pub group_id: bool,
    pub zen_sync_id: bool,
    pub split_view_id: bool,
    pub entry_urls: Vec<Option<String>>,
    pub zen_is_active_tab: bool,
}

/// Clean-room port: collect-keep decision for one tab (`shouldCollectTab`,
/// `ZenSessionManager.sys.mjs:766-772`, Q2085). The guard `!tabData ||
/// (zenIsEmpty && !groupId)` (:767) PRECEDES the gh-12152 line, so an
/// empty tab without a group is never collected even when it carries a
/// sync id (probe `collect:empty-guard`). A truthy `zenSyncId` then
/// short-circuits the blank check (gh-12152 comment :770, probe
/// `collect:notempty-syncid`); otherwise the tab must be non-blank per
/// `isBlankTabData`. The `Option` carries the original's `!tabData`
/// undefined/null leg — the consumer `:822` feeds it array elements
/// that may be missing. Quirks pinned by probe b326_probe.js (32/32).
#[must_use]
pub fn should_collect_tab(tab_data: Option<&TabDataParts>) -> bool {
    let Some(tab_data) = tab_data else {
        return false;
    };
    if tab_data.zen_is_empty && !tab_data.group_id {
        return false;
    }
    // See gh-12152.
    tab_data.zen_sync_id || !is_blank_tab_data(tab_data)
}

/// Clean-room port: stand-in tab probe (`isBlankTabData`,
/// `ZenSessionManager.sys.mjs:780-796`, Q2086). Empty `entries` is
/// blank BEFORE any url check (`!entries.length`, :783); the url
/// inspection runs ONLY for exactly one entry (`entries.length === 1`
/// STRICT at :784 — two or more entries are never blank even when the
/// first url is a stand-in, probe `blank:two-entries`). Within the
/// single entry, `about:blank` and `about:privatebrowsing` are blank
/// regardless of the split view, while `about:home` and `about:newtab`
/// require a falsy `splitViewId` (:789-792; probe
/// `blank:about-home-split`). A missing url (`None`) fails every `==`
/// comparison, so such an entry is NOT blank (probe
/// `blank:url-undef`). The original's `const aTabState = aTabData`
/// (:787) is an identity alias — `splitViewId` is read off the same
/// object. The comparisons are case-sensitive string equalities.
/// Quirks pinned by probe b326_probe.js (32/32).
#[must_use]
pub fn is_blank_tab_data(tab_data: &TabDataParts) -> bool {
    let entry_urls = &tab_data.entry_urls;
    if entry_urls.is_empty() {
        return true;
    }
    if entry_urls.len() != 1 {
        return false;
    }
    // Exactly one entry is guaranteed here; its url may be missing.
    match entry_urls[0].as_deref() {
        None => false,
        Some(entry_url) => {
            entry_url == "about:blank"
                || (entry_url == "about:home" && !tab_data.split_view_id)
                || (entry_url == "about:newtab" && !tab_data.split_view_id)
                || entry_url == "about:privatebrowsing"
        }
    }
}

/// Clean-room port: keep-the-better-copy decision (`isBetterTabData`,
/// `ZenSessionManager.sys.mjs:805-812`, Q2087; the gh-14004 comment
/// sits at :806). A blankness MISMATCH dominates everything: the
/// non-blank copy wins (`!candidateIsBlank`, :809) — a blank but
/// active candidate loses to a non-blank kept copy (probe
/// `better:candidate-blank-kept-nonblank`). With equal blankness only
/// the CANDIDATE's `_zenIsActiveTab` decides (:811); the kept copy's
/// own active flag is never read (probe `better:kept-flag-irrelevant`).
/// Both arguments are non-null at the consumer `:826` — the `!kept`
/// guard plus the `shouldCollectTab` filter at :822 exclude missing
/// data first — hence the plain references. Quirks pinned by probe
/// b326_probe.js (32/32).
#[must_use]
pub fn is_better_tab_data(candidate: &TabDataParts, kept: &TabDataParts) -> bool {
    // See gh-14004.
    let candidate_is_blank = is_blank_tab_data(candidate);
    if candidate_is_blank != is_blank_tab_data(kept) {
        return !candidate_is_blank;
    }
    candidate.zen_is_active_tab
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenLibraryDownloadsSection {
    pub id: String,
    pub label: String,
}

impl ZenLibraryDownloadsSection {
    pub fn new() -> Self {
        Self {
            id: "downloads".to_string(),
            label: "library-downloads-section-title".to_string(),
        }
    }

    pub fn render(&self, library: &crate::zen::library::ZenLibrary) -> String {
        format!("<zen-library-downloads-section data-section=\"{}\" .library=\"{}\"></zen-library-downloads-section>", self.id, library.id)
    }
}

/// Clean-room `onListScrolledToEnd()` — Downloads subclass override. Original `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:136-142`
/// details: FUNCTIONS.md (downloads_on_list_scrolled_to_end).
#[must_use]
pub fn downloads_on_list_scrolled_to_end(
    visible_count: usize,
    limit: usize,
    page_size: usize,
) -> (usize, bool) {
    if visible_count < limit {
        (limit, false)
    } else {
        (limit.saturating_add(page_size), true)
    }
}

// --- Q1466: tabMenu (ZenLibraryDownloadsSection.mjs:91) ---

/// Clean-room port: Opaque handle for a tab-menu command target. At this position the target is the module-local `clearDownloads` function (Q1463)
/// details: archive/FUNCTIONS_modules_B036.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabMenuCommand;

/// One tab-menu entry: the `{ l10nId, command }` object-literal shape
/// of the menu descriptor (the `l10nId` key maps to `l10n_id`; the
/// member-selection surface is pinned by the two fields only).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabMenuEntry {
    /// The `l10nId` key — pinned verbatim at this position.
    pub l10n_id: String,
    /// The `command` key — the opaque target handle.
    pub command: TabMenuCommand,
}

/// Clean-room port: Tab-menu descriptor (`tabMenu`, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:91-93` (Q1001,Q1466,Q1550,Q1563)
/// details: archive/FUNCTIONS_modules_B036.md.
#[must_use]
pub fn tab_menu() -> Vec<TabMenuEntry> {
    vec![TabMenuEntry {
        l10n_id: "library-downloads-clear-all".to_string(),
        command: TabMenuCommand,
    }]
}

// --- Q1469: filterTitleL10nId (ZenLibraryDownloadsSection.mjs:108) ---

/// Clean-room port: Filter-title l10n id (`filterTitleL10nId`, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:108-110` (Q1449,Q1469,Q1534,Q1566,Q1592)
/// details: archive/FUNCTIONS_modules_B036.md.
#[must_use]
pub fn filter_title_l10n_id() -> String {
    "library-downloads-filter-title".to_string()
}

// --- Q1483: hasFile (ZenLibraryDownloadsSection.mjs:213) ---

/// Clean-room port: The `target` member's observed surface at this position: the `exists` member only (the other members of `download.target` — e.g (Q1482,Q1484)
/// details: archive/FUNCTIONS_modules_B037.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadTargetState {
    /// The `target.exists` member (`:214`).
    pub exists: bool,
}

/// The download-row member-selection surface at this position: the
/// three members `#hasFile` reads (`succeeded`, `deleted`,
/// `target.exists`, `:214`). The other observed members of the
/// download object are not carried at this position (recorded; the
/// B035 `DownloadOpenState` precedent). Both flat members fold to
/// `bool` here (the B014 `!!`-projection precedent); the
/// short-circuit `&&` reads `succeeded` first — the operand order is
/// preserved (neither operand carries an observed side effect).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadFileState {
    /// The `succeeded` member (`:214`).
    pub succeeded: bool,
    /// The `deleted` member (`:214`, negated by the body).
    pub deleted: bool,
    /// The `target` member — its `exists` sub-member (`:214`).
    pub target: DownloadTargetState,
}

/// Clean-room port: Has-file predicate (`hasFile`, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:213-215` (Q1414,Q1483)
/// details: archive/FUNCTIONS_modules_B037.md.
#[must_use]
pub fn has_file(download: DownloadFileState) -> bool {
    download.succeeded && !download.deleted && download.target.exists
}

// --- Q1487: fileType (ZenLibraryDownloadsSection.mjs:246) ---

/// Clean-room port: Opaque handle for a download row: the `download` parameter's type. Its full member surface belongs to the download-state units (e.g (Q1482,Q1484)
/// details: archive/FUNCTIONS_modules_B037.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadRow;

/// Carrier for the two unported dependencies of `#fileType`: the
/// receiver's private `#fileName` method and the `lazy` ImportKeeper
/// entry `fileGroupOf` (`ZenLibraryDownloadsSection.mjs:18` — points
/// at `moz-src:///zen/library/ZenLibraryUtils.sys.mjs`). Only the
/// entries this position delegates to are carried; the other entries
/// of the block (`FILE_GROUPS`, `canDrawThumbnail`, `blockedText`,
/// `canRetry`, `confirmUnblock`, `downloadString`, `isBlocked`,
/// `joinDownloadStatus`, `retryDownload`, `transferText`, `:15-34`)
/// belong to other units (recorded).
#[derive(Clone, Copy)]
pub struct LazyDownloadsFileType {
    /// Clean-room port: The `fileName` member — its own queue unit Q1482 (`ZenLibraryDownloadsSection.mjs:207-211`; byte-identical twin
    /// details: archive/FUNCTIONS_modules_B037.md.
    pub file_name: fn(&DownloadRow) -> String,
    /// Clean-room port: The `fileGroupOf` delegate — its own queue unit Q1387 (`ZenLibraryUtils.sys.mjs:166-173`; JSDoc
    /// details: archive/FUNCTIONS_modules_B037.md.
    pub file_group_of: fn(&str) -> Option<String>,
}

/// Clean-room port: File-type projection (`fileType`, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:246-248` (Q1387,Q1482,Q1487)
/// details: archive/FUNCTIONS_modules_B037.md.
#[must_use]
pub fn file_type(deps: LazyDownloadsFileType, download: &DownloadRow) -> Option<String> {
    let name = (deps.file_name)(download);
    (deps.file_group_of)(&name)
}

/// Clean-room port of the Downloads section's private `activeTypes()` (Q1488, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:250-252`)
/// details: archive/FUNCTIONS_modules_B038.md.
#[must_use]
pub fn active_types(
    file_groups: &[String],
    is_filter_active: impl Fn(&str, &str) -> bool,
) -> Vec<String> {
    file_groups
        .iter()
        .filter(|id| is_filter_active("type", id))
        .cloned()
        .collect()
}

/// Clean-room port of the Downloads section's private `isMissing(download)` (Q1493, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:308-310`
/// details: archive/FUNCTIONS_modules_B038.md.
#[must_use]
pub fn is_missing(download: DownloadFileState) -> bool {
    download.deleted || (download.succeeded && !download.target.exists)
}

/// Clean-room port of the Downloads section's private `isPending(download)` (Q1494, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:312-314`)
/// details: archive/FUNCTIONS_modules_B038.md.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadProgressState {
    pub stopped: bool,
    pub canceled: bool,
    pub has_partial_data: bool,
}

#[must_use]
pub fn is_pending(download: DownloadProgressState) -> bool {
    !download.stopped || (download.canceled && download.has_partial_data)
}

// --- Q1505: hideDownload (ZenLibraryDownloadsSection.mjs:469) ---

/// Clean-room port of the Downloads section's private `hideDownload(download)` (Q1505, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:469-471`)
/// details: archive/FUNCTIONS_modules_B041.md.
pub fn hide_download<E>(
    download: &DownloadRow,
    delete_download: impl FnOnce(&DownloadRow) -> Result<(), E>,
) {
    let _ = delete_download(download);
}

// --- Q1531: searchPlaceholderL10nId (ZenLibraryDownloadsSection.mjs:104) ---

/// Clean-room port: the downloads-section search-placeholder l10n id
/// (`get searchPlaceholderL10nId()`, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:104-106`,
/// Q1531 — size 3). ZERO-SEAM literal getter: the body IS the
/// literal «places-search-downloads» — port-owned VERBATIM (probe
/// L1); no host state, no arguments (probe L4); PURE (probe P-L).
/// FAMILY: the three same-name search placeholders (this downloads
/// one, the media Q1630 and the search Q1657 — their own binaries)
/// carry THREE pairwise-DISTINCT literals (probe L3 — the B168
/// lesson); the sections-level glob re-export is NOT touched (the
/// canonical name already lives in the boosts module — the full
/// module path is the reached one, the B169/B173 precedent).
#[must_use]
pub fn search_placeholder_l10n_id() -> String {
    // JS: return "places-search-downloads";
    "places-search-downloads".to_string()
}

// --- Q1537: onDownloadBatchStarting (ZenLibraryDownloadsSection.mjs:146) ---

/// Carrier for the download-list-section batch-state member:
/// `#inBatch` — the section's OWN flag, DISTINCT from the widget-
/// side carrier (Q1487's home writes its own `#inBatch`; the two
/// files carry separate members — recorded). Pure transition: the
/// incoming slot is NOT mutated — the answer is a NEW state
/// (probe D1). The single observed member of this unit at this
/// position; the section's other private state lives behind the
/// host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadsBatchState {
    /// The `#inBatch` member (`:147`).
    pub in_batch: bool,
}
/// Clean-room port: the download-list-section batch-start handler
/// (`onDownloadBatchStarting()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:146-148`,
/// Q1537 — size 3): `this.#inBatch = true;` — the TOTAL flip (probe
/// D1: false→true AND true→true; the incoming slot UNTOUCHED).
/// Sibling (name-only — the B169 audit lesson): the widget-side
/// twin (Q1487 — its own binary).
#[must_use]
pub fn on_download_batch_starting(state: DownloadsBatchState) -> DownloadsBatchState {
    // JS: this.#inBatch = true;
    let mut next = state;
    next.in_batch = true;
    next
}

// --- Q1540: onDownloadChanged (ZenLibraryDownloadsSection.mjs:166) ---

/// Clean-room port: the download-list-section change handler
/// (`onDownloadChanged()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:166-168`,
/// Q1540 — size 3): `this.#scheduleUpdate();` — ONE dispatch per
/// change event, NO return value (probe D2 — the JS expression
/// evaluates to undefined → `()`). The `#scheduleUpdate` member
/// belongs to other units (recorded); this position injects it as
/// the host seam. Sibling (name-only — the B169 audit lesson): the
/// widget-side twin (Q1490 — its own binary).
pub fn on_download_changed(schedule_update: &dyn Fn()) {
    // JS: this.#scheduleUpdate();
    schedule_update();
}

// --- Q1547: file (ZenLibraryDownloadsSection.mjs:217) ---

/// The `download.target` member's observed surface at this
/// position: the `path` member only (`:218`). The other members of
/// `download.target` (e.g the `exists` sub-member at the has-file
/// position) are not carried here — each position carries only what
/// its body reads (the B037 member-selection precedent).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadTargetPath {
    /// The `target.path` member (`:218`).
    pub path: String,
}
/// The download-row member-selection surface at this position: the
/// `target.path` member `#file` reads (`:218`). The other observed
/// members of the download object are not carried at this position
/// (the B035 `DownloadOpenState` precedent).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadPathRow {
    /// The `target` member — its `path` sub-member (`:218`).
    pub target: DownloadTargetPath,
}
/// Clean-room port: the file-handle constructor (`#file()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:217-219`,
/// Q1547 — size 3):
/// `return new lazy.FileUtils.File(download.target.path);` — the
/// constructor receives the target path VERBATIM (probe D3: no
/// normalization, no trimming, no case change — empty path and
/// odd characters included); EXACTLY ONE construction per call;
/// the constructed handle passes back (generic `H` — the handle's
/// member surface belongs to the FFI side, the B172 opaque
/// precedent). The leading-`#` private convention is DROPPED by
/// the port (the B171 `_isOwner` precedent). The `lazy`
/// ImportKeeper entry (`FileUtils`) is injected as the seam.
/// Siblings (name-only — the B169 audit lesson): the `#hasFile`
/// predicate and the `fileType` projection — their own binaries.
#[must_use]
pub fn file<H>(new_file: impl FnOnce(&str) -> H, download: DownloadPathRow) -> H {
    // JS: return new lazy.FileUtils.File(download.target.path);
    new_file(&download.target.path)
}

// --- Q1534: onSearchChanged (ZenLibraryDownloadsSection.mjs:126) ---

/// Carrier for the download-list-section limit member: `#limit`
/// (`:72`, initialised to `PAGE_SIZE`). The reset target is the
/// ported constant `search::PAGE_SIZE` (the original imports it —
/// `:8`; search.rs records the import for the Downloads/History
/// sections). The section's other private members (`#loaded`/
/// `#inBatch`/`#visible`/`#refreshed`) belong to other positions —
/// NOT carried here (the B037 member-selection precedent). Pure
/// transition: the incoming slot is NOT mutated — the answer is a
/// NEW state (the B177 D1 precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadsLimitState {
    /// The `#limit` member (`:72`).
    pub limit: usize,
}

/// Clean-room port: the download-list-section search-changed handler
/// (`onSearchChanged()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:126-129`,
/// Q1534 — size 4): `this.#limit = PAGE_SIZE;` — TOTAL reset to the
/// page size (probe P2: from ANY limit — including an incremented
/// one — back to 100; NOT the scrolled-to-end increment), THEN
/// `this.requestUpdate();` — ONE render-schedule dispatch, NO
/// return value (the JS expression evaluates to undefined → `()`).
/// The `requestUpdate` member belongs to the MozLitElement base
/// (host-side); injected as the seam (the B177 `on_download_changed`
/// precedent — ONE dispatch, same file). FAMILY: the override of
/// the base empty hook (Q1661); siblings (name-only — the B169
/// audit lesson): the boosts/space-routing identical-shape twins
/// (Q1513/Q1685) and the history delegation (Q1602) — their own
/// binaries.
#[must_use]
pub fn on_search_changed(
    state: DownloadsLimitState,
    request_update: &dyn Fn(),
) -> DownloadsLimitState {
    // JS: this.#limit = PAGE_SIZE;
    let mut next = state;
    next.limit = super::search::PAGE_SIZE;
    // JS: this.requestUpdate();
    request_update();
    next
}

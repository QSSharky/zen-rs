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

/// Clean-room port: Tab-menu descriptor (`tabMenu`, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:91-93` (Q1529,Q1466,Q1550,Q1563)
/// details: archive/FUNCTIONS_modules_B036.md.
#[must_use]
pub fn tab_menu() -> Vec<TabMenuEntry> {
    vec![TabMenuEntry {
        l10n_id: "library-downloads-clear-all".to_string(),
        command: TabMenuCommand,
    }]
}

// --- Q1469: filterTitleL10nId (ZenLibraryDownloadsSection.mjs:108) ---

/// Clean-room port: Filter-title l10n id (`filterTitleL10nId`, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:108-110` (Q1532,Q1469,Q1534,Q1566,Q1592)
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

/// Clean-room port: Has-file predicate (`hasFile`, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:213-215` (Q1546,Q1483)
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

/// Clean-room port: File-type projection (`fileType`, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:246-248` (Q1550,Q1482,Q1487)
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

// --- Q1535: onFiltersChanged (ZenLibraryDownloadsSection.mjs:131) ---

/// Clean-room port: the download-list-section filters-changed handler
/// (`onFiltersChanged()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:131-134`,
/// Q1535 — size 4): `this.#limit = PAGE_SIZE;` — TOTAL reset to the
/// page size (probe L1: from ANY limit — including an incremented
/// one — back to 100; the ported `search::PAGE_SIZE` constant, the
/// original imports it — `:8`), THEN `this.requestUpdate();` — ONE
/// render-schedule dispatch, NO return value at this position (probe
/// L1 — the JS expression evaluates to undefined). The
/// `requestUpdate` member belongs to the MozLitElement base
/// (host-side); injected as the seam (the B177 `on_download_changed`
/// precedent). EXACT BODY-TWIN of the search-changed handler (Q1534
/// above — probe L1-twin: identical behavior, two hooks); it reuses
/// the SAME `DownloadsLimitState` carrier (same `#limit` member — the
/// B037 member-selection surface). FAMILY: the override of the base
/// empty hook (Q1662 — `search.rs`, the base disposition); siblings
/// (name-only — the B169 audit lesson): the media dispatch-only twin
/// (Q1633) and the history complex override (Q1603) — their own
/// binaries (recorded, not modelled).
#[must_use]
pub fn on_filters_changed(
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

// --- Q1538: onDownloadBatchEnded (ZenLibraryDownloadsSection.mjs:150) ---

/// Carrier for the download-list-section batch-END state: the TWO
/// members `#inBatch` (`:71`) and `#loaded` (`:70`) — the section's
/// OWN flags, DISTINCT from the widget-side carrier (the two files
/// carry separate members — recorded; the Q1537 precedent). Pure
/// transition: the incoming slot is NOT mutated — the answer is a
/// NEW state (probe P1 D1). Member-selection (the B037 precedent):
/// THIS position's body writes both members; the Q1537 carrier
/// carries `#inBatch` only (its body touches one member).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadsBatchEndState {
    /// The `#inBatch` member (`:151`).
    pub in_batch: bool,
    /// The `#loaded` member (`:152`).
    pub loaded: bool,
}

/// Clean-room port: the download-list-section batch-end handler
/// (`onDownloadBatchEnded()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:150-154`,
/// Q1538 — size 5): `this.#inBatch = false;` + `this.#loaded =
/// true;` — BOTH TOTAL flips (probe P1: from EVERY initial combo —
/// true→false AND false→false; the incoming slot UNTOUCHED — D1),
/// THEN `this.requestUpdate();` — ONE render-schedule dispatch, NO
/// return value at this position (probe P1). The `requestUpdate`
/// member belongs to the MozLitElement base (host-side); injected as
/// the seam (the B177 precedent). Sibling (name-only — the B169
/// audit lesson): the batch-starting handler (Q1537 above —
/// AS-contrast: in_batch true, NO loaded write, NO dispatch — probe
/// AS) — its own binary.
#[must_use]
pub fn on_download_batch_ended(
    state: DownloadsBatchEndState,
    request_update: &dyn Fn(),
) -> DownloadsBatchEndState {
    // JS: this.#inBatch = false;
    let mut next = state;
    next.in_batch = false;
    // JS: this.#loaded = true;
    next.loaded = true;
    // JS: this.requestUpdate();
    request_update();
    next
}

// --- Q1542: scheduleUpdate (ZenLibraryDownloadsSection.mjs:181) ---

/// Clean-room port: the download-list-section private render-schedule
/// guard (`#scheduleUpdate()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:181-185`,
/// Q1542 — size 5): `if (!this.#inBatch) { this.requestUpdate(); }`
/// — the guard SUPPRESSES the dispatch while a batch is in flight
/// (probe P2: in_batch true → ZERO dispatches; false → ONE), NO
/// return value (the JS body evaluates to undefined → `()` — the
/// B177 D2 precedent). The `#inBatch` member REUSES the Q1537
/// `DownloadsBatchState` carrier (the body reads exactly that one
/// member — the B037 member-selection surface); the `requestUpdate`
/// member belongs to the MozLitElement base (host-side); injected as
/// the seam. CALLED BY: the download-change handler (Q1540
/// `on_download_changed` — same file — injects this position as ITS
/// seam) and the add/remove handlers (Q1539/Q1541 — recorded, not
/// modelled). The leading-`#` private convention is DROPPED by the
/// port (the B171 precedent).
pub fn schedule_update(state: DownloadsBatchState, request_update: &dyn Fn()) {
    // JS: if (!this.#inBatch) { this.requestUpdate(); }
    if !state.in_batch {
        request_update();
    }
}

// --- Q1545: fileName (ZenLibraryDownloadsSection.mjs:207) ---

/// The `source.url` member (`:210`) — the falsy-branch answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadSourceState {
    /// The `source.url` member (`:210`).
    pub url: String,
}

/// The download-row member-selection surface at this position: the
/// TWO members `#fileName` reads — `target.path` (`:208-209`; the
/// Q1547 `DownloadTargetPath` carrier REUSED — the body reads exactly
/// that one sub-member) and `source.url` (`:210`). The other
/// observed members of the download object are not carried here (the
/// B035 `DownloadOpenState` precedent).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadNameRow {
    /// The `target` member — its `path` sub-member (`:208-209`).
    pub target: DownloadTargetPath,
    /// The `source` member — its `url` sub-member (`:210`).
    pub source: DownloadSourceState,
}

/// Clean-room port: the download-row display name (`#fileName()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:207-211`,
/// Q1545 — size 5): the ternary `download.target.path ?
/// PathUtils.filename(download.target.path) : download.source.url`
/// — a NON-EMPTY path takes the FFI branch (probe P3: the seam
/// receives the path VERBATIM — no normalization, no trimming, no
/// case change — empty path, spaces, NUL and odd characters
/// included; EXACTLY ONE seam call per truthy branch); an EMPTY
/// (falsy) path falls through to the `source.url` member VERBATIM
/// (probe P3 — the seam is NOT called). The JS string truthiness is
/// the non-empty check (`""` → falsy; `" "` → truthy — probe P3).
/// `PathUtils` is an AMBIENT global at this position (the file
/// imports it nowhere — recorded): injected as the seam (the Q1547
/// `FileUtils` precedent). The leading-`#` private convention is
/// DROPPED by the port (the B171 precedent). Sibling (name-only —
/// the B169 audit lesson): the widget-side byte-identical twin
/// (Q1496 — its own binary); the `#file` handle constructor (Q1547
/// — same file, already ported).
#[must_use]
pub fn file_name(filename: impl FnOnce(&str) -> String, download: DownloadNameRow) -> String {
    // JS: return download.target.path ? PathUtils.filename(download.target.path) : download.source.url;
    if !download.target.path.is_empty() {
        filename(&download.target.path)
    } else {
        download.source.url
    }
}

// --- Q1552: whenCutoff (ZenLibraryDownloadsSection.mjs:254) ---

/// Clean-room port: the download-list-section cutoff timestamp
/// (`#whenCutoff()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:254-257`,
/// Q1552 — size 4): `const days = this.activeWhenDays;` — the
/// INHERITED when-filter getter (ZenLibrarySearchSection.mjs:89 —
/// the selected days or null; host-side value, injected as the
/// input); `return days ? Date.now() - days * MS_PER_DAY : 0;` —
/// the JS truthiness on the day count (probe P4: null/undefined/0/
/// -0/NaN → FALSY → 0; ANY other value — including negative and
/// fractional — TRUTHY → the cutoff arithmetic). The clock is an
/// INPUT here (the original reads `Date.now()` at call time — the
/// B110 `format_relative_time` precedent, `folders/format_time.rs`:
/// f64 milliseconds, IEEE semantics — Infinity → -Infinity cutoff,
/// probe P4). `MS_PER_DAY` is the ported `search::MS_PER_DAY`
/// constant (the original imports it — `:7`). FIDELITY MODEL
/// (recorded): f64 for BOTH operands — the closest house precedent
/// for Date.now bodies; every reachable getter value ({null, 1, 7,
/// 30} — WHEN_DAYS, ZenLibrarySearchSection.mjs:12) is exact below
/// this; the f64 model additionally matches JS at EVERY edge (NaN
/// falsy, ±Infinity truthy). The leading-`#` private convention is
/// DROPPED by the port (the B171 precedent).
#[must_use]
pub fn when_cutoff(active_when_days: Option<f64>, now_ms: f64) -> f64 {
    // JS: return days ? Date.now() - days * MS_PER_DAY : 0;
    match active_when_days {
        Some(days) if !days.is_nan() && days != 0.0 => now_ms - days * super::search::MS_PER_DAY,
        _ => 0.0,
    }
}

// --- Q1558: joinStatus (ZenLibraryDownloadsSection.mjs:316) ---

/// Carrier for the download-list-section lazy module-import surface
/// at this position: the `joinDownloadStatus` entry of the file's
/// `lazy` ImportKeeper block (`ZenLibraryDownloadsSection.mjs:24` —
/// points at `moz-src:///zen/library/ZenLibraryUtils.sys.mjs`; the
/// delegate is its own queue unit Q1391 — the variadic
/// parts-filter-reduce joiner). Only the entry this position
/// delegates to is carried; the OTHER entries of the block
/// (`FILE_GROUPS`, `canDrawThumbnail`, `fileGroupOf`, `blockedText`,
/// `canRetry`, ..., `:15-34`) belong to other positions (recorded).
/// DISTINCT from the widget-side carrier (the two files carry
/// separate lazy objects — the Q1437 precedent).
#[derive(Clone, Copy)]
pub struct LazyDownloadsJoinStatus {
    /// Clean-room port: The delegate `joinDownloadStatus` — its own
    /// queue unit Q1391 (`ZenLibraryUtils.sys.mjs:219-225`).
    /// details: archive/FUNCTIONS_modules_B036.md.
    pub join_download_status: fn(&[&str]) -> String,
}

/// Clean-room port: the download-list-section status joiner
/// (`#joinStatus()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:316-318`,
/// Q1558 — size 3): `return lazy.joinDownloadStatus(...parts);` —
/// the variadic parts pass to the delegate VERBATIM (probe P1: the
/// delegate receives the parts EXACTLY — the empty array included;
/// EXACTLY ONE delegate call per invocation; the answer passes
/// back). The leading-`#` private convention is DROPPED by the port
/// (the B171 precedent). Sibling (name-only — the B169 audit
/// lesson): the widget-side byte-identical twin (Q1437 — its own
/// binary; probe AS twin pin).
#[must_use]
pub fn join_status(join: LazyDownloadsJoinStatus, parts: &[&str]) -> String {
    // JS: return lazy.joinDownloadStatus(...parts);
    (join.join_download_status)(parts)
}

// --- Q1562: opensWhenDone (ZenLibraryDownloadsSection.mjs:409) ---

/// The download-row member-selection surface at this position: the
/// TWO members `#opensWhenDone` reads — `stopped` (`:410`, negated)
/// and `launchWhenSucceeded` (`:410`, double-negated). Both members
/// fold to `bool` here (the B014 `!!`-projection precedent — the
/// double negation carries NO coercion at this position: both
/// members are observed bools); the other observed members of the
/// download object are not carried (the B035 `DownloadOpenState`
/// naming precedent; the widget-side carrier is DISTINCT — separate
/// file, separate position, recorded).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadsOpenState {
    /// The `stopped` member (`:410`).
    pub stopped: bool,
    /// The `launchWhenSucceeded` member (`:410`).
    pub launch_when_succeeded: bool,
}

/// Clean-room port: the open-when-done predicate
/// (`#opensWhenDone()`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:409-411`,
/// Q1562 — size 3):
/// `return !download.stopped && !!download.launchWhenSucceeded;` —
/// the conjunction of the negated `stopped` and the projected
/// `launchWhenSucceeded` (probe P2 truth table: t/t→true, t/f→
/// false, f/t→false, f/f→false; the `!!` projection on the observed
/// bool member is the identity — B014). The leading-`#` private
/// convention is DROPPED by the port (the B171 precedent). Sibling
/// (name-only — the B169 audit lesson): the widget-side
/// byte-identical twin (Q1417 — its own binary; probe AS twin pin).
#[must_use]
pub fn opens_when_done(download: DownloadsOpenState) -> bool {
    // JS: return !download.stopped && !!download.launchWhenSucceeded;
    !download.stopped && download.launch_when_succeeded
}

// --- B240: the "// Actions" section quintuplet (:395-:478) ---

// --- Q1561: showInFolder (ZenLibraryDownloadsSection.mjs:395) ---

/// Clean-room port: the show-in-folder action (`#showInFolder
/// (download)`, `src/zen/library/sections/ZenLibraryDownloads
/// Section.mjs:395-400`, Q1561 — size 6): the `!this.#hasFile
/// (download)` FALSY guard (guard-true path → the file leg THEN
/// the show leg — the `#file` ARGUMENT evaluates first, JS left
/// -to-right; in-family Q1547 `file` — via seam, the B233/B238
/// convention; guard-false → the guard leg ONLY) + the
/// `lazy.DownloadsCommon.showDownloadedFile(<path>)` leg (the
/// path handle flows from the file leg). The `lazy` ImportKeeper
/// entry DownloadsCommon (`:28-29`) is host-side. The leading
/// -`#` private convention is DROPPED (B171). Legs: 1 (guard
/// -false: has) / 3 (guard-true: has+file+show) (probe
/// b240_probe.js P1 witnesses).
pub fn show_in_folder(
    download: u64,
    has_file: impl FnOnce(u64) -> bool,
    file: impl FnOnce(u64) -> u64,
    show_downloaded_file: impl FnOnce(u64),
) {
    // JS: if (!this.#hasFile(download)) { return; } — the guard
    // leg (the in-family Q1546 port rides the seam).
    if !has_file(download) {
        return;
    }
    // JS: lazy.DownloadsCommon.showDownloadedFile(this.#file(download));
    // — the #file leg FIRST (the argument), then the show leg.
    let path = file(download);
    show_downloaded_file(path);
}

// --- Q1563: toggleOpenWhenDone (ZenLibraryDownloadsSection.mjs:419) ---

/// Clean-room port: the open-when-done toggler — the DOWNLOADS
/// -section position (`#toggleOpenWhenDone(download)`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:419-423`,
/// Q1563 — size 5): the FOUR-step order — read → write1
/// (negated) → write2 (SAME negated value — the READBACK of the
/// just-written field) → requestUpdate. The download handle is
/// host-resolved; the field names (launchWhenSucceeded /
/// _launchedFromPanel) are documented seam semantics (the
/// underscored field is a host-side member). NAME TWIN: the
/// widget-side twin (Q1479 — ZenLibraryWidget.sys.mjs:346; its
/// last leg is #updateList vs requestUpdate HERE) — the
/// canonical name is shared across the two modules; the
/// library-level explicit widget binding shadows the sections
/// glob (the B174/B189/B190 pattern) — this port is reached via
/// its FULL module path. The leading-`#` convention is DROPPED
/// (B171). Legs: 4 in the EXACT order (read→w1→w2→req) (probe
/// b240_probe.js P2 witnesses).
pub fn toggle_open_when_done(
    read_launch_when_succeeded: impl FnOnce() -> bool,
    write_launch_when_succeeded: impl FnOnce(bool),
    write_launched_from_panel: impl FnOnce(bool),
    request_update: impl FnOnce(),
) {
    // JS: download.launchWhenSucceeded = !download.launchWhenSucceeded;
    // — the NEGATION of the current value.
    let toggled = !read_launch_when_succeeded();
    write_launch_when_succeeded(toggled);
    // JS: download._launchedFromPanel = download.launchWhenSucceeded;
    // — the readback of the JUST-WRITTEN value (the SAME bool).
    write_launched_from_panel(toggled);
    // JS: this.requestUpdate(); — LAST.
    request_update();
}

// --- Q1565: cancelDownload (ZenLibraryDownloadsSection.mjs:437) ---

/// Clean-room port: the cancel action (`#cancelDownload
/// (download)`, `src/zen/library/sections/ZenLibraryDownloads
/// Section.mjs:437-443`, Q1565 — size 7): statement 1 —
/// `download.cancel().catch(() => {})` (the EMPTY catch — fire
/// -and-forget; the queue marks the position easy — the B239
/// async-convention models the chain as the leg sequence; the
/// Promise wrapper is host-side); statement 2 —
/// `download.removePartialData().catch(console.error).finally
/// (() => download.target.refresh())` — the catch-chained
/// handle THREADS into the finally attach (the refresh callback
/// body is host-side — async timing; the seam name documents
/// the payload). Legs: 5 in the EXACT order (cancel→catchNoop
/// →remove→catchConsole→finally) (probe b240_probe.js P3
/// witnesses). The leading-`#` convention is DROPPED (B171).
pub fn cancel_download(
    download: u64,
    cancel: impl FnOnce(u64) -> u64,
    catch_noop: impl FnOnce(u64),
    remove_partial: impl FnOnce(u64) -> u64,
    catch_console: impl FnOnce(u64) -> u64,
    finally_target_refresh: impl FnOnce(u64),
) {
    // JS: download.cancel().catch(() => {}); — the cancel leg
    // then the EMPTY catch attach (the result discards).
    let cancelled = cancel(download);
    catch_noop(cancelled);
    // JS: download.removePartialData().catch(console.error)
    //   .finally(() => download.target.refresh());
    let removed = remove_partial(download);
    let chained = catch_console(removed);
    finally_target_refresh(chained);
}

// --- Q1566: openDownload (ZenLibraryDownloadsSection.mjs:445) ---

/// Clean-room port: the open action (`#openDownload(download)`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:445-450`,
/// Q1566 — size 6): the `!this.#hasFile(download)` FALSY guard
/// (early return — guard leg ONLY) + the `lazy.DownloadsCommon
/// .openDownload(download, { openWhere: "tab" })` leg — the
/// VERBATIM options literal: the port-side «tab» string flows
/// through the seam as the ARGUMENT (the key `openWhere` is
/// documented host-side — the B237 log-template precedent). The
/// leading-`#` convention is DROPPED (B171). Legs: 1 (guard
/// -false: has) / 2 (guard-true: has+open) (probe b240_probe.js
/// P4 witnesses).
pub fn open_download(
    download: u64,
    has_file: impl FnOnce(u64) -> bool,
    open: impl FnOnce(u64, &str),
) {
    // JS: if (!this.#hasFile(download)) { return; }
    if !has_file(download) {
        return;
    }
    // JS: lazy.DownloadsCommon.openDownload(download, { openWhere: "tab" });
    // — the «tab» literal rides the seam as the argument.
    open(download, "tab");
}

// --- Q1569: deleteDownloadFile (ZenLibraryDownloadsSection.mjs:473) ---

/// Clean-room port: the delete-files action (`#deleteDownloadFile
/// (download)`, `src/zen/library/sections/ZenLibraryDownloads
/// Section.mjs:473-478`, Q1569 — size 6): the
/// `lazy.DownloadsCommon.deleteDownloadFiles(download, lazy.
/// DownloadsViewUI.clearHistoryOnDelete)` leg — the ambient flag
/// `clearHistoryOnDelete` rides as a PLAIN value (the
/// serialize_tab plain-read precedent — a value, NOT a leg; the
/// JS left-to-right argument order carries it INTO the delete
/// call) + the `.catch(console.error)` attach (the ambient
/// rejection handler — host-side). Legs: 2 in the EXACT order
/// (delete→catch) (probe b240_probe.js P5 witnesses). The
/// leading-`#` convention is DROPPED (B171).
pub fn delete_download_file(
    download: u64,
    clear_history_on_delete: bool,
    delete_files: impl FnOnce(u64, bool) -> u64,
    catch_console: impl FnOnce(u64),
) {
    // JS: lazy.DownloadsCommon.deleteDownloadFiles(download,
    //   lazy.DownloadsViewUI.clearHistoryOnDelete) — the flag
    // is a PLAIN read (a value).
    let pending = delete_files(download, clear_history_on_delete);
    // JS: .catch(console.error) — the ambient handler.
    catch_console(pending);
}

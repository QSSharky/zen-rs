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

// --- B399: computeVisible (decision B5 — QUESTIONS.md:877;
// --- ZenLibraryDownloadsSection.mjs:259) ---

/// Clean-room port: the downloads-visibility core
/// (`#computeVisible()` —
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:259-279`,
/// Q1553 — size 21, SYNC, PRIVATE method — the leading-`#` marker
/// DROPS, B171 precedent): the REVERSE-order filter walk (newest
/// first) with the THREE guards + the limit cap. DECISION B5
/// (утренний разбор 2026-12-20 — QUESTIONS.md:877): host-extract
/// пары — (1) the TWO zero-arity DONE sibling ports ride as BARE
/// seams (`impl FnOnce()`: the active_types Q1551 port downloads.rs:148
/// and the when_cutoff Q1552 port downloads.rs:522 — the CONVENTIONS
/// §2 same-module DONE-call convention — EXACTLY ONE call each,
/// BEFORE the loop); (2) the per-download legs ride the host-wired
/// `&dyn Fn` closures (the B397 multi-call house pattern) —
/// file_type (the Q1550 DONE port downloads.rs:140 adapter) +
/// end_time (the `download.endTime` member extraction — the
/// matches_query source_url-parameter precedent: the member reads
/// ride the host adapters) + matches_query (the Q1549 DONE port
/// downloads_lifecycle.rs:271 adapter); (3) the downloads list =
/// the GENERIC OPAQUE pass-through (the B350 SpeedTextArgs
/// precedent — the port NEVER inspects the element: forward into
/// the seams + push into the result; `D: Clone` — the Rust-
/// ownership model of the JS reference push, RECORDED);
/// (4) search_query rides `&str` — the falsy "" = the JS
/// undefined/"" falsy legs (the host maps undefined/null -> "").
/// DOMAIN (RECORDED): (a) the cutoff TRUTHINESS — the JS
/// `cutoff &&` leg: 0.0/-0.0/NaN FALSY (the guard inactive),
/// ±Infinity/negative TRUTHY (the when_cutoff port f64 edge model
/// — its doc: «NaN falsy, ±Infinity truthy»; the Rust form
/// `cutoff != 0.0 && !cutoff.is_nan()` — the -0.0 == 0.0 equality
/// covers the -0.0 falsy leg); (b) the endTime comparison
/// `!(end >= cutoff)` — the NaN endTime -> comparison false ->
/// SKIP; the host maps the undefined endTime -> NaN (the
/// comparison false -> SKIP — the JS undefined leg); (c) the
/// limit — usize (the JS PAGE_SIZE growth domain — the host).
/// QUIRKS (probe b399_probe.js 15/15 — Node host-language
/// reimplementation): (1) the REVERSE iteration — the visible
/// list = newest-first (CV1); (2) the && SHORT-CIRCUIT legs —
/// types empty -> the file_type seam NEVER runs (CV2); cutoff
/// falsy -> the end_time seam NEVER runs (CV12b); (3) the query
/// guard — the empty query -> the matches_query seam NEVER runs
/// (CV9); (4) the per-download seam call ORDER: file_type ->
/// end_time -> matches_query (CV12); (5) the limit PUSH-THEN-
/// CHECK quirk (CV11: limit 0/-1 -> ONE item — the break fires
/// AFTER the first push; 1 -> 1; 2 -> 2; VERBATIM >= comparison);
/// (6) the BARE seams run EXACTLY ONCE each even for the EMPTY
/// list (CV13 — they precede the loop); (7) the fileType None leg
/// with types non-empty -> SKIP (CV4 — the JS includes(undefined) =
/// false). The real caller (name-only citation — B348): the
/// section render leg (the #visible cache — :137-140 pagination).
#[allow(clippy::too_many_arguments)]
// JS mirror: the `!(end >= cutoff)` negated comparison is the VERBATIM
// JS shape (`!(download.endTime >= cutoff)` — :268); rewriting to
// `end < cutoff` would BREAK the NaN leg (QUIRK: NaN endTime must
// SKIP — JS `NaN >= cutoff` = false -> `!false` = continue; Rust
// `NaN < cutoff` = false would PASS). Point-allow house rule
// (CONVENTIONS §2 — the too_many_arguments B090/B398 pattern).
#[allow(clippy::neg_cmp_op_on_partial_ord)]
#[must_use]
pub fn compute_visible<D: Clone>(
    downloads: &[D],
    limit: usize,
    search_query: &str,
    active_types: impl FnOnce() -> Vec<String>,
    when_cutoff: impl FnOnce() -> f64,
    file_type: &dyn Fn(&D) -> Option<String>,
    end_time: &dyn Fn(&D) -> f64,
    matches_query: &dyn Fn(&D) -> bool,
) -> Vec<D> {
    // JS: const visible = [];
    let mut visible: Vec<D> = Vec::new();
    // JS: const types = this.#activeTypes(); — the BARE seam (the
    //     DONE active_types Q1551 port; EXACTLY ONE call).
    let types = active_types();
    // JS: const cutoff = this.#whenCutoff(); — the BARE seam (the
    //     DONE when_cutoff Q1552 port; EXACTLY ONE call).
    let cutoff = when_cutoff();
    // JS: for (let i = this.#downloads.length - 1; i >= 0; i--) —
    //     the REVERSE iteration (newest first — probe CV1).
    for i in (0..downloads.len()).rev() {
        let download = &downloads[i];
        // JS: if (types.length && !types.includes(this.#fileType(download)))
        //     { continue; } — the && SHORT-CIRCUIT: types empty ->
        //     the file_type seam NEVER runs (probe CV2).
        if !types.is_empty() {
            // JS: this.#fileType(download) — ONE call per download.
            let file_type_value = file_type(download);
            // JS: !types.includes(...) — the None leg: the JS
            //     includes(undefined) = false -> SKIP (probe CV4).
            if !types
                .iter()
                .any(|t| file_type_value.as_deref() == Some(t.as_str()))
            {
                continue;
            }
        }
        // JS: if (cutoff && !(download.endTime >= cutoff)) {
        //     continue; } — the && SHORT-CIRCUIT: cutoff falsy
        //     (0.0/-0.0/NaN) -> the end_time seam NEVER runs
        //     (probe CV12b); the JS f64 truthiness rides the
        //     `!= 0.0 && !is_nan()` form (the domain note (a)).
        if cutoff != 0.0 && !cutoff.is_nan() {
            // JS: download.endTime — the host-extracted member
            //     (the undefined -> NaN mapping — the domain note (b)).
            let end = end_time(download);
            // JS: !(end >= cutoff) — the NaN endTime -> comparison
            //     false -> !false -> SKIP (the JS undefined leg).
            if !(end >= cutoff) {
                continue;
            }
        }
        // JS: if (!this.searchQuery || this.#matchesQuery(download)) {
        // — the || SHORT-CIRCUIT: the empty query -> the
        //   matches_query seam NEVER runs (probe CV9).
        if search_query.is_empty() || matches_query(download) {
            // JS: visible.push(download); — the reference push =
            //     the Rust clone model (D: Clone — RECORDED).
            visible.push(download.clone());
            // JS: if (visible.length >= this.#limit) { break; } —
            //     the PUSH-THEN-CHECK order: limit=0 answers ONE
            //     item (probe CV11 — QUIRK).
            if visible.len() >= limit {
                break;
            }
        }
    }
    // JS: return visible;
    visible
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

// ---------------------------------------------------------------------------
// B334 (2026-12-19): the Actions-section trio — #copyFile
// (:452-467, Q1567), #isActionEnabled (:501-524, Q1571) and
// #doAction (:526-556, Q1572) — the continuation of the B240
// Actions quintuplet (:395-478). Cohesion: doAction DISPATCHES to
// copyFile (the case "copy" — :531-533, the in-cluster edge);
// isActionEnabled and doAction are SIBLING dispatchers over the
// SAME action vocabulary (buildMenu Q1574 consumes both — its own
// binary, x3-name collision + the DOM-write deferral); the
// isActionShown sibling (Q1570) shares the vocabulary too.
// Clean-room; no original code copied.
// ---------------------------------------------------------------------------

/// Original `FILE_MIME`, `ZenLibraryDownloadsSection.mjs:51`
/// (`const FILE_MIME = "application/x-moz-file";`) — VERBATIM; the
/// downloads-section file-mime constant (the ported-constant
/// precedent — `search::PAGE_SIZE`).
pub const FILE_MIME: &str = "application/x-moz-file";

// --- Q1571: isActionEnabled (ZenLibraryDownloadsSection.mjs:501) ---

/// The `source` member's observed surface at the
/// action-enabled position: the `isDataURICleared` member only
/// (`:512`). DISTINCT from the fileName-position `DownloadSourceState`
/// (the `source.url` sub-member — the B037 member-selection
/// precedent: each position carries ONLY what its body reads).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadSourceUriState {
    /// The `source.isDataURICleared` member (`:512`).
    pub is_data_uri_cleared: bool,
}

/// The download-row member-selection surface at the
/// action-enabled position: the THREE flat members
/// `#isActionEnabled` reads — `hasPartialData` (`:504`/`:519`),
/// `error` (`:504`/`:506`) and `stopped` (`:518`) — plus the
/// nested `source.isDataURICleared` (`:512`). All members fold to
/// bool (the B014 `!!`-projection precedent — the observed bools);
/// the other observed members of the download object are not
/// carried here (the B035/B037 precedent).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadsActionEnabledState {
    /// The `hasPartialData` member (`:504`/`:519`).
    pub has_partial_data: bool,
    /// The `error` member (`:504`/`:506`).
    pub error: bool,
    /// The `stopped` member (`:518`).
    pub stopped: bool,
    /// The `source` member — its `isDataURICleared` sub-member
    /// (`:512`).
    pub source: DownloadSourceUriState,
}

/// Clean-room port: the action-enabled gate (`#isActionEnabled
/// (action, download)`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:501-524`,
/// Q1571 — size 24): the EIGHT-case switch over the action string —
/// the SIBLING dispatcher of the ported `is_action_shown` (Q1570 —
/// `ZenLibraryDownloadsSection.mjs:489`, the downloads_lifecycle.rs
/// port — same action vocabulary, adjacent position). The
/// open/copy/show labels SHARE one body (the JS fall-through case
/// group — probe E3); the pause case is the `&&` conjunction
/// hasPartialData-then-error (E1); the resume case the negated
/// error (E2); the copy-link case the negated nested
/// source.isDataURICleared (E4); the delete case the `||`
/// short-circuit chain hasFile → !stopped → hasPartialData
/// (left-to-right — E6); the DEFAULT answers TRUE for ANY
/// unknown/empty action with ZERO legs (E7). Legs: the in-family
/// `#hasFile` (Q1546 — via seam, the B233/B238 convention) fires
/// ONLY on open/copy/show/delete (E8); the `lazy.isBlocked` FFI
/// leg (host-side lazy entry) fires ONLY on unblock (E5). The
/// member carrier folds the four observed members (the B037
/// member-selection precedent). The leading-`#` private convention
/// is DROPPED (the B171 precedent). Pins from probe b334_probe.js
/// 50/50 (Node host-language reimplementation; NOT original-code
/// runs).
#[must_use]
pub fn is_action_enabled(
    action: &str,
    download: u64,
    state: DownloadsActionEnabledState,
    has_file: impl FnOnce(u64) -> bool,
    is_blocked: impl FnOnce(u64) -> bool,
) -> bool {
    // JS: switch (action) { ... } — the eight-case gate.
    match action {
        // JS :503-504 — case "pause": the && conjunction.
        "pause" => state.has_partial_data && !state.error,
        // JS :505-506 — case "resume": the negated error.
        "resume" => !state.error,
        // JS :507-510 — the open/copy/show fall-through group:
        // ONE shared body — the in-family hasFile via seam.
        "open" | "copy" | "show" => has_file(download),
        // JS :511-512 — case "copy-link": the nested member negated.
        "copy-link" => !state.source.is_data_uri_cleared,
        // JS :513-514 — case "unblock": the lazy FFI via seam.
        "unblock" => is_blocked(download),
        // JS :515-520 — case "delete": the || chain
        // (left-to-right short-circuit).
        "delete" => has_file(download) || !state.stopped || state.has_partial_data,
        // JS :521-522 — default: TRUE, zero legs.
        _ => true,
    }
}

// --- Q1572: doAction (ZenLibraryDownloadsSection.mjs:526) ---

/// The doAction seam carrier: the NINE branch legs (each case
/// fires AT MOST ONE branch — the JS switch is exclusive) + the
/// SHARED pause/resume catch attach. Boxed (the VersionKeyListener
/// precedent — the branch count exceeds the flat-parameter
/// threshold); each closure owns its recorder (the B333
/// Rc/RefCell lesson — the legs witness independently).
pub struct DoActionSeams {
    /// case "open" (`:528-530`) — the in-family Q1566 port via seam
    /// (the B233/B238 convention).
    pub open_download: Box<dyn FnOnce(u64)>,
    /// case "copy" (`:531-533`) — the IN-CLUSTER Q1567 port via
    /// seam (the same-batch sibling — the cluster edge).
    pub copy_file: Box<dyn FnOnce(u64)>,
    /// case "copy-link" (`:534-536`) — the
    /// `lazy.DownloadsCommon.copyDownloadLink` FFI delegate.
    pub copy_download_link: Box<dyn FnOnce(u64)>,
    /// case "show" (`:537-539`) — the in-family Q1561 port via seam.
    pub show_in_folder: Box<dyn FnOnce(u64)>,
    /// case "pause" (`:540-542`) leg 1 — the `download.cancel()`
    /// call (the B239 async convention — the Promise wrapper is
    /// host-side; the chain rides as the leg sequence).
    pub cancel: Box<dyn FnOnce(u64) -> u64>,
    /// the pause/resume SHARED attach — the `.catch(console.error)`
    /// (the ambient handler is host-side; the ATTACH is the leg —
    /// the B239 cancel_download precedent).
    pub catch_console: Box<dyn FnOnce(u64)>,
    /// case "resume" (`:543-545`) leg 1 — the `download.start()`
    /// call (the same B239 chain modeling).
    pub start: Box<dyn FnOnce(u64) -> u64>,
    /// case "unblock" (`:546-548`) — the
    /// `lazy.confirmUnblock(download, window, ...)` FFI delegate:
    /// the download + window handles ride; the THIRD argument
    /// (`this.#openDownload.bind(this)` — the bound identity) is
    /// host-side wired (the bind identity belongs to the host
    /// runtime; the port's open_download leg IS that identity —
    /// the B233 host-resolved convention).
    pub confirm_unblock: Box<dyn FnOnce(u64, u64)>,
    /// case "hide" (`:549-551`) — the in-family Q1568 port via seam.
    pub hide_download: Box<dyn FnOnce(u64)>,
    /// case "delete" (`:552-554`) — the in-family Q1569 port via
    /// seam.
    pub delete_download_file: Box<dyn FnOnce(u64)>,
}

/// Clean-room port: the action executor (`#doAction(action,
/// download)`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:526-556`,
/// Q1572 — size 31): the NINE-case switch dispatch — NO default
/// arm (an unknown/empty action fires ZERO legs — probe DA10).
/// Each case delegates to ONE leg: the four in-family DONE ports
/// (openDownload Q1566 / showInFolder Q1561 / hideDownload Q1568 /
/// deleteDownloadFile Q1569 — via seam, the B233/B238 convention),
/// the IN-CLUSTER copyFile (Q1567 — the same-batch sibling, the
/// cluster edge :531-533), the copyDownloadLink FFI delegate, the
/// unblock confirmUnblock delegate (download + window; the bound
/// openDownload third argument host-side wired) and the TWO async
/// chains modelled as leg sequences (the B239 convention —
/// cancel/start leg THEN the shared catch attach leg; probe DA5/
/// DA6 — the attach fires EXACTLY ONCE per call, the branches are
/// exclusive — DA7b). The `window` handle (the element window —
/// the DOM global) rides the unblock leg. The leading-`#` private
/// convention is DROPPED (the B171 precedent). CONSUMERS:
/// buildMenu (Q1574 — its own binary: the x3-name collision +
/// the DOM-write deferral) and onRowClick (Q1564 — x2 collision).
/// Pins from probe b334_probe.js 50/50 (Node host-language
/// reimplementation; NOT original-code runs).
pub fn do_action(action: &str, download: u64, window: u64, seams: DoActionSeams) {
    // JS: switch (action) { ... } — the nine exclusive cases.
    match action {
        // JS :528-530 — case "open".
        "open" => (seams.open_download)(download),
        // JS :531-533 — case "copy" — the in-cluster Q1567 leg.
        "copy" => (seams.copy_file)(download),
        // JS :534-536 — case "copy-link".
        "copy-link" => (seams.copy_download_link)(download),
        // JS :537-539 — case "show".
        "show" => (seams.show_in_folder)(download),
        // JS :540-542 — case "pause": the cancel leg THEN the
        // shared catch attach (the B239 chain modeling).
        "pause" => {
            let cancelled = (seams.cancel)(download);
            (seams.catch_console)(cancelled);
        }
        // JS :543-545 — case "resume": the start leg THEN the
        // shared catch attach.
        "resume" => {
            let started = (seams.start)(download);
            (seams.catch_console)(started);
        }
        // JS :546-548 — case "unblock": the delegate with the
        // download + window handles (the bound callback host-side).
        "unblock" => (seams.confirm_unblock)(download, window),
        // JS :549-551 — case "hide".
        "hide" => (seams.hide_download)(download),
        // JS :552-554 — case "delete".
        "delete" => (seams.delete_download_file)(download),
        // NO default arm — the unknown action falls through.
        _ => {}
    }
}

// --- Q1567: copyFile (ZenLibraryDownloadsSection.mjs:452) ---

/// The flavor-leg alias — the clippy type_complexity factoring
/// (the UpdateCheckSeams type-alias precedent).
type AddDataFlavorLeg = Box<dyn FnOnce(u64, &str)>;
/// The data-leg alias — the clippy type_complexity factoring.
type SetTransferDataLeg = Box<dyn FnOnce(u64, &str, u64)>;

/// The copyFile seam carrier: the guard + the FIVE-leg XPCOM
/// transferable chain + the in-family file leg. Boxed (the
/// VersionKeyListener precedent — the leg count exceeds the flat-
/// parameter threshold).
pub struct CopyFileSeams {
    /// the guard — the in-family Q1546 port via seam (the
    /// show_in_folder B240 precedent).
    pub has_file: Box<dyn FnOnce(u64) -> bool>,
    /// the Cc create leg — the VERBATIM contract id rides as the
    /// ARGUMENT (the fetch_font_list B209 precedent; the
    /// `Ci.nsITransferable` interface is a type-level host detail).
    pub create_transferable: Box<dyn FnOnce(&str) -> u64>,
    /// the init leg — (transferable, load_context): the
    /// `window.docShell.QueryInterface(Ci.nsILoadContext)` chain
    /// is host-resolved (the DOM read + the FFI QI) and rides as
    /// the resolved handle input.
    pub init_transferable: Box<dyn FnOnce(u64, u64)>,
    /// the flavor leg — (transferable, FILE_MIME): the ported
    /// constant rides VERBATIM as the argument.
    pub add_data_flavor: AddDataFlavorLeg,
    /// the `#file` leg — the in-family Q1547 port via seam (the
    /// show_in_folder B240 convention — the argument evaluates
    /// BEFORE the set leg, JS left-to-right).
    pub file: Box<dyn FnOnce(u64) -> u64>,
    /// the data leg — (transferable, FILE_MIME, file handle).
    pub set_transfer_data: SetTransferDataLeg,
    /// the clipboard leg — the transferable handle; the TWO other
    /// setData arguments (the `null` transfer-flags slot and the
    /// `Services.clipboard.kGlobalClipboard` ambient constant)
    /// are host-side (the B233 convention).
    pub set_clipboard_data: Box<dyn FnOnce(u64)>,
}

/// Clean-room port: the copy-file action (`#copyFile(download)`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:452-467`,
/// Q1567 — size 16): the `!this.#hasFile(download)` FALSY guard
/// (guard-false → the guard leg ONLY — probe CF1) + the FIVE-leg
/// XPCOM transferable chain: the Cc create with the VERBATIM
/// contract id «@mozilla.org/widget/transferable;1» (the
/// fetch_font_list B209 precedent — the id literal is port-owned
/// and rides the seam as the argument; CF3), the init with the
/// host-resolved load context (CF7), the addDataFlavor with the
/// ported FILE_MIME constant VERBATIM (CF4 — the constant rides
/// BOTH the flavor and the data legs), the in-family `#file` leg
/// (the argument evaluates FIRST — CF5, the show_in_folder B240
/// convention) and the final clipboard setData (the null +
/// kGlobalClipboard arguments host-side). The transferable handle
/// threads through every leg after the create (CF6). The
/// leading-`#` private convention is DROPPED (the B171 precedent).
/// CONSUMER: the doAction case "copy" (Q1572 — the in-cluster
/// edge, same batch). Pins from probe b334_probe.js 50/50 (Node
/// host-language reimplementation; NOT original-code runs).
pub fn copy_file(download: u64, load_context: u64, seams: CopyFileSeams) {
    // JS: if (!this.#hasFile(download)) { return; } — the guard
    // leg (the in-family Q1546 port rides the seam).
    let has = (seams.has_file)(download);
    if !has {
        return;
    }
    // JS: const transferable = Cc["@mozilla.org/widget/
    //   transferable;1"].createInstance(Ci.nsITransferable);
    // — the VERBATIM contract id (semicolon + trailing 1).
    let transferable = (seams.create_transferable)("@mozilla.org/widget/transferable;1");
    // JS: transferable.init(window.docShell.QueryInterface
    //   (Ci.nsILoadContext)); — the chain is host-resolved.
    (seams.init_transferable)(transferable, load_context);
    // JS: transferable.addDataFlavor(FILE_MIME); — the ported
    // constant rides VERBATIM.
    (seams.add_data_flavor)(transferable, FILE_MIME);
    // JS: transferable.setTransferData(FILE_MIME, this.#file
    //   (download)); — the file leg FIRST (the argument), then
    // the set leg.
    let file_handle = (seams.file)(download);
    (seams.set_transfer_data)(transferable, FILE_MIME, file_handle);
    // JS: Services.clipboard.setData(transferable, null,
    //   Services.clipboard.kGlobalClipboard); — the null slot +
    // the ambient constant are host-side.
    (seams.set_clipboard_data)(transferable);
}

// --- B343: the render* template family (decision 6 — QUESTIONS.md:205) ---
//
// Solution 6 (resolved 2026-12-17, carried into B343): the lit-html
// template = data-contract — the render port builds the port-owned
// descriptor (tag/attrs/children; the part-bindings ride the seams as
// opaque handles — the Draft B243 port-owned precedent); the HOST wires
// lit-html. The FIRST tag/attrs/children descriptor in the repo — this
// family anchors it. The download target rides as the opaque u64 handle
// (the B238 route-handle precedent); the real ports behind the hooks are
// in-module (cancel_download Q1565 / show_in_folder Q1561 /
// opens_when_done Q1562).

/// Port-owned descriptor node (decision 6): the template tree as data —
/// the HOST wires lit-html (the port never builds DOM). `Element`
/// carries the tag + the attrs in INSERTION order (the template
/// attribute order — the mirror keeps it) + the children; `Text` is an
/// interpolation result riding verbatim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RenderNode {
    /// Element: tag + attrs (name, value — insertion order) + children.
    Element {
        /// The tag name (VERBATIM — the B227 constant precedent).
        tag: &'static str,
        /// The attrs in template order; the values are the interpolated
        /// strings (the static literals VERBATIM).
        attrs: Vec<(&'static str, String)>,
        /// The children in template order (empty for a void element).
        children: Vec<RenderNode>,
    },
    /// A text node — the interpolation result (rides verbatim).
    Text(String),
}

/// Recorded `@click` binding (decision 6: part-binding via the seam —
/// the opaque handle; the HOST wires lit-html + the real port). The
/// handler body records its legs IN ORDER: `[event.stopPropagation(),
/// hook(download)]` (both button templates — :683-686 / :702-705).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ClickBinding {
    /// Leg 1 — `event.stopPropagation()` (the event object is host-side;
    /// recorded as the always-true leg).
    pub stop_propagation: bool,
    /// Leg 2 — the hook target: the download handle rides VERBATIM (the
    /// B238 opaque u64; the host wires `cancel_download` (Q1565) /
    /// `show_in_folder` (Q1561)).
    pub hook_target: u64,
}

/// A toolbar-button render result: the descriptor tree + the recorded
/// `@click` binding (the two button templates of the family —
/// renderCancelButton / renderShowButton).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ButtonRender {
    /// The descriptor tree (the toolbarbutton + the img child).
    pub node: RenderNode,
    /// The recorded click binding (leg order pinned).
    pub click: ClickBinding,
}

/// The SHOW_IN_FOLDER_ICON constant (:46-49) — the platform conditional
/// (`AppConstants.platform === "macosx"`): the port carries BOTH
/// VERBATIM literals (the B227/B308 precedent) + the platform rides as
/// the host-extracted `is_macos` bool (the AppConstants FFI is
/// host-side). Variant (a) — the macOS icon.
pub const SHOW_IN_FOLDER_ICON_MACOS: &str = "chrome://browser/skin/zen-icons/search-glass.svg";
/// Variant (b) — the other-platform icon.
pub const SHOW_IN_FOLDER_ICON_OTHER: &str = "chrome://browser/skin/zen-icons/folder.svg";

/// Clean-room port: the row subtitle template (`#renderSubtitle(download)`
/// — `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:634-654`,
/// Q1577 — size 21, SYNC, PRIVATE): the statusNode branch —
/// `opensWhenDone(download)` TRUE → the l10n span (class + data-l10n-id
/// VERBATIM, NO text child); FALSE → the text span carrying
/// `statusText(download)` (the NS Q1560 leg — the recorded-call seam,
/// B232); then the root span (class VERBATIM) with the TWO children in
/// template order: the statusNode + the url span carrying
/// `formatUrl(download.source.url)` (the NS Q1548 leg — the seam takes
/// the host-extracted `source_url`; the url string is the recorded
/// argument — the host-extract convention). The in-family `opensWhenDone`
/// (Q1562 — the real port) rides as the recorded-call seam (the B243
/// in-family-leg precedent). The legs IN ORDER: opens_when_done (always)
/// → status_text (FALSE branch ONLY) → format_url (always). Decision 6:
/// the port builds the port-owned descriptor; the host wires lit-html.
/// The leading-`#` dropped (B171). Probe b343_probe.js RS1-RS6.
#[must_use]
pub fn render_subtitle(
    download: u64,
    source_url: &str,
    opens_when_done: impl FnOnce(u64) -> bool,
    status_text: impl FnOnce(u64) -> String,
    format_url: impl FnOnce(&str) -> String,
) -> RenderNode {
    // JS: if (this.#opensWhenDone(download)) { statusNode = html`<span
    //     class="zen-library-download-status"
    //     data-l10n-id="library-downloads-open-when-done"></span>`; }
    // — the in-family leg (Q1562) via the recorded-call seam (B243).
    let status_node = if opens_when_done(download) {
        RenderNode::Element {
            tag: "span",
            attrs: vec![
                ("class", "zen-library-download-status".to_string()),
                (
                    "data-l10n-id",
                    "library-downloads-open-when-done".to_string(),
                ),
            ],
            children: vec![],
        }
    } else {
        // JS: statusNode = html`<span class="zen-library-download-status"
        //     >${this.#statusText(download)}</span>`; — the NS Q1560 leg.
        RenderNode::Element {
            tag: "span",
            attrs: vec![("class", "zen-library-download-status".to_string())],
            children: vec![RenderNode::Text(status_text(download))],
        }
    };
    // JS: return html`<span class="zen-library-row-subtitle">${statusNode}
    //     <span class="zen-library-download-url"
    //       >${this.#formatUrl(download.source.url)}</span></span>`;
    RenderNode::Element {
        tag: "span",
        attrs: vec![("class", "zen-library-row-subtitle".to_string())],
        children: vec![
            status_node,
            RenderNode::Element {
                tag: "span",
                attrs: vec![("class", "zen-library-download-url".to_string())],
                children: vec![RenderNode::Text(format_url(source_url))],
            },
        ],
    }
}

/// Clean-room port: the progress-ring template (`#renderProgressRing(download)`
/// — `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:662-676`,
/// Q1578 — size 16, SYNC, PRIVATE): the dash arithmetic —
/// `download.hasProgress ? Math.round(download.progress) : 25` — the
/// host-extracted pair (the download fields ride as params — the
/// host-extract convention); then the STATIC svg tree (the class/
/// viewBox/cx/cy/r/pathLength literals VERBATIM — the B227 precedent)
/// with the `style="stroke-dasharray: {dash} 100"` interpolation. DASH
/// QUIRK (the language divergence — the B342 trim-divergence precedent:
/// mirror via the Rust set + QUIRK note): JS `Math.round` breaks halves
/// toward +Infinity (Math.round(-0.5) = -0 → String "0";
/// Math.round(-1.5) = -1); the Rust `.round()` breaks away-from-zero
/// (-0.5 → -1, -1.5 → -2) — the divergence at NEGATIVE halves only
/// (progress is non-negative in practice — probe RP3/RP4 pin both
/// sides). The interpolation formats the f64 as JS `String(integer)`
/// ("50" not "50.0"; NaN → "NaN" — the Rust Display mirrors). The
/// leading-`#` dropped (B171). Probe b343_probe.js RP1-RP8.
#[must_use]
pub fn render_progress_ring(has_progress: bool, progress: f64) -> RenderNode {
    // JS: const dash = download.hasProgress ? Math.round(download.progress) : 25;
    // — the DASH QUIRK (the Rust .round() set — the note above).
    let dash = if has_progress { progress.round() } else { 25.0 };
    // JS: return html`<svg class="zen-library-row-progress" viewBox="0 0 32 32">
    //     <circle class="zen-library-row-progress-track" cx="16" cy="16" r="14" />
    //     <circle class="zen-library-row-progress-arc" cx="16" cy="16" r="14"
    //       pathLength="100" style="stroke-dasharray: ${dash} 100" /></svg>`;
    RenderNode::Element {
        tag: "svg",
        attrs: vec![
            ("class", "zen-library-row-progress".to_string()),
            ("viewBox", "0 0 32 32".to_string()),
        ],
        children: vec![
            RenderNode::Element {
                tag: "circle",
                attrs: vec![
                    ("class", "zen-library-row-progress-track".to_string()),
                    ("cx", "16".to_string()),
                    ("cy", "16".to_string()),
                    ("r", "14".to_string()),
                ],
                children: vec![],
            },
            RenderNode::Element {
                tag: "circle",
                attrs: vec![
                    ("class", "zen-library-row-progress-arc".to_string()),
                    ("cx", "16".to_string()),
                    ("cy", "16".to_string()),
                    ("r", "14".to_string()),
                    ("pathLength", "100".to_string()),
                    ("style", format!("stroke-dasharray: {} 100", dash)),
                ],
                children: vec![],
            },
        ],
    }
}

/// Clean-room port: the cancel-button template (`#renderCancelButton(download)`
/// — `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:679-696`,
/// Q1579 — size 18, SYNC, PRIVATE): the toolbarbutton (class +
/// data-l10n-id VERBATIM — the B227 precedent) + the img child (class/
/// src close.svg/alt-empty VERBATIM) + the recorded `@click` binding —
/// the handler legs IN ORDER: `[event.stopPropagation(),
/// cancelDownload(download)]` (the real port Q1565 — the host wires it;
/// the target rides as the opaque u64 handle — the B238 precedent;
/// decision 6 part-binding via the seam). The leading-`#` dropped
/// (B171). Probe b343_probe.js RC1-RC4.
#[must_use]
pub fn render_cancel_button(download: u64) -> ButtonRender {
    // JS: return html`<toolbarbutton class="toolbarbutton-1"
    //     data-l10n-id="library-downloads-cancel-button"
    //     @click=${event => { event.stopPropagation();
    //       this.#cancelDownload(download); }}><img
    //     class="toolbarbutton-icon"
    //     src="chrome://browser/skin/zen-icons/close.svg" alt="" /></toolbarbutton>`;
    ButtonRender {
        node: RenderNode::Element {
            tag: "toolbarbutton",
            attrs: vec![
                ("class", "toolbarbutton-1".to_string()),
                (
                    "data-l10n-id",
                    "library-downloads-cancel-button".to_string(),
                ),
            ],
            children: vec![RenderNode::Element {
                tag: "img",
                attrs: vec![
                    ("class", "toolbarbutton-icon".to_string()),
                    (
                        "src",
                        "chrome://browser/skin/zen-icons/close.svg".to_string(),
                    ),
                    ("alt", String::new()),
                ],
                children: vec![],
            }],
        },
        click: ClickBinding {
            stop_propagation: true,
            hook_target: download,
        },
    }
}

/// Clean-room port: the show-button template (`#renderShowButton(download)`
/// — `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:698-711`,
/// Q1580 — size 14, SYNC, PRIVATE): the toolbarbutton (class +
/// data-l10n-id VERBATIM) + the img child (class/alt-empty VERBATIM;
/// the src rides the SHOW_IN_FOLDER_ICON platform conditional — :46-49:
/// macOS → search-glass.svg, other → folder.svg; the AppConstants
/// platform FFI rides as the host-extracted `is_macos` bool; BOTH
/// literals port-side VERBATIM — the B227/B308 precedent) + the
/// recorded `@click` binding (legs IN ORDER: `[event.stopPropagation(),
/// showInFolder(download)]` — the real port Q1561 — the host wires it;
/// the opaque u64 handle — B238). The leading-`#` dropped (B171).
/// Probe b343_probe.js RB1-RB6.
#[must_use]
pub fn render_show_button(download: u64, is_macos: bool) -> ButtonRender {
    // JS: src=${SHOW_IN_FOLDER_ICON} — the platform conditional (:46-49).
    let icon = if is_macos {
        SHOW_IN_FOLDER_ICON_MACOS
    } else {
        SHOW_IN_FOLDER_ICON_OTHER
    };
    // JS: return html`<toolbarbutton class="toolbarbutton-1"
    //     data-l10n-id="library-downloads-show-button"
    //     @click=${event => { event.stopPropagation();
    //       this.#showInFolder(download); }}><img
    //     class="toolbarbutton-icon" src=${SHOW_IN_FOLDER_ICON}
    //     alt="" /></toolbarbutton>`;
    ButtonRender {
        node: RenderNode::Element {
            tag: "toolbarbutton",
            attrs: vec![
                ("class", "toolbarbutton-1".to_string()),
                ("data-l10n-id", "library-downloads-show-button".to_string()),
            ],
            children: vec![RenderNode::Element {
                tag: "img",
                attrs: vec![
                    ("class", "toolbarbutton-icon".to_string()),
                    ("src", icon.to_string()),
                    ("alt", String::new()),
                ],
                children: vec![],
            }],
        },
        click: ClickBinding {
            stop_propagation: true,
            hook_target: download,
        },
    }
}

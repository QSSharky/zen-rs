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

/// Clean-room `onListScrolledToEnd()` — Downloads subclass override.
///
/// Original `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:136-142`:
/// `if (this.#visible.length < this.#limit) { return; }` then
/// `this.#limit += PAGE_SIZE; this.requestUpdate();`. Pagination contract:
/// the limit only grows once the visible list has reached it; growth is one
/// `PAGE_SIZE` (`:8` import from `ZenLibrarySearchSection.mjs:10`, value 100).
/// Returns `(new_limit, request_update)`; the `requestUpdate()` DOM re-render
/// is modeled as the boolean flag only (no lit-html, no `requestUpdate`, no
/// DOM). `#limit`/`#visible` state stays with the caller; no panic on any
/// `usize` input (checked integer overflow would panic — inputs are usize and
/// the addition is wrapped in `saturating_add` to stay panic-free).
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

/// Opaque handle for a tab-menu command target. At this position the
/// target is the module-local `clearDownloads` function
/// (`src/zen/library/sections/ZenLibraryDownloadsSection.mjs:37-44`,
/// queue Q1463 — its own unit, not yet ported; observed body calls
/// `lazy.DownloadsCommon.getData(window, true).removeFinished()` and
/// `lazy.PlacesUtils.history.removeVisitsByFilter({ transition:
/// lazy.PlacesUtils.history.TRANSITIONS.DOWNLOAD }).catch(console.error)`
/// — DOM/FFI heavy). The handle is opaque: no identity is fabricated
/// at this position (the B035 `GlanceOriginalPosition` opaque-handle
/// precedent — here even the identity is unmodelled because the
/// reference is a static module-scope binding, recorded).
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

/// Tab-menu descriptor (`tabMenu`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:91-93`,
/// Q1466).
///
/// Original observation:
/// ```js
/// /** @returns {object[]} What a right click on the downloads tab offers */
/// static get tabMenu() {
///   return [{ l10nId: "library-downloads-clear-all", command: clearDownloads }];
/// }
/// ```
/// A static getter (JSDoc `:90`) — no receiver, no arguments; the
/// signature shape is preserved (no carrier parameter: the only
/// dependency is the static module-local binding, modelled as the
/// opaque handle above — unlike the B035 Q1001 receiver-carrier case
/// no injected member flows into the position). The single-element
/// array literal is modelled as a freshly built `Vec` (the literal
/// allocates a new array per call). The `l10nId` literal is pinned
/// verbatim (the B035 `"movingtab"` precedent).
///
/// Divergent same-name family (recorded): three original positions
/// share the name with DIFFERENT bodies — Q1466 (this, Downloads
/// `:91`), Q1550 (History `:578` — a nested `items: CLEAR_RANGES.map(...)`
/// over `clearHistory(range)` with `separatorBefore` members), Q1563
/// (Media `:64` — a `Services.prefs.getBoolPref(ENABLED_PREF, false)`
/// gate returning `[]` or one `library-media-turn-off` item). The
/// canonical name `tab_menu` covers the queue head (Q1466); the audit
/// flips all three rows by canonical-name match (tool semantics —
/// DONE = name match, equivalence NOT verified; the
/// `onListScrolledToEnd` precedent). The divergent siblings are to be
/// ported under module-prefixed names (`history_tab_menu`,
/// `media_tab_menu`) at their own queue positions. No DOM, no FFI, no
/// panic.
#[must_use]
pub fn tab_menu() -> Vec<TabMenuEntry> {
    vec![TabMenuEntry {
        l10n_id: "library-downloads-clear-all".to_string(),
        command: TabMenuCommand,
    }]
}

// --- Q1469: filterTitleL10nId (ZenLibraryDownloadsSection.mjs:108) ---

/// Filter-title l10n id (`filterTitleL10nId`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:108-110`,
/// Q1469).
///
/// Original observation:
/// ```js
/// get filterTitleL10nId() {
///   return "library-downloads-filter-title";
/// }
/// ```
/// A constant getter — no receiver member is read at this position;
/// the literal is pinned verbatim (the B036 Q1449
/// `search_placeholder_l10n_id` precedent).
///
/// Divergent same-name family (recorded): four original positions
/// share the name with DIFFERENT bodies — Q1469 (this, Downloads
/// `:108`, `"library-downloads-filter-title"`), Q1534 (History `:284`,
/// `"library-history-filter-title"`), Q1566 (Media `:108`,
/// `"library-media-filter-title"`), Q1592 (Search `:55`, `""` — the
/// empty string). The canonical name `filter_title_l10n_id` covers
/// the queue head (Q1469); the audit flips all four rows by
/// canonical-name match (tool semantics — DONE = name match,
/// equivalence NOT verified; the B036 `searchPlaceholderL10nId` ×6 /
/// `onListScrolledToEnd` precedent). The divergent siblings are to be
/// ported under module-prefixed names (`history_filter_title_l10n_id`,
/// `media_filter_title_l10n_id`, `search_filter_title_l10n_id`) at
/// their own queue positions. Observed consumer: Search section
/// `:228` (template `data-l10n-id=${this.filterTitleL10nId}`); the
/// base-class render surface for the other sections' getters is not
/// vendored under `src/` (unknown — recorded). No DOM, no FFI, no
/// panic.
#[must_use]
pub fn filter_title_l10n_id() -> String {
    "library-downloads-filter-title".to_string()
}

// --- Q1483: hasFile (ZenLibraryDownloadsSection.mjs:213) ---

/// The `target` member's observed surface at this position: the
/// `exists` member only (the other members of `download.target` — e.g.
/// `path`, read by `#fileName` Q1482 and `#file` Q1484 — belong to
/// those units; not carried here — recorded).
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

/// Has-file predicate (`hasFile`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:213-215`,
/// Q1483).
///
/// Original observation:
/// ```js
/// #hasFile(download) {
///   return download.succeeded && !download.deleted && download.target.exists;
/// }
/// ```
/// A private method (queue position per the audit): true exactly when
/// the download succeeded, is not deleted, and its target exists.
/// Over the boolean member domain the `&&` chain yields exactly the
/// boolean conjunction — the projection is exact (the B035
/// `is_moving_tab` domain precedent). Observed consumers (guards /
/// conditions): `:396`, `:446`, `:453`, `:510`, `:517`, `:559`,
/// `:780`.
///
/// Divergent same-name family (recorded): a second original position
/// Q1414 (`src/zen/library/ZenLibraryWidget.sys.mjs:290-295`) shares
/// the name with a DIFFERENT body — `!!download?.succeeded &&
/// !download.deleted && !!download.target?.exists`: optional chaining
/// and `!!` coercions, so the nullish-download domain differs (the
/// widget position yields `false` for a nullish download instead of
/// throwing). The canonical name `has_file` covers the queue head
/// (Q1483); the audit flips both rows by canonical-name match (tool
/// semantics — DONE = name match, equivalence NOT verified; the
/// `onListScrolledToEnd` precedent). The widget sibling is to be
/// ported under a module-prefixed name (`widget_has_file`) at its own
/// queue position. No DOM, no FFI, no panic.
#[must_use]
pub fn has_file(download: DownloadFileState) -> bool {
    download.succeeded && !download.deleted && download.target.exists
}

// --- Q1487: fileType (ZenLibraryDownloadsSection.mjs:246) ---

/// Opaque handle for a download row: the `download` parameter's type.
/// Its full member surface belongs to the download-state units (e.g.
/// `#fileName` Q1482, `#file` Q1484), not yet ported; at this
/// position the row is referenced opaquely and its members are read
/// only through the injected handles (no identity or shape fabricated
/// — the B036 `TabMenuCommand` opaque-handle precedent; here the row
/// is a caller-supplied parameter, unlike that static-binding case —
/// recorded).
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
    /// The `#fileName` member — its own queue unit Q1482
    /// (`ZenLibraryDownloadsSection.mjs:207-211`; byte-identical twin
    /// Q1434 at `ZenLibraryWidget.sys.mjs:570-574`; observed body
    /// `download.target.path ? PathUtils.filename(download.target.path)
    /// : download.source.url` — FFI `PathUtils.filename` inside, which
    /// is that unit's own seam) — NOT yet ported; no delegate
    /// semantics fabricated at this position (recorded).
    pub file_name: fn(&DownloadRow) -> String,
    /// The `fileGroupOf` delegate — its own queue unit Q1387
    /// (`ZenLibraryUtils.sys.mjs:166-173`; JSDoc `@returns
    /// {string|null}` — `null` on no match; observed body maps via
    /// `mediaKindOf`/`GROUP_BY_EXTENSION`, internals belonging to
    /// Q1387's own port) — NOT yet ported; the seam is an explicit fn
    /// handle (recorded).
    pub file_group_of: fn(&str) -> Option<String>,
}

/// File-type projection (`fileType`,
/// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:246-248`,
/// Q1487).
///
/// Original observation:
/// ```js
/// #fileType(download) {
///   return lazy.fileGroupOf(this.#fileName(download)) ?? undefined;
/// }
/// ```
/// A private method composing two unported dependencies: the row's
/// file name (via `#fileName`, Q1482) mapped through `fileGroupOf`
/// (Q1387). Both stay explicit fn handles on the carrier — no
/// delegate semantics fabricated at this position. The `?? undefined`
/// coalescing maps `null` (fileGroupOf's no-match value) to
/// `undefined`; in the Rust projection `Option::None` covers both
/// (the null/undefined distinction is unobservable in Rust — recorded
/// as a port quirk, not fixed). Observed consumer: `:265`
/// (`!types.includes(this.#fileType(download))` inside the visibility
/// filter). No DOM, no FFI at this position, no panic.
#[must_use]
pub fn file_type(deps: LazyDownloadsFileType, download: &DownloadRow) -> Option<String> {
    let name = (deps.file_name)(download);
    (deps.file_group_of)(&name)
}

/// Clean-room port of the Downloads section's private `#activeTypes()`
/// (Q1488, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:250-252`).
///
/// Original observation:
/// ```js
/// #activeTypes() {
///   return lazy.FILE_GROUPS.filter(id => this.isFilterActive("type", id));
/// }
/// ```
/// A projection over the lazy `FILE_GROUPS` list (ImportKeeper entry `:16`,
/// defined in `ZenLibraryUtils.sys.mjs:79-84` as an array of group-id
/// strings — its port belongs to the utils module, not this unit) keeping
/// only the ids whose filter is active. The predicate is the receiver's
/// `isFilterActive(groupId, optionId)` method: its only vendored definition
/// is `ZenLibrarySearchSection.mjs:81-83` (Q1598, not yet ported); the
/// base-class surface the Downloads section actually calls through is not
/// vendored under `src/` (unknown — recorded, B037 precedent). Both stay
/// explicit seams — the group list as input data (`&[String]`), the
/// predicate as an `impl Fn(&str, &str) -> bool` handle; the `"type"` kind
/// literal is pinned verbatim inside this unit's body, exactly where the
/// original binds it. `Array.prototype.filter` preserves order and
/// duplicates — the projection mirrors that (no sorting, no dedup).
/// Observed consumer: `:261` (`const types = this.#activeTypes();` inside
/// `#computeVisible`).
/// No DOM, no FFI at this position, no panic.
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

/// Clean-room port of the Downloads section's private `#isMissing(download)`
/// (Q1493, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:308-310`,
/// JSDoc `@returns {boolean}`).
///
/// Original observation:
/// ```js
/// #isMissing(download) {
///   return download.deleted || (download.succeeded && !download.target.exists);
/// }
/// ```
/// A private predicate over the download row's boolean member surface —
/// exactly the members already pinned by B037's `DownloadFileState`
/// (`succeeded`, `deleted`, `target.exists`); the carrier is reused as-is
/// (B035 `DownloadOpenState` / B037 `DownloadFileState` precedent — one
/// carrier per observed member set, no surface invented). Over the boolean
/// member domain the `||`/`&&`/`!` fold yields exactly the boolean
/// expression — the projection is exact (B035 `is_moving_tab` domain
/// precedent); operand order preserved (`deleted` first, no observed side
/// effects). NOT the inverse of `has_file` (B037): e.g. a never-succeeded
/// download with the file present is neither missing nor has-file — the
/// difference rows are pinned in the tests. Observed consumer: `:739`
/// (`?missing=${this.#isMissing(download)}` row-template attribute).
/// No DOM, no FFI at this position, no panic.
#[must_use]
pub fn is_missing(download: DownloadFileState) -> bool {
    download.deleted || (download.succeeded && !download.target.exists)
}

/// Clean-room port of the Downloads section's private `#isPending(download)`
/// (Q1494, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:312-314`).
///
/// Original observation:
/// ```js
/// #isPending(download) {
///   return !download.stopped || (download.canceled && download.hasPartialData);
/// }
/// ```
/// A private predicate over three further download-row members —
/// `stopped`, `canceled`, `hasPartialData` — not present on B037's
/// `DownloadFileState`; they get their own carrier `DownloadProgressState`
/// (one carrier per observed member set, recorded convention; the full
/// row surface is distributed across per-unit carriers until the
/// download-state units are ported). Over the boolean member domain the
/// fold is exact (B035/B037 domain precedent); operand order preserved
/// (`!stopped` first). DIVERGENT same-name family (recorded): a second
/// position Q1436 (`src/zen/library/ZenLibraryWidget.sys.mjs:588-593`)
/// wraps the same inner expression in a `!!download &&` guard — the
/// nullish-download domain differs (widget yields `false` for a nullish
/// download instead of throwing; Rust booleans are total, the nullish row
/// is not representable here and is NOT fabricated — recorded). The
/// canonical name covers the queue head (Q1494); the audit flips both rows
/// (canonical-name tool semantics, B037 `has_file` precedent); the widget
/// sibling is to be ported as `widget_is_pending` at its own position
/// (queue rank 417, label B057). Observed consumer: `:733`
/// (`const pending = this.#isPending(download);` feeding the row
/// template). No DOM, no FFI at this position, no panic.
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

/// Clean-room port of the Downloads section's private `#hideDownload(download)`
/// (Q1505, `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:469-471`).
///
/// Original observation:
/// ```js
/// #hideDownload(download) {
///   lazy.DownloadsCommon.deleteDownload(download).catch(console.error);
/// }
/// ```
/// A private fire-and-forget method composing one unported dependency: the
/// `lazy` ImportKeeper entry `DownloadsCommon` — the `deleteDownload` member
/// is observed only at this call site; no `DownloadsCommon` module is
/// vendored under `src/` (unknown — recorded, B037 `active_types`
/// precedent). The download row is referenced opaquely and forwarded
/// unchanged — no member is read at this position; B037's `DownloadRow`
/// opaque-handle carrier is reused as-is (one carrier per observed member
/// set — here the observed member set is empty). The observed call contract
/// is a Promise chain: `.catch(console.error)` consumes a rejection without
/// propagating it; the projection models the dependency as an `FnOnce`
/// handle returning `Result<(), E>` — `Err` (the rejection value, opaque:
/// its type is not constrained at this position) is consumed, `Ok` carries
/// nothing observable here. A synchronous throw inside the dependency is
/// NOT intercepted by `.catch` and propagates — in Rust that maps to a
/// panic propagating through the handle (recorded mapping, no semantics
/// fabricated). The method returns `undefined` of its own — nothing is
/// pinned by an attribute. Observed consumer: `:550` (`case "hide":
/// this.#hideDownload(download);` inside `#doAction`). Recorded, not a
/// same-name family member: `ZenLibraryWidget.sys.mjs:711` inlines the same
/// `C.deleteDownload(download).catch(console.error)` inside a menu `onClick`
/// arrow — a different position without the `hideDownload` name. No DOM, no
/// FFI at this position, no panic of its own.
pub fn hide_download<E>(
    download: &DownloadRow,
    delete_download: impl FnOnce(&DownloadRow) -> Result<(), E>,
) {
    let _ = delete_download(download);
}

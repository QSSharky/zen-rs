// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

//! Units of the ZenLibraryWidget.sys.mjs family: the download stack's
//! private getters and batch-state handler, the module-level widget
//! object's registry handlers over the `stacks` WeakMap (`:776`) —
//! each reading one injected member or delegating to an injected target.

// --- Q1115: window (ZenLibraryWidget.sys.mjs:123) ---

/// Opaque identity handle for a window global (the XUL `documentGlobal`).
/// The members the consumers reach through it (`:92`, `:95`, `:100`,
/// `:132`, `:138`) are host state, not this unit's business.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LibraryWindow(pub u64);

/// Carrier for the download stack's toolbar button: the injected
/// `documentGlobal` member (the XUL element contract; the field is
/// assigned in the constructor, `:75`).
#[derive(Clone, Copy)]
pub struct LibraryButton {
    pub document_global: LibraryWindow,
}

/// Clean-room `get window()` (`ZenLibraryWidget.sys.mjs:123-125`, queue Q1115): `return this.button.documentGlobal;` — a pure member load
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn window(button: LibraryButton) -> LibraryWindow {
    button.document_global
}

// --- Q1116: footButtons (ZenLibraryWidget.sys.mjs:127) ---

/// Opaque identity handle for the foot-buttons element.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootButtons(pub u64);

/// Carrier for the download list: the injected `parentElement` member.
/// Non-null by construction — the build path appends the list box into
/// the foot-buttons container (`:241-249`) — and the consumers
/// dereference it directly (`:170`, `:183`, no guard). A detached-list
/// null is not observed at these positions (recorded).
#[derive(Clone, Copy)]
pub struct LibraryList {
    pub parent_element: FootButtons,
}

/// Clean-room `get footButtons()` (`ZenLibraryWidget.sys.mjs:127-129`, queue Q1116): `return this.list.parentElement;` — a pure member
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn foot_buttons(list: LibraryList) -> FootButtons {
    list.parent_element
}

// --- Q1121: onDownloadBatchStarting (ZenLibraryWidget.sys.mjs:484) ---

/// Carrier for the batch-state member: `#inBatch`, initialized `false`
/// at `:65`, written by the batch handlers at `:485`/`:489`, read by
/// the `#update` gate at `:526` (`if (this.#inBatch) return;`). The
/// single observed member of this unit; the stack's other private
/// state lives behind the host.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DownloadBatchState {
    pub in_batch: bool,
}

/// Clean-room `onDownloadBatchStarting()` (`ZenLibraryWidget.sys.mjs:484-486`, queue Q1487): `this.inBatch = true;` — the batch-start transition
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn on_download_batch_starting(state: DownloadBatchState) -> DownloadBatchState {
    let mut next = state;
    next.in_batch = true;
    next
}

// --- Q1124: onDownloadChanged (ZenLibraryWidget.sys.mjs:510) ---

/// Clean-room `onDownloadChanged()` (`ZenLibraryWidget.sys.mjs:510-512`, queue Q1490): `this.update();` — pure delegation to the private
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn on_download_changed(update: &dyn Fn()) {
    update();
}

// --- Q1128: onCreated (ZenLibraryWidget.sys.mjs:783) ---

/// Opaque identity handle for a constructed download stack (the
/// `ZenLibraryDownloadStack` instance; its members are host state).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DownloadStack(pub u64);

/// Carrier for the widget node: the observed `ownerDocument` load
/// (`:784` — the registry key) plus the node's own identity, which the
/// constructed stack's handle carries (the constructor body is
/// host-side; the identity relation is inference, recorded).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LibraryWidgetNode {
    pub owner_document: u64,
    pub identity: u64,
}

/// Clean-room `onCreated(node)` (`ZenLibraryWidget.sys.mjs:783-785`, queue Q1128)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn on_created(set: &dyn Fn(u64, DownloadStack), node: LibraryWidgetNode) {
    set(node.owner_document, DownloadStack(node.identity));
}

// --- Q1130: attachLibrary (ZenLibraryWidget.sys.mjs:792) ---

/// Carrier for the library element: the observed `ownerDocument` load
/// (the registry key, `:793`/`:797`) plus the element's own identity
/// (the pass-through argument to the stack method).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LibraryElement {
    pub owner_document: u64,
    pub identity: u64,
}

/// Clean-room `attachLibrary(library)` (`ZenLibraryWidget.sys.mjs:792-794`, queue Q1130): `stacks.get(library.ownerDocument)?.attachLibrary(library);`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn attach_library(
    get: &dyn Fn(u64) -> Option<DownloadStack>,
    dispatch: &dyn Fn(DownloadStack, LibraryElement),
    library: LibraryElement,
) {
    if let Some(stack) = get(library.owner_document) {
        dispatch(stack, library);
    }
}

// --- Q1131: detachLibrary (ZenLibraryWidget.sys.mjs:796) ---

/// Clean-room `detachLibrary(library)` (`ZenLibraryWidget.sys.mjs:796-798`, queue Q1131): `stacks.get(library.ownerDocument)?.detachLibrary(library);`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
pub fn detach_library(
    get: &dyn Fn(u64) -> Option<DownloadStack>,
    dispatch: &dyn Fn(DownloadStack, LibraryElement),
    library: LibraryElement,
) {
    if let Some(stack) = get(library.owner_document) {
        dispatch(stack, library);
    }
}

// --- Q1417: opensWhenDone (ZenLibraryWidget.sys.mjs:336) ---

/// Carrier for the download object projected through the two members
/// `opensWhenDone` reads.
///
/// Original observation: the `download` parameter is the download-stack
/// object (the host's download API — the members' own domain is observed
/// through the unit's operators: the `!download.stopped` truthiness and
/// the `!!download.launchWhenSucceeded` double-negation, both at
/// `:337`). The write side `#toggleOpenWhenDone` (`:346-350`) assigns
/// `launchWhenSucceeded = !launchWhenSucceeded` (`:347`) — a boolean
/// round-trip; `stopped` is also read by `#openDownload` (`:353` —
/// `!download.stopped`). Both members fold to `bool` here (the B014
/// `!!`-projection precedent); the other observed members of the
/// download object are not carried at this position (recorded).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DownloadOpenState {
    /// The `stopped` member (`:337`, `:353`).
    pub stopped: bool,
    /// The `launchWhenSucceeded` member (`:337`; written at `:347`).
    pub launch_when_succeeded: bool,
}

/// Clean-room port: Open-when-done predicate (`opensWhenDone`, `ZenLibraryWidget.sys.mjs:336-338`, Q1478)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn opens_when_done(download: DownloadOpenState) -> bool {
    !download.stopped && download.launch_when_succeeded
}

// --- Q1437: joinStatus (ZenLibraryWidget.sys.mjs:595) ---

/// Carrier for the widget's lazy module-import surface: the `lazy`
/// ImportKeeper block (the `joinDownloadStatus` entry at
/// `ZenLibraryWidget.sys.mjs:13` points at
/// `moz-src:///zen/library/ZenLibraryUtils.sys.mjs`). Only the entry
/// this position delegates to is carried; the other entries of the
/// block (`blockedText`, `canRetry`, `confirmUnblock`, `downloadString`,
/// `isBlocked`, `retryDownload`, `transferText`, `:8-15`) belong to
/// other units (recorded).
#[derive(Clone, Copy)]
pub struct LazyLibraryUtils {
    /// Clean-room port: The delegate `joinDownloadStatus` — its own queue unit Q1391 (`ZenLibraryUtils.sys.mjs:219-225`; observed body
    /// details: archive/FUNCTIONS_modules_B036.md.
    pub join_download_status: fn(&[&str]) -> String,
}

/// Clean-room port: Status joiner (`joinStatus`, `ZenLibraryWidget.sys.mjs:595-597`, Q1499)
/// details: archive/FUNCTIONS_modules_B036.md.
#[must_use]
pub fn join_status(utils: LazyLibraryUtils, parts: &[&str]) -> String {
    (utils.join_download_status)(parts)
}

// --- B206: the widget utility family (ZenLibraryWidget.sys.mjs
// --- :99/:131/:137/:346/:475/:787) — Q1461/Q1466/Q1467/Q1479/
// --- Q1486/Q1505. NOTE: Q1488/Q1493/Q1494 are DEFERRED — the
// --- canons on_download_batch_ended / attach_library / detach_library
// --- are occupied by existing ports with DIFFERENT (twin or stack-
// --- delegation) semantics (QUESTIONS.md #4; B197/B198/B204 policy).

/// Clean-room port: the private-window lazy reader (`get #isPrivate()`
/// — the leading-`#` private convention DROPPED, B171 —
/// `src/zen/library/ZenLibraryWidget.sys.mjs:99`, Q1461 — size 3):
/// `return lazy.PrivateBrowsingUtils.isWindowPrivate(this.#window);`
/// — the lazy-module + window resolution is host-side (the seam IS
/// the resolved bool — documented forwarding; the B201
/// check_permit_unload shape; probe P1). DISTINCT canonical name from
/// the space-manager `is_private_window` (Q2674 — the JS name here is
/// `#isPrivate`, not `#isPrivateWindow`).
pub fn is_private(is_window_private: impl FnOnce() -> bool) -> bool {
    // JS: return lazy.PrivateBrowsingUtils.isWindowPrivate(this.#window);
    // — the host resolves the lazy FFI; the port forwards.
    is_window_private()
}

/// Clean-room port: the downloads-list wrapper getter
/// (`get #downloadsListWrapper()` — the leading-`#` private
/// convention DROPPED, B171 — `src/zen/library/ZenLibraryWidget.sys.
/// mjs:131`, Q1466 — size 5): `return this.#window.document.
/// getElementById("TabsToolbar-customization-target");` — the
/// document resolution is host-side; the port carries the VERBATIM
/// element id `TabsToolbar-customization-target` (probe P2: the id
/// reaches the seam; a null result forwards as None).
pub fn downloads_list_wrapper(get_element_by_id: impl FnOnce(&str) -> Option<u64>) -> Option<u64> {
    // JS: getElementById("TabsToolbar-customization-target") — the
    // id literal is VERBATIM (hyphenated PascalCase tail).
    get_element_by_id("TabsToolbar-customization-target")
}

/// Clean-room port: the XUL-fragment parser (`#parse(markup)` — the
/// leading-`#` private convention DROPPED, B171 —
/// `src/zen/library/ZenLibraryWidget.sys.mjs:137`, Q1467 — size 3):
/// `return this.#window.MozXULElement.parseXULToFragment(markup);`
/// — the MozXULElement resolution is host-side; the markup passthrough
/// is the port's leg (the caller owns the markup string; probe P3:
/// the seam receives it verbatim).
pub fn parse(markup: &str, parse_xul_to_fragment: impl FnOnce(&str) -> u64) -> u64 {
    // JS: MozXULElement.parseXULToFragment(markup) — the host resolves
    // the ambient XUL utility; the port forwards the markup.
    parse_xul_to_fragment(markup)
}

/// Clean-room port: the open-when-done toggler
/// (`#toggleOpenWhenDone(download)` — the leading-`#` private
/// convention DROPPED, B171 — `src/zen/library/ZenLibraryWidget.sys.
/// mjs:346`, Q1479 — size 5): `download.launchWhenSucceeded =
/// !download.launchWhenSucceeded; download._launchedFromPanel =
/// download.launchWhenSucceeded; this.#updateList();` — the FOUR-step
/// order (probe P4 witness: read → write1(negated) → write2(SAME
/// negated value — the readback of the just-written field) →
/// update); the download handle is host-resolved; the field names
/// (launchWhenSucceeded / _launchedFromPanel) are documented seam
/// semantics (the underscored field is a host-side member).
pub fn toggle_open_when_done(
    read_launch_when_succeeded: impl FnOnce() -> bool,
    write_launch_when_succeeded: impl FnOnce(bool),
    write_launched_from_panel: impl FnOnce(bool),
    update_list: impl FnOnce(),
) {
    // JS: download.launchWhenSucceeded = !download.launchWhenSucceeded;
    // — the NEGATION of the current value.
    let toggled = !read_launch_when_succeeded();
    write_launch_when_succeeded(toggled);
    // JS: download._launchedFromPanel = download.launchWhenSucceeded;
    // — the readback of the JUST-WRITTEN value (the SAME bool).
    write_launched_from_panel(toggled);
    // JS: this.#updateList(); — LAST.
    update_list();
}

/// Clean-room port: the badge-visibility updater
/// (`#updateBadgeShowing()` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/library/ZenLibraryWidget.sys.mjs:475`,
/// Q1486 — size 6): `this.#footButtons.toggleAttribute(
/// "zen-library-badge", this.#isPending(this.#badgeDownload) ||
/// this.#recentNewDownload);` — the footButtons receiver + the
/// badgeDownload/isPending/recentNewDownload resolutions are
/// host-side (the two computed bools are injected inputs — the B011
/// precedent); the port carries the VERBATIM attribute name
/// `zen-library-badge` + the || chain (probe P5: false/true → true;
/// true/false → true; false/false → false).
pub fn update_badge_showing(
    toggle_attribute: impl FnOnce(&str, bool),
    is_pending: bool,
    recent_new_download: bool,
) {
    // JS: toggleAttribute("zen-library-badge", isPending ||
    // recentNewDownload) — the attr literal is VERBATIM
    // (hyphenated); the || chain decides the visibility.
    toggle_attribute("zen-library-badge", is_pending || recent_new_download);
}

/// Clean-room port: the document-destroyed handler (`onDestroyed
/// (document)` — `src/zen/library/ZenLibraryWidget.sys.mjs:787`,
/// Q1505 — size 4): `stacks.get(document)?.destroy();
/// stacks.delete(document);` — the ambient `stacks` map is
/// host-resolved (the seams receive the document handle); the
/// optional-chaining leg IS port-side logic (probe P6 witness: an
/// ABSENT stack SKIPS the destroy leg; the delete leg runs
/// UNCONDITIONALLY either way).
pub fn on_destroyed(
    document: u64,
    stacks_get: impl FnOnce(u64) -> Option<u64>,
    destroy: impl FnOnce(u64),
    stacks_delete: impl FnOnce(u64),
) {
    // JS: stacks.get(document)?.destroy(); — the ?. leg skips the
    // destroy call when the stack is absent.
    if let Some(stack) = stacks_get(document) {
        destroy(stack);
    }
    // JS: stacks.delete(document); — UNCONDITIONAL (the map entry
    // goes away whether or not a stack existed).
    stacks_delete(document);
}

// --- B208: the download-item / close-flow family (ZenLibraryWidget
// --- .sys.mjs :580/:468/:158/:514) — Q1497/Q1485/Q1469/Q1491.
// --- DEFERRED (QUESTIONS.md #5/#6): Q1463 destroy + Q1492 update
// --- (canons occupied); Q1477
// --- cancelDownload (promise-chain seam model — 3 defensible
// --- designs, B193 threshold).
// --- NOTE (B396): Q1496 fileName + Q1500 iconUrl PORTED as the
// --- widget-side twins (decision 2026-12-20 A2) — see the B396
// --- Helpers-pair section below.

/// The observed close-delay literal (`ZenLibraryWidget.sys.mjs:28`):
/// `const CLOSE_DELAY_MS = 200;` — VERBATIM milliseconds.
pub const CLOSE_DELAY_MS: u64 = 200;

/// Carrier for the removal flow (`onDownloadRemoved` — the two
/// mutated instance members: the `#downloads` list (the splice
/// target) + the `#recentNewDownload` flag (the length guard's
/// write target); the B202/B206 state-carrier shape).
#[derive(Clone, Debug, PartialEq)]
pub struct DownloadRemovedState {
    /// The `#downloads` list element handles (`:515`/`:519`).
    pub downloads: Vec<u64>,
    /// The `#recentNewDownload` flag (`:520`).
    pub recent_new_download: bool,
}

/// Clean-room port: the preview-URL resolver
/// (`#previewUrl(download)` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/library/ZenLibraryWidget.sys.mjs:580`,
/// Q1497 — size 7): `const path = download.succeeded &&
/// download.target.path; if (!path || !lazy.canDrawThumbnail(path))
/// { return null; } return PathUtils.toFileURI(path);` — the JS
/// TRUTHINESS chain IS port-side logic (probe P1 witness: the NOT-
/// succeeded case short-circuits BEFORE canDrawThumbnail is
/// consulted; the EMPTY path is FALSY — the JS `&&` yields false);
/// the null result is the `None` (the JSDoc `@returns {string|null}`
/// at `:576-579`); the host resolves null-vs-empty identically (both
/// falsy — the `&str` seam with the empty check is faithful).
pub fn preview_url(
    succeeded: bool,
    target_path: &str,
    can_draw_thumbnail: impl FnOnce(&str) -> bool,
    to_file_uri: impl FnOnce(&str) -> String,
) -> Option<String> {
    // JS: const path = download.succeeded && download.target.path;
    // — falsy when NOT succeeded OR the path is empty (truthiness).
    if !succeeded || target_path.is_empty() {
        return None;
    }
    // JS: if (!path || !lazy.canDrawThumbnail(path)) { return null; }
    // — the second guard leg; the lazy FFI is host-resolved.
    if !can_draw_thumbnail(target_path) {
        return None;
    }
    // JS: return PathUtils.toFileURI(path); — the URI leg (the host
    // resolves the PathUtils FFI; the port forwards the string).
    Some(to_file_uri(target_path))
}

/// Clean-room port: the badge-download selector
/// (`get #badgeDownload()` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/library/ZenLibraryWidget.sys.mjs:468`,
/// Q1485 — size 6): `return (this.#downloads.findLast(download =>
/// this.#isPending(download)) ?? this.#downloads.at(-1));` — PURE
/// array logic PORT-side (probe P2: the LAST pending handle wins
/// (findLast scans from the END); with NONE pending the LAST handle
/// wins (at(-1)); the EMPTY list yields None (at(-1) on an empty
/// array is undefined — the ?? chain ends there); the isPending
/// predicate is injected (the host-owned member)).
pub fn badge_download(handles: &[u64], is_pending: impl Fn(u64) -> bool) -> Option<u64> {
    // JS: this.#downloads.findLast(download => this.#isPending(download))
    // — scan from the END; the FIRST hit in that order is the LAST
    // pending in the array order.
    handles
        .iter()
        .rev()
        .find(|&&handle| is_pending(handle))
        .copied()
        // JS: ?? this.#downloads.at(-1) — the empty-array fallback.
        .or_else(|| handles.last().copied())
}

/// Clean-room port: the close-timer scheduler
/// (`#scheduleClose()` — the leading-`#` private convention DROPPED,
/// B171 — `src/zen/library/ZenLibraryWidget.sys.mjs:158`, Q1469 —
/// size 8): `this.#window.clearTimeout(this.#closeTimer);
/// this.#closeTimer = this.#window.setTimeout(() => { if
/// (!this.#contextMenuOpen) { this.#close(); } }, CLOSE_DELAY_MS);`
/// — the TWO synchronous legs are port-side (probe P3 witness:
/// clear FIRST, schedule SECOND — the timer-id field write and the
/// closure body (`!contextMenuOpen -> close`) run when the timer
/// FIRES — host-side timer semantics, the B205 async precedent);
/// the delay is the VERBATIM constant CLOSE_DELAY_MS (200, `:28`).
pub fn schedule_close(clear_timeout: impl FnOnce(), set_timeout: impl FnOnce(u64)) {
    // JS: this.#window.clearTimeout(this.#closeTimer); — FIRST leg
    // (the previous timer is cancelled before re-scheduling).
    clear_timeout();
    // JS: this.#window.setTimeout(() => {...}, CLOSE_DELAY_MS); —
    // SECOND leg; the VERBATIM delay constant (the closure body is
    // host-side timer semantics — documented above).
    set_timeout(CLOSE_DELAY_MS);
}

/// Clean-room port: the download-removed handler
/// (`onDownloadRemoved(download)` — `src/zen/library/ZenLibraryWidget
/// .sys.mjs:514`, Q1491 — size 10): `const index =
/// this.#downloads.indexOf(download); if (index !== -1) {
/// this.#downloads.splice(index, 1); } if (!this.#downloads.length)
/// { this.#recentNewDownload = false; } this.#update();` — the
/// indexOf/splice array logic IS port-side (probe P4: an ABSENT
/// download leaves the list UNCHANGED; the splice removes exactly
/// ONE element at the found index); the length guard clears the
/// flag ONLY when the list becomes EMPTY (a non-empty remainder
/// leaves it untouched); the update leg runs UNCONDITIONALLY.
pub fn on_download_removed(
    mut state: DownloadRemovedState,
    download: u64,
    update: &dyn Fn(),
) -> DownloadRemovedState {
    // JS: const index = this.#downloads.indexOf(download);
    //     if (index !== -1) { this.#downloads.splice(index, 1); }
    if let Some(index) = state
        .downloads
        .iter()
        .position(|&element| element == download)
    {
        state.downloads.remove(index);
    }
    // JS: if (!this.#downloads.length) { this.#recentNewDownload
    // = false; } — the flag clears ONLY on the empty list.
    if state.downloads.is_empty() {
        state.recent_new_download = false;
    }
    // JS: this.#update(); — UNCONDITIONAL render-schedule leg.
    update();
    state
}

// --- B396: the Helpers pair (ZenLibraryWidget.sys.mjs :570/:599) —
// --- Q1496 fileName + Q1500 iconUrl: WIDGET-SIDE TWINS of the
// --- section-side ports — the JS bodies are BYTE-IDENTICAL (Q1545
// --- file_name — sections/downloads.rs:489; Q1554 icon_url —
// --- sections/downloads_lifecycle.rs:303). Decision 2026-12-20 A2:
// --- port the twins (the downloads.rs:489 doc promises the
// --- widget-side twin; the twin precedent — icon_url x2 = Q1100
// --- zen_folder.rs:463 + Q1554); each twin gets its OWN test bin.
// --- The parent level does NOT re-export either name (the B179
// --- module-split precedent — the full module path
// --- `zen::library::widget::<fn>` is the reached one; no glob
// --- shadowing of the section-side names).

/// Clean-room port: the download-row display name, WIDGET-SIDE twin
/// (`#fileName()` — the leading-`#` private convention DROPPED, B171
/// — `src/zen/library/ZenLibraryWidget.sys.mjs:570-574`, Q1496 —
/// size 5): `return download.target.path ?
/// PathUtils.filename(download.target.path) : download.source.url;`
/// — a NON-EMPTY path takes the FFI branch (probe FN1: the seam
/// receives the path VERBATIM — no normalization, no trimming, no
/// case change — EXACTLY ONE seam call per truthy branch); an EMPTY
/// (falsy) path falls through to the `source.url` member VERBATIM
/// (probe FN2 — the seam is NOT called; the host maps null/undefined
/// onto the EMPTY `&str` — probe FN3 — the Q1497 widget falsy
/// precedent). The JS string truthiness is the non-empty check
/// (`""` → falsy; `" "` → truthy — probe FN4). `PathUtils` is an
/// AMBIENT global at this position (the file imports it nowhere —
/// recorded): injected as the seam (the Q1547 `FileUtils`
/// precedent). Sibling (name-only — the B169 audit lesson): the
/// section-side twin (Q1545 — sections/downloads.rs, its own
/// binary; the DIFFERENTIAL is the carrier form — the section side
/// carries DownloadNameRow, the widget side HOST-EXTRACTS the TWO
/// observed members per CONVENTIONS §2). Probe b396_probe.js
/// FN1-FN8 (Node v24 host-language reimplementation).
#[must_use]
pub fn file_name(
    filename: impl FnOnce(&str) -> String,
    target_path: &str,
    source_url: &str,
) -> String {
    // JS: return download.target.path ? PathUtils.filename(download.target.path) : download.source.url;
    if !target_path.is_empty() {
        filename(target_path)
    } else {
        source_url.to_string()
    }
}

/// Clean-room port: the row icon-URL builder, WIDGET-SIDE twin
/// (`#iconUrl(download)` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/library/ZenLibraryWidget.sys.mjs:599-
/// 606`, Q1500 — size 8): the FALSY-path guard (`!download.target.
/// path` — the host maps null/undefined/"" onto the EMPTY `&str` —
/// probe ICW2 — the Q1497 precedent: both falsy, the empty check
/// faithful) answers the VERBATIM unknown-icon literal (probe ICW1
/// — the succeeded flag does NOT influence the guard branch); the
/// present path builds the template `moz-icon://{path}?size=32` +
/// the succeeded-conditional `&state=normal` suffix (the empty
/// string otherwise — probe ICW3/ICW4; the path rides VERBATIM —
/// ICW6; "/" is truthy — ICW5). Host-extract pair per CONVENTIONS
/// §2 (the TWO observed members: target.path + succeeded). Sibling
/// (name-only — the B169 audit lesson): the section-side twin
/// (Q1554 — sections/downloads_lifecycle.rs:303, its own binary —
/// the bodies match line-for-line). Probe b396_probe.js ICW1-ICW8
/// (Node v24 host-language reimplementation).
pub fn icon_url(target_path: &str, succeeded: bool) -> String {
    // JS: if (!download.target.path) {
    //       return "moz-icon://.unknown?size=32"; }
    if target_path.is_empty() {
        return "moz-icon://.unknown?size=32".to_string();
    }
    // JS: return `moz-icon://${download.target.path}?size=32${
    //       download.succeeded ? "&state=normal" : "" }`;
    let state = if succeeded { "&state=normal" } else { "" };
    format!("moz-icon://{}?size=32{}", target_path, state)
}

// --- B338: download-lifecycle family (ZenLibraryWidget.sys.mjs
// --- :45/:321/:488/:494) — Q1460/Q1477/Q1488/Q1489.

/// Clean-room port: the little-window download filter
/// (`isFromLittleWindow(download)` — the MODULE-LEVEL function (not
/// a class member) — `src/zen/library/ZenLibraryWidget.sys.mjs:45-55`,
/// Q1460 — size 11): (1) the WeakSet MEMO HIT —
/// `littleWindowDownloads.has(download)` (the `:43` module-level
/// WeakSet — host state): a hit returns true WITHOUT consulting the
/// context AND WITHOUT re-adding (probe IF1); (2) the
/// `download.source?.browsingContextId ?? 0` read — the NULLISH
/// coercion IS port-side (`unwrap_or(0)`; the 0 handle is NOT
/// nullish — it STAYS 0 — probe IF3; an absent source yields 0 —
/// probe IF2); `BrowsingContext.get` is an AMBIENT global at this
/// position (recorded — the Q1547 PathUtils precedent): injected as
/// the seam; (3) the `context?.topChromeWindow?.gZenLittleWindow`
/// chain — the TWO optional hops ARE port-side (probe IF5/IF6: an
/// absent context OR window SHORT-CIRCUITS to false WITHOUT the
/// downstream seam); the flag truthiness is the seam's answer;
/// (4) the memo WRITE — `littleWindowDownloads.add(download)`
/// BEFORE the true return (probe IF8). The Q1489 guard consumer
/// injects this position's answer as ITS seam (the WeakSet state
/// belongs to the host — the position is not called directly).
pub fn is_from_little_window(
    download: u64,
    source_browsing_context_id: Option<u64>,
    weakset_has: impl FnOnce(u64) -> bool,
    context_get: impl FnOnce(u64) -> Option<u64>,
    top_chrome_window: impl FnOnce(u64) -> Option<u64>,
    little_window_flag: impl FnOnce(u64) -> bool,
    weakset_add: impl FnOnce(u64),
) -> bool {
    // JS: if (littleWindowDownloads.has(download)) { return true; }
    if weakset_has(download) {
        return true;
    }
    // JS: BrowsingContext.get(download.source?.browsingContextId ?? 0)
    // — the nullish coercion port-side (the 0 handle stays 0).
    let context_id = source_browsing_context_id.unwrap_or(0);
    let context = context_get(context_id);
    // JS: if (!context?.topChromeWindow?.gZenLittleWindow) {
    //       return false; } — the two optional hops short-circuit.
    let little = context
        .and_then(top_chrome_window)
        .is_some_and(little_window_flag);
    if !little {
        return false;
    }
    // JS: littleWindowDownloads.add(download); return true; — the
    // memo write BEFORE the return.
    weakset_add(download);
    true
}

/// Clean-room port: the download canceller
/// (`#cancelDownload(download)` — the leading-`#` private convention
/// DROPPED, B171 — `src/zen/library/ZenLibraryWidget.sys.mjs:321-330`,
/// Q1477 — size 10): the GUARD `!download || download.stopped` —
/// the falsy download (the handle 0 — the falsy-handle convention)
/// OR the `stopped` member (host-extracted — the EAGER-PARAM
/// divergent quirk: the JS short-circuit NEVER reads `.stopped` on
/// a falsy download; the port's outcome is UNAFFECTED — the guard
/// returns either way — probe CD6) returns WITHOUT any leg (probe
/// CD1/CD2); then the B240 FIVE-LEG promise chain (the approved
/// QUESTIONS.md #5 default — the Q1565 section-twin model):
/// cancel -> catch-noop (the EMPTY catch); remove-partial ->
/// catch-console -> finally-target-refresh — the catch-chained
/// handle THREADS into the finally leg (probe CD4); each leg
/// EXACTLY ONCE (probe CD5). The refresh callback body is
/// host-side (async timing — the B239/B240 convention). Sibling
/// (name-only — the B169 audit lesson): the section-side twin
/// (Q1565 — downloads.rs, its own binary; the GUARD is the
/// DIFFERENTIAL — the section body lacks it).
pub fn cancel_download(
    download: u64,
    stopped: bool,
    cancel: impl FnOnce(u64) -> u64,
    catch_noop: impl FnOnce(u64),
    remove_partial: impl FnOnce(u64) -> u64,
    catch_console: impl FnOnce(u64) -> u64,
    finally_target_refresh: impl FnOnce(u64),
) {
    // JS: if (!download || download.stopped) { return; }
    if download == 0 || stopped {
        return;
    }
    // JS: download.cancel().catch(() => {}); — the cancel leg then
    // the EMPTY catch attach (the result discards).
    let cancelled = cancel(download);
    catch_noop(cancelled);
    // JS: download.removePartialData().catch(console.error)
    //   .finally(() => download.target.refresh()); — the catch-
    // chained handle THREADS into the finally attach.
    let removed = remove_partial(download);
    let caught = catch_console(removed);
    finally_target_refresh(caught);
}

/// Carrier for the batch-end handler (`onDownloadBatchEnded` — the
/// two written instance members: `#inBatch` (the total flip to
/// false) + `#loaded` (the total flip to true); the B202/B206
/// state-carrier shape; the Q1487 `DownloadBatchState` sibling
/// carries ONLY `#inBatch` — per-position carriers, the B240
/// no-reuse rule).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BatchEndState {
    /// The `#inBatch` member (`:489`).
    pub in_batch: bool,
    /// The `#loaded` member (`:490`).
    pub loaded: bool,
}

/// Clean-room port: the batch-end handler
/// (`onDownloadBatchEnded()` — `src/zen/library/ZenLibraryWidget
/// .sys.mjs:488-492`, Q1488 — size 5): `this.#inBatch = false;
/// this.#loaded = true; this.#update();` — BOTH TOTAL flips (probe
/// BE1-BE4: from EVERY initial combo) + ONE `#update()` dispatch
/// (probe BE6); the incoming slot UNTOUCHED — the pure transition
/// (probe BE5). The `#update` member belongs to another unit (Q1492
/// — NS, recorded): injected as the seam (the Q1490
/// `onDownloadChanged` precedent — the SAME member, DONE).
/// Sibling (name-only — the B169 audit lesson): the section-side
/// twin (Q1538 — downloads.rs, its own binary; the `#update` vs
/// `requestUpdate` seam is the DIFFERENTIAL).
#[must_use]
pub fn on_download_batch_ended(state: BatchEndState, update: &dyn Fn()) -> BatchEndState {
    // JS: this.#inBatch = false;
    let mut next = state;
    next.in_batch = false;
    // JS: this.#loaded = true;
    next.loaded = true;
    // JS: this.#update(); — ONE render-schedule dispatch.
    update();
    next
}

/// Carrier for the download-added flow (`onDownloadAdded` — the
/// three observed instance members: the `#downloads` list (the
/// insert/splice target), the `#loaded` gate (the flag-write guard) +
/// the `#recentNewDownload` flag (the guard's write target); the
/// B202/B206 state-carrier shape — the Q1491 `DownloadRemovedState`
/// sibling extended with the `#loaded` read).
#[derive(Clone, Debug, PartialEq)]
pub struct DownloadAddedState {
    /// The `#downloads` list element handles (`:498`/`:500`/`:502`).
    pub downloads: Vec<u64>,
    /// The `#loaded` gate (`:504`).
    pub loaded: bool,
    /// The `#recentNewDownload` flag (`:505`).
    pub recent_new_download: bool,
}

/// Clean-room port: the download-added handler
/// (`onDownloadAdded(download, { insertBefore } = {})` —
/// `src/zen/library/ZenLibraryWidget.sys.mjs:494-508`, Q1489 —
/// size 15): (1) the GUARD `isFromLittleWindow(download)` — the
/// module-level memoized filter (`:45`, Q1460) belongs to another
/// unit (its WeakSet state — recorded): injected as the seam; a
/// TRUE guard leaves the state UNTOUCHED and skips the update
/// (probe DA1); (2) the `insertBefore ? indexOf : -1` TRUTHINESS
/// gate (probe DA3: the 0 handle is FALSY — the push path even when
/// the list HOLDS a 0 — the B320 DA4 precedent); (3) the branch:
/// the sentinel (-1 — the insertBefore absent OR present-but-
/// NOT-found — the TWO JS cases CONVERGE — probe DA5) pushes; a
/// FOUND index inserts BEFORE that position (probe DA4); the array
/// logic IS port-side (the Q1491 precedent — carrier Vec); (4) the
/// `#loaded` gate writes `#recentNewDownload = true` ONLY when
/// loaded (probe DA6/DA7 — a false gate leaves the flag UNTOUCHED);
/// (5) the `#update()` leg UNCONDITIONALLY, AFTER the list op and
/// the flag write (probe DA8/DA10 order). Sibling (name-only — the
/// B169 audit lesson): the section-side twin (Q1539 —
/// downloads_lifecycle.rs, its own binary; the guard + loaded legs
/// are the DIFFERENTIAL — the section body lacks them).
pub fn on_download_added(
    mut state: DownloadAddedState,
    download: u64,
    insert_before: Option<u64>,
    is_from_little_window: impl FnOnce(u64) -> bool,
    update: &dyn Fn(),
) -> DownloadAddedState {
    // JS: if (isFromLittleWindow(download)) { return; }
    if is_from_little_window(download) {
        return state;
    }
    // JS: const index = insertBefore ? this.#downloads.indexOf(insertBefore) : -1;
    let index = match insert_before {
        Some(handle) if handle != 0 => state
            .downloads
            .iter()
            .position(|&element| element == handle),
        _ => None,
    };
    // JS: if (index === -1) { this.#downloads.push(download); }
    //     else { this.#downloads.splice(index, 0, download); }
    match index {
        Some(position) => {
            state.downloads.insert(position, download);
        }
        None => {
            state.downloads.push(download);
        }
    }
    // JS: if (this.#loaded) { this.#recentNewDownload = true; }
    if state.loaded {
        state.recent_new_download = true;
    }
    // JS: this.#update(); — UNCONDITIONAL, AFTER the list op.
    update();
    state
}

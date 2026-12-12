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

/// Clean-room `get #window()` (`ZenLibraryWidget.sys.mjs:123-125`, queue
/// Q1115): `return this.#button.documentGlobal;` — a pure member load.
/// The private-getter queue position survives the `#`-line blanking
/// quirk (recorded, FINDINGS B021 notes). The other three queue rows
/// sharing the canonical name (Q0792, Q1283, Q1521 — other families)
/// are name-matched, equivalence unverified (recorded). No DOM, no FFI.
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

/// Clean-room `get #footButtons()` (`ZenLibraryWidget.sys.mjs:127-129`,
/// queue Q1116): `return this.#list.parentElement;` — a pure member
/// load. Observed consumers: `:170`, `:177`, `:183`, `:187` (the
/// `zen-library-stack-open` attribute probe and the host iteration).
/// No DOM, no FFI.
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

/// Clean-room `onDownloadBatchStarting()` (`ZenLibraryWidget.sys.mjs:484-486`,
/// queue Q1121): `this.#inBatch = true;` — the batch-start transition,
/// modeled out-of-place over the observed member. The gate that observes
/// the flip is `#update` (`:526`), a separate position. The section
/// family carries the verbatim-identical body (Q1150,
/// `ZenLibraryDownloadsSection.mjs:146-148` — name-matched, equivalence
/// holds there verbatim). No DOM, no FFI.
#[must_use]
pub fn on_download_batch_starting(state: DownloadBatchState) -> DownloadBatchState {
    let mut next = state;
    next.in_batch = true;
    next
}

// --- Q1124: onDownloadChanged (ZenLibraryWidget.sys.mjs:510) ---

/// Clean-room `onDownloadChanged()` (`ZenLibraryWidget.sys.mjs:510-512`,
/// queue Q1124): `this.#update();` — pure delegation to the private
/// update gate, taken as an injected zero-argument target (the
/// delegation-unit precedent, `download_string`). The gate's own body
/// (`:522-530` — the `#inBatch` guard at `:526`, then the list, badge
/// and state refreshes) is a separate position; the change handler
/// carries no guard of its own. The section family's row (Q1153,
/// `:166-168`) delegates to `#scheduleUpdate` — a different target,
/// name-matched, equivalence unverified (recorded). No DOM, no FFI.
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

/// Clean-room `onCreated(node)` (`ZenLibraryWidget.sys.mjs:783-785`,
/// queue Q1128): `stacks.set(node.ownerDocument, new
/// ZenLibraryDownloadStack(node));` — the module-level `stacks` WeakMap
/// (`:776`) registration; the registry's `set` is the injected target.
/// The other `stacks` users: `:108` (get), `:788-789` (`onDestroyed`,
/// Q1129), `:793`/`:797` (this batch's dispatches). No DOM, no FFI.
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

/// Clean-room `attachLibrary(library)` (`ZenLibraryWidget.sys.mjs:792-794`,
/// queue Q1130): `stacks.get(library.ownerDocument)?.attachLibrary(library);`
/// — a null-guarded (`?.`) registry dispatch to the stack's class
/// method (`:542-544` — sets `#library`, applies the download state;
/// that body is the name-matched Q1126 row, equivalence unverified).
/// The `get` lookup and the stack method are injected targets; a
/// missing stack dispatches nothing. No DOM, no FFI.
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

/// Clean-room `detachLibrary(library)` (`ZenLibraryWidget.sys.mjs:796-798`,
/// queue Q1131): `stacks.get(library.ownerDocument)?.detachLibrary(library);`
/// — the mirror of the attach dispatch onto the stack's detach method
/// (`:547-550` — the identity-guarded null-out; the name-matched Q1127
/// row, equivalence unverified). The two module bodies are likewise
/// shape-identical in the original, with distinct method names; the
/// units keep distinct injected targets. No DOM, no FFI.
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

/// Open-when-done predicate (`opensWhenDone`,
/// `ZenLibraryWidget.sys.mjs:336-338`, Q1417).
///
/// Original observation:
/// ```js
/// #opensWhenDone(download) {
///   return !download.stopped && !!download.launchWhenSucceeded;
/// }
/// ```
/// A private method (queue position per the audit): true exactly when
/// the download is not stopped and `launchWhenSucceeded` is truthy.
/// JSDoc `:333-334`: "@returns {boolean} Whether it will be opened as
/// soon as it is here". The `!!` fold is exact over the boolean domain
/// the write side round-trips (`:347`). The short-circuit `&&` reads
/// `stopped` first — the operand order is preserved (neither operand
/// carries an observed side effect).
///
/// Canonical-name coverage (recorded): the same body exists at a second
/// original position Q1499
/// (`src/zen/library/sections/ZenLibraryDownloadsSection.mjs:409-411` —
/// byte-identical body, JSDoc `:402-408`); the canonical name
/// `opens_when_done` covers both rows (the Q0633/Q0976
/// `currentBrowser` precedent — equivalence unverified for the second
/// position's consumers). Observed consumers: Q1417 side `:415` (guard)
/// and `:425` (`entry.toggleAttribute("open-when-done", ...)` — the call
/// sites, recorded). No DOM, no FFI.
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
    /// The delegate `joinDownloadStatus` — its own queue unit Q1391
    /// (`ZenLibraryUtils.sys.mjs:219-225`; observed body:
    /// `parts.filter(Boolean).reduce((start, end) =>
    /// downloadString("downloads-status-separator", { start, end }))`,
    /// JSDoc `:215-218` "@param {...string} parts - The parts, of which
    /// empty ones are dropped") — not yet ported; the seam is an
    /// explicit fn handle (no delegate semantics fabricated at this
    /// position; the `filter(Boolean)`/`reduce` behaviour belongs to
    /// Q1391's own port — recorded).
    pub join_download_status: fn(&[&str]) -> String,
}

/// Status joiner (`joinStatus`, `ZenLibraryWidget.sys.mjs:595-597`,
/// Q1437).
///
/// Original observation:
/// ```js
/// #joinStatus(...parts) {
///   return lazy.joinDownloadStatus(...parts);
/// }
/// ```
/// A pure variadic forwarder (the module-level `lazy` proxy, entry
/// `:13`): the rest parameter `...parts` (JSDoc `{...string}`,
/// `ZenLibraryUtils.sys.mjs:216`) is modelled as the slice `&[&str]`
/// and forwarded verbatim to the injected delegate — no filtering, no
/// joining at this position (recorded: the delegate's own semantics
/// stay with Q1391).
///
/// Canonical-name coverage (recorded): the byte-identical body exists
/// at a second original position Q1495
/// (`src/zen/library/sections/ZenLibraryDownloadsSection.mjs:316-318`);
/// the canonical name `join_status` covers both rows (the B035 Q1417 /
/// Q1499 `opensWhenDone` precedent — equivalence unverified for the
/// second position's consumers). Observed consumers: Q1437 side `:627`
/// (three parts: `getSizeWithUnits(download)`, `host`, `date`) and
/// `:634` (two parts: `downloadString("downloads-state-paused")`,
/// `transferText(download)`); Q1495 side `:348` and `:377`. No DOM, no
/// FFI, no panic.
#[must_use]
pub fn join_status(utils: LazyLibraryUtils, parts: &[&str]) -> String {
    (utils.join_download_status)(parts)
}

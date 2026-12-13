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

/// Clean-room `onDownloadBatchStarting()` (`ZenLibraryWidget.sys.mjs:484-486`, queue Q1121): `this.inBatch = true;` — the batch-start transition
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn on_download_batch_starting(state: DownloadBatchState) -> DownloadBatchState {
    let mut next = state;
    next.in_batch = true;
    next
}

// --- Q1124: onDownloadChanged (ZenLibraryWidget.sys.mjs:510) ---

/// Clean-room `onDownloadChanged()` (`ZenLibraryWidget.sys.mjs:510-512`, queue Q1124): `this.update();` — pure delegation to the private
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

/// Clean-room port: Open-when-done predicate (`opensWhenDone`, `ZenLibraryWidget.sys.mjs:336-338`, Q1417)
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

/// Clean-room port: Status joiner (`joinStatus`, `ZenLibraryWidget.sys.mjs:595-597`, Q1437)
/// details: archive/FUNCTIONS_modules_B036.md.
#[must_use]
pub fn join_status(utils: LazyLibraryUtils, parts: &[&str]) -> String {
    (utils.join_download_status)(parts)
}

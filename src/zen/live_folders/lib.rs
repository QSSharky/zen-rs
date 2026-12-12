// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub struct ZenLiveFoldersManager {
    live_folders: HashMap<String, LiveFolder>,
    dismissed_items: HashSet<String>,
    window: Option<String>,
}

pub struct LiveFolder {
    pub id: String,
    pub type_: String,
    pub state: LiveFolderState,
    pub tabs_state: Vec<TabsState>,
    pub manager: Arc<ZenLiveFoldersManager>,
}

pub struct LiveFolderState {
    pub interval: u64,
    pub last_fetched: u64,
    pub options: HashMap<String, String>,
    pub last_error_id: Option<String>,
}

pub struct TabsState {
    pub item_id: String,
    pub label: String,
}

impl ZenLiveFoldersManager {
    pub fn new() -> Self {
        Self {
            live_folders: HashMap::new(),
            dismissed_items: HashSet::new(),
            window: None,
        }
    }

    pub fn get_folder_for_live_folder(&self, _live_folder: &LiveFolder) -> Option<String> {
        // Mocked
        None
    }

    pub fn save_state(&self) {
        // Mocked
    }

    pub async fn restore_state(&self) {
        // Mocked
    }
}

/// Clean-room port of `getFolder(id)` (`getFolder`,
/// `ZenLiveFoldersManager.sys.mjs:201-203`, Q1817).
///
/// Original observation:
/// ```js
/// getFolder(id) {
///     return this.liveFolders.get(id);
/// }
/// ```
/// A pure Map lookup under the manager's `// Public API` marker
/// (`:199-200`). The body reads exactly one member — `this.liveFolders`,
/// the private `Map` (`:42` init `new Map()`; writers `.set` `:244`/
/// `:309`/`:709`, `.delete` `:408` — recorded, not ported here) — and
/// calls the built-in `Map.get` on it; the field value is passed in
/// as the projection of the read (house pattern: the Q1762 getter
/// port — no carrier type at the call; the carrier's field is
/// private, and the projection keeps the hit side testable across
/// the crate boundary). The miss side: JS `Map.get` returns
/// `undefined`; the port returns `None`. The `id` domain: String
/// keys (`folder.id` at every `.set` site). Consumers: `:187`
/// `this.getFolder(liveFolderId)?.onActionButtonClick(...)`
/// (optional chaining — the `None` side is a live path), and the
/// namespace-shape calls `lazy.ZenLiveFoldersManager.getFolder(...)`
/// (`ZenLiveFoldersUI.sys.mjs:56` — guarded by `folder &&`, `:197`
/// — the result feeds the context-menu builder). The carrier field
/// is the existing `HashMap<String, LiveFolder>` (AS-IS) — lookup
/// is order-independent, so the JS `Map` insertion order is not
/// observable at this position. Sibling names `getFolderForLiveFolder`
/// (Q1826, DONE — reads `this.window` + `lazy.ZenWindowSync`, no
/// call between them) and `getFolderRoot` (Q2600) are substring
/// collisions only — family ×1 (measured: one row in both queue
/// tables).
pub fn get_folder<'a>(
    live_folders: &'a HashMap<String, LiveFolder>,
    id: &str,
) -> Option<&'a LiveFolder> {
    live_folders.get(id)
}

/// Clean-room port of `#makeCompositeId(folderId, itemId)`
/// (`makeCompositeId`, `ZenLiveFoldersManager.sys.mjs:606-608`, Q1827).
///
/// Original observation:
/// ```js
/// #makeCompositeId(folderId, itemId) {
///     return `${folderId}:${itemId}`;
/// }
/// ```
/// A private (`#`) helper — the queue position per the audit; the
/// privacy is class-internal in JS and not enforceable across the
/// Rust crate boundary, the port is `pub` for testability (house
/// pattern: the private-method ports recorded as `pub fn`). The
/// body reads no `this` — a free function per the B046 decision.
/// The template joins the two arguments with the constant `:` —
/// ported verbatim; the quirk (not fixed, recorded in FINDINGS):
/// the join is not injective when an id itself contains `:` (a
/// `folderId` of `"a:b"` with `itemId` `"c"` collides with
/// `folderId` `"a"` and `itemId` `"b:c"`). All three call sites
/// pass `(liveFolder.id, item.id)` — String-typed ids (`:451` the
/// item-id Set map, `:502` the filter guard against
/// `existingItemIds`/`dismissedItems`, `:533` the tab attribute
/// `zen-live-folder-item-id`); the `&str` parameters accept them
/// via deref coercion. Family ×1 (measured: one row in both queue
/// tables).
pub fn make_composite_id(folder_id: &str, item_id: &str) -> String {
    format!("{folder_id}:{item_id}")
}

/// Clean-room `#storePath()` getter (`storePath`,
/// `ZenLiveFoldersManager.sys.mjs:612-614`, Q1861 — head of the
/// `storePath` family).
///
/// Original observation (under the `// Persistence` marker,
/// `:610-611`):
/// ```js
/// get #storePath() {
///     return PathUtils.join(PathUtils.profileDir, this.#saveFilename);
/// }
/// ```
/// A private getter whose body is exactly one FFI call:
/// `PathUtils.join(profileDir, saveFilename)` — `PathUtils` is a
/// global host namespace (no import line in the file; the only
/// other chrome-utils use is `ChromeUtils.importESModule` at `:58`),
/// so the join semantics (separator handling, absolute-path
/// override) are unported and enter as a seam (`impl FnOnce`, the
/// `onZapUpdate` `impl FnOnce()` precedent); `PathUtils.profileDir`
/// (host global) and `this.#saveFilename` (private field, `:35`
/// init `"zen-live-folders.jsonlz4"`) enter as projections (house
/// pattern: the Q1762/`get_folder` getter ports — no carrier type
/// at the call; the carrier field is private). The observed
/// consumer: `:616-620` `#readStateFromDisk` builds
/// `new lazy.JSONFile({ path: this.#storePath, compression: "lz4" })`.
/// Sisters ×2 (measured: family ×3 distinct positions, rows in both
/// queue tables): Q0553 `ZenBoostsManager.sys.mjs:532`
/// (`"zen-boosts.jsonlz4"`, `:18`) and Q2386
/// `ZenSpaceRoutingManager.sys.mjs:882` (`"zen-space-routing.
/// jsonlz4"`, `:22`) — the same getter shape with a local
/// `profilePath` binding; module-prefixed future positions, not
/// fabricated here. The port returns the seam result verbatim — no
/// path normalization is added (the original delegates entirely to
/// PathUtils).
#[must_use]
pub fn store_path(
    profile_dir: &str,
    save_filename: &str,
    join: impl FnOnce(&str, &str) -> String,
) -> String {
    join(profile_dir, save_filename)
}

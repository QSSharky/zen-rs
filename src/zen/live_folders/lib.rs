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

/// The JS `tabsState.push({itemId, label})` entry
/// (`ZenLiveFoldersManager.sys.mjs:660-663`) — B401: the `label`
/// rides `Option` because the JS `getAttribute("zen-show-sublabel")`
/// returns null for an absent attribute, which `String` does not
/// represent (probe SS7 pin — the null must survive, not become "").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TabsState {
    pub item_id: String,
    pub label: Option<String>,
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

/// Clean-room port of `getFolder(id)` (`getFolder`, `ZenLiveFoldersManager.sys.mjs:201-203`, Q1848)
/// details: archive/FUNCTIONS_modules_B045.md.
pub fn get_folder<'a>(
    live_folders: &'a HashMap<String, LiveFolder>,
    id: &str,
) -> Option<&'a LiveFolder> {
    live_folders.get(id)
}

/// Clean-room port of `makeCompositeId(folderId, itemId)` (`makeCompositeId`, `ZenLiveFoldersManager.sys.mjs:606-608`, Q1860)
/// details: archive/FUNCTIONS_modules_B047.md.
pub fn make_composite_id(folder_id: &str, item_id: &str) -> String {
    format!("{folder_id}:{item_id}")
}

/// Clean-room `storePath()` getter (`storePath`, `ZenLiveFoldersManager.sys.mjs:612-614`, Q1861 — head of the
/// details: archive/FUNCTIONS_modules_B045.md.
#[must_use]
pub fn store_path(
    profile_dir: &str,
    save_filename: &str,
    join: impl FnOnce(&str, &str) -> String,
) -> String {
    join(profile_dir, save_filename)
}

// ---------------------------------------------------------------------------
// B331 (2026-12-19): state-трио ZenLiveFoldersManager —
// applyDefaultStateValues / writeStateToDisk / readStateFromDisk
// (ZenLiveFoldersManager.sys.mjs:564-570 / :626-633 / :616-624).
// Clean-room; no original code copied.
// ---------------------------------------------------------------------------

/// DEFAULT_FETCH_INTERVAL — `ZenLiveFoldersManager.sys.mjs:21` VERBATIM
/// (`30 * 60 * 1000` = 1800000; the `#applyDefaultStateValues` default).
pub const DEFAULT_FETCH_INTERVAL: u64 = 30 * 60 * 1000;

/// Folder-state carrier for `apply_default_state_values` (B331) — the
/// JS duck-typed `state` object's three default-managed keys. `None`
/// mirrors the JS `undefined`/absent domain. The OTHER caller keys
/// (e.g. `url`/`type` — the `:297` createLiveFolderForUrl-style caller
/// passes `{url, type}`) ride host-side — the flat Rust carrier keeps
/// only the three keys the JS function touches (probe A10).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FolderStateValues {
    /// JS `state.interval`.
    pub interval: Option<u64>,
    /// JS `state.lastFetched`.
    pub last_fetched: Option<u64>,
    /// JS `state.options`.
    pub options: Option<HashMap<String, String>>,
}

/// Clean-room port: `#applyDefaultStateValues(state)`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:564-570`,
/// Q1857 — size 7): `state.interval ||= DEFAULT_FETCH_INTERVAL;
/// state.lastFetched ||= 0; state.options ||= {}; return state;`.
/// The leading-`#` private convention DROPPED (B171). The mutation is
/// IN-PLACE and the SAME object returns (`&mut` mirror — probe A9
/// identity). QUIRKS (probe b331_probe.js 30/30 — Node
/// host-language reimplementation, FIRST run green): (1) `||=` is
/// FALSY assignment, NOT `??=` — `interval: 0` IS replaced with
/// 1800000 (A2/A11: null too); (2) `lastFetched ||= 0` is
/// value-wise a no-op for 0 (A4) and fills undefined (A5); (3) an
/// EMPTY OBJECT IS TRUTHY in JS — `options: {}` is KEPT with its
/// identity (A6), only undefined/null replace (A7/A8); (4) foreign
/// keys pass through untouched (A10 — duck typing; host-side domain).
pub fn apply_default_state_values(state: &mut FolderStateValues) {
    // JS :565 — state.interval ||= DEFAULT_FETCH_INTERVAL (falsy:
    // None AND Some(0) both replace).
    if state.interval.is_none_or(|v| v == 0) {
        state.interval = Some(DEFAULT_FETCH_INTERVAL);
    }
    // JS :566 — state.lastFetched ||= 0 (falsy → 0).
    if state.last_fetched.is_none_or(|v| v == 0) {
        state.last_fetched = Some(0);
    }
    // JS :567 — state.options ||= {} — an empty object is TRUTHY:
    // Some(anything) is KEPT; only None (undefined/null) replaces.
    if state.options.is_none() {
        state.options = Some(HashMap::new());
    }
    // JS :569 — return state (in-place; the &mut borrow IS the return).
}

/// Clean-room port: `#writeStateToDisk(data, soon = true)`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:626-633`,
/// Q1863 — size 8): `this.#file.data = data; if (soon) {
/// this.#file.saveSoon(); } else { this.#file._save(); }`. The data
/// rides as an opaque handle (the serialized state array — host
/// domain); `soon` rides host-RESOLVED (the `= true` default is the
/// host parameter default — the port takes the resolved bool; falsy
/// values map host-side — probe W7: `soon: 0` takes the `_save`
/// branch). QUIRKS (probe b331_probe.js 30/30): (1) the data
/// assignment is UNCONDITIONAL and BEFORE the branch (W3/W5 —
/// undefined data still assigns); (2) the branches are MUTUALLY
/// EXCLUSIVE — exactly one of saveSoon/_save fires (W6); (3) the
/// `_save` literal is VERBATIM (leading underscore — the member
/// name is wire data, B171 precedent for the FIELD, here the seam
/// name carries it).
pub fn write_state_to_disk(
    data: u64,
    set_file_data: impl FnOnce(u64),
    save_soon: impl FnOnce(),
    save_now: impl FnOnce(),
    soon: bool,
) {
    // JS :627 — this.#file.data = data (UNCONDITIONAL, before the branch).
    set_file_data(data);
    // JS :628-633 — if (soon) { this.#file.saveSoon(); } else {
    // this.#file._save(); } — falsy soon maps to the else-branch
    // host-side (W7).
    if soon {
        save_soon();
    } else {
        save_now();
    }
}

/// Clean-room port: `async #readStateFromDisk()`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:616-624`,
/// Q1862 — size 9): `this.#file = new lazy.JSONFile({ path:
/// this.#storePath, compression: "lz4" }); await this.#file.load();
/// return this.#file.data;`. ASYNC host-resolved (B205): the JSONFile
/// construction + the `await load()` leg are host-side — the seams
/// carry the ctor (path + compression), the load, and the data read.
/// VERBATIM literals: `compression: "lz4"` (:619) + the path rides
/// the DONE `store_path` port output (Q1861 — the `#storePath` field).
/// QUIRKS (probe b331_probe.js 30/30): (1) the file is constructed
/// ONCE per call (R4); (2) the order is ctor → load → data-read (R2);
/// (3) the return is the POST-load `file.data` (R3).
pub fn read_state_from_disk(
    store_path: &str,
    create_file: impl FnOnce(&str, &str) -> u64,
    load_file: impl FnOnce(u64),
    read_file_data: impl FnOnce(u64) -> u64,
) -> u64 {
    // JS :617-620 — this.#file = new lazy.JSONFile({ path:
    // this.#storePath, compression: "lz4" }); — "lz4" VERBATIM.
    let file = create_file(store_path, "lz4");
    // JS :622 — await this.#file.load() (host-resolved await).
    load_file(file);
    // JS :623 — return this.#file.data (post-load).
    read_file_data(file)
}

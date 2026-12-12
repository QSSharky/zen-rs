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

/// `dataWithoutCloning` getter (`dataWithoutCloning`,
/// `ZenSessionManager.sys.mjs:72-74`, Q1444).
///
/// Original observation: `get dataWithoutCloning() { return this.#sidebar; }`
/// — returns the `#sidebar` slot contents as-is. The contrast with the
/// sibling `data` getter (`:68-70`, `Cu.cloneInto(this.#sidebar, {})` — a
/// clone, queue Q1443, a separate position) pins the as-is contract: the
/// same slot value answers, never a copy. Observed reader: the session
/// manager's `#sidebarWithoutCloning` getter (`:472`, Q1460 — the only
/// `dataWithoutCloning` read site in `src/`). No DOM, no unknown kind.
#[must_use]
pub fn data_without_cloning(sidebar_object: &ZenSidebarObject) -> ZenSidebarState {
    sidebar_object.sidebar
}

/// `#sidebarWithoutCloning` getter (`sidebarWithoutCloning`,
/// `ZenSessionManager.sys.mjs:471-473`, Q1460).
///
/// Original observation: `get #sidebarWithoutCloning() { return
/// this.#sidebarObject.dataWithoutCloning; }` — a private `#` getter on the
/// session manager, queue position; modeled as a free function. The
/// receiver's `#sidebarObject` field (`:96`) is the injection seam: the
/// carrier is injected as the computed value, never fabricated. The body
/// delegates to the `nsZenSidebarObject.dataWithoutCloning` getter (Q1444)
/// — the distinct receiver chain (manager → `#sidebarObject` →
/// `dataWithoutCloning`) pins the position; the sibling `get #sidebar()`
/// (`:467-469`, delegates to the cloning `data` getter) and `set #sidebar`
/// (`:475-477`) are separate positions (name-matched to the compact-mode
/// `sidebar` unit in B014; equivalence unverified, recorded). The legacy
/// scaffold struct above (pre-audit mocks, `sidebar_without_cloning`
/// field) is not read by these units — recorded. No DOM, no unknown kind.
#[must_use]
pub fn sidebar_without_cloning(sidebar_object: &ZenSidebarObject) -> ZenSidebarState {
    data_without_cloning(sidebar_object)
}

/// `data` getter (`data`, `ZenSessionManager.sys.mjs:68-70`, Q1443).
///
/// Original observation: `get data() { return Cu.cloneInto(this.#sidebar,
/// {}); }` — a getter on `nsZenSidebarObject` answering a clone of the
/// `#sidebar` slot. `Cu` is a bare chrome global (the file's only imports
/// are `JSONFile` and `XPCOMUtils` — grep evidence; `Cu.cloneInto` is used
/// at `:69`, `:462`, `:524`, `:941`, `:1084`). The clone is the host seam:
/// injected as the `FnOnce` target over the slot value, never fabricated;
/// the `{}` target argument (a fresh empty target object — `cloneInto`'s
/// second parameter) folds into the seam (the host target always clones
/// into a new empty object — recorded). The contrast with the sibling
/// `dataWithoutCloning` getter (`:72-74`, as-is — Q1444, implemented) pins
/// the clone contract: the answer is the target's output, not the raw slot.
/// The clone's shape at the target boundary is host state (the carrier is
/// opaque — recorded). No DOM, no unknown kind beyond the seam.
#[must_use]
pub fn data(
    sidebar_object: &ZenSidebarObject,
    clone_into: impl FnOnce(ZenSidebarState) -> ZenSidebarState,
) -> ZenSidebarState {
    clone_into(sidebar_object.sidebar)
}

/// The `data` setter's input domain (`nsZenSidebarObject` `set data`,
/// `ZenSessionManager.sys.mjs:76-81`, Q1445).
///
/// The guard `typeof data !== "object"` splits the JS value domain in two:
/// the `Object` variant models the pass side (object values — `typeof`
/// `"object"`); `NotObject` models the fail side (the original throws).
/// `null` passes the guard in the original (`typeof null === "object"`) but
/// never reaches this setter through the observed producers — the sole
/// caller (`:476`, via `set #sidebar`) is fed by `:293`
/// (`this._dataFromFile || {}` — the falsy fold strips `null`/`undefined`),
/// `:439` (the slot value), `:502` and `:757` (object literals) — recorded,
/// not dropped. The fail side is reachable in principle through the file
/// domain (`:254` — `this._dataFromFile = this.#file.data`, a `JSONFile`
/// host read of untrusted file contents); the observed producers all pass
/// object-shaped values (inference, recorded).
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

/// `data` setter (`data`, `ZenSessionManager.sys.mjs:76-81`, Q1445).
///
/// Original observation:
/// ```js
/// set data(data) {
///     if (typeof data !== "object") {
///         throw new Error("Sidebar data must be an object");
///     }
///     this.#sidebar = data;
/// }
/// ```
/// The guard runs before the assignment — the order is observable: on the
/// fail side the `#sidebar` slot is untouched (the throw precedes the
/// write). The unit name deviates from the canonical name (`data`): both
/// the getter (Q1443) and the setter (Q1445) share the canonical name
/// `data`; the getter takes it, the setter is `set_data` (recorded — the
/// queue's Q1445 row is covered by canonical-name match on `data`, and the
/// setter's body is implemented here). The slot write is the carrier's
/// observed member `#sidebar` (`:66`). The observed callers of the manager's
/// `set #sidebar` (the sole `set data` caller at `:476`): `:293`, `:439`,
/// `:502`, `:757` (all object-shaped — inference, recorded; the input
/// domain enum above). `:626` (`this.#file.data = sidebar`) is a different
/// class — `#file` is a `JSONFile` (`:108`) — not this position. No DOM.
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

/// Clean-room port of the private `storeFilePath` getter
/// (`ZenSessionManager.sys.mjs:130-132`, Q2060).
///
/// Original observation:
/// ```js
/// get #storeFilePath() {
///     return PathUtils.join(PathUtils.profileDir, FILE_NAME);
/// }
/// ```
/// The getter joins the profile directory with the observed constant
/// `FILE_NAME` (`:49`: `"zen-sessions.jsonlz4"`, 20 chars) — the
/// session-store file of the manager. The JS class-private marker is a
/// visibility detail of the original class (host-side); the carrier
/// exposes the module-level function. `PathUtils.join` is injected as a
/// two-argument seam (same shape as the `mods_data_file` seam, B054).
/// Measured consumer: `:109` (the `path` field of the backup payload
/// object). No DOM, no FFI, no unsafe, no panic. Queue note: canonical
/// name `storeFilePath` covers 1 original position (Q2060).
#[must_use]
pub fn store_file_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, FILE_NAME)
}

/// Clean-room port of the private `backupFolderPath` getter
/// (`ZenSessionManager.sys.mjs:134-136`, Q2061).
///
/// Original observation:
/// ```js
/// get #backupFolderPath() {
///     return PathUtils.join(PathUtils.profileDir, "zen-sessions-backup");
/// }
/// ```
/// The getter joins the profile directory with the inline literal
/// `"zen-sessions-backup"` (19 chars) — the backup-folder path. Unlike
/// the sibling `storeFilePath` getter (Q2060), the original uses an
/// inline literal here instead of the named `FILE_NAME` constant
/// (recorded distinction, not normalized). The JS class-private marker
/// is a visibility detail of the original class (host-side); the
/// carrier exposes the module-level function. `PathUtils.join` is
/// injected as a two-argument seam. Measured consumers (8 occurrence
/// lines including the definition): `:106` (`backupTo` join), `:140`
/// and `:141` (the backup file list in `getBackupRecoveryOrder`),
/// `:143` (the `zen-sessions-` prefix join), `:145` (the
/// `IOUtils.getChildren` argument) and `:612` (the `cleanPath` join).
/// No DOM, no FFI, no unsafe, no panic. Queue note: canonical name
/// `backupFolderPath` covers 1 original position (Q2061).
#[must_use]
pub fn backup_folder_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String {
    join(profile_dir, "zen-sessions-backup")
}

/// Clean-room port of the private `debounceRegeneration` method
/// (`ZenSessionManager.sys.mjs:651-653`, Q2080).
///
/// Original observation:
/// ```js
/// #debounceRegeneration() {
///     this.#deferredBackupTask.arm();
/// }
/// ```
/// JSDoc (`:646-650`): "Called when the last known backup should be
/// deleted and a new one created. This uses the #deferredBackupTask to
/// debounce clusters of events that might cause such a regeneration to
/// occur." The method arms the `#deferredBackupTask` field (declared
/// `= null` at `:100`, constructed at `:118` as
/// `new lazy.DeferredTask(async () => {...})` — the lazily loaded
/// `DeferredTask` is not ported). The `arm()` call is injected as a
/// zero-argument seam; the deferral/debounce mechanics stay host-side.
/// Measured consumer (2 occurrence lines including the definition):
/// `:633` — the save flow, after
/// `lazy.ZenLiveFoldersManager.saveState(soon)` and before the
/// `this.log(...)` call. No DOM, no FFI, no unsafe, no panic. Queue
/// note: canonical name `debounceRegeneration` covers 1 original
/// position (Q2080).
pub fn debounce_regeneration(arm: impl FnOnce()) {
    arm()
}

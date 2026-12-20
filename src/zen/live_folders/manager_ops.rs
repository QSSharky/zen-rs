// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use std::collections::{HashMap, HashSet};

use super::lib::{
    apply_default_state_values, get_folder, FolderStateValues, LiveFolder, TabsState,
};

// ---------------------------------------------------------------------------
// B401 (2026-12-20): ZenLiveFoldersManager-триада —
// handleEvent / #onCommand / deleteFolder / saveState
// (ZenLiveFoldersManager.sys.mjs:114-135 / :136-157 / :401-428 /
// :635-680). Clean-room; no original code copied.
// ---------------------------------------------------------------------------

/// Clean-room port: `handleEvent(aEvent)`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:114-135`,
/// Q1843 — size 21): the event dispatcher — `switch (aEvent.type)`
/// over four case groups: `"TabUngrouped"`/`"TabClose"` (a
/// fall-through or-pattern) to `#onTabDismiss`, `"TabGroupRemoved"`
/// to `#onTabGroupRemoved`, `"command"` to `#onCommand`, `"click"`
/// to `#onActionButtonClick`. NO DEFAULT — an unknown type is
/// silently ignored (probe HE6-HE8). The event itself is host-side
/// DOM: the switch discriminant rides as `event_type`
/// (host-extract) and the four branch seams are ZERO-ARG — the
/// host closures capture the event (the B275/B273 dispatcher
/// precedent). All four callees are private `#` methods; three are
/// NOT_STARTED (Q1845/Q1846/Q1847) and the fourth (Q1844) is the
/// `on_command` port of THIS batch — the seam stays host-wired per
/// §2 (a DONE-port call of the same module is a BARE seam, never a
/// direct call). NON-FLAT export: the `handle_event` name collides
/// repo-wide — the canonical path is
/// `zen::live_folders::manager_ops::handle_event`.
pub fn handle_event(
    event_type: &str,
    on_tab_dismiss: impl FnOnce(),
    on_tab_group_removed: impl FnOnce(),
    on_command: impl FnOnce(),
    on_action_button_click: impl FnOnce(),
) {
    // JS :115 — switch (aEvent.type) — the case order VERBATIM.
    match event_type {
        // JS :116-120 — case "TabUngrouped": case "TabClose": —
        // the fall-through or-pattern (one branch).
        "TabUngrouped" | "TabClose" => on_tab_dismiss(),
        // JS :121-124 — case "TabGroupRemoved".
        "TabGroupRemoved" => on_tab_group_removed(),
        // JS :125-128 — case "command".
        "command" => on_command(),
        // JS :129-132 — case "click".
        "click" => on_action_button_click(),
        // NO DEFAULT (the JS switch ends at :133 without a default
        // case): unknown/empty/case-mismatched types are silently
        // ignored.
        _ => {}
    }
}

/// Clean-room port: `#onCommand(event)`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:136-157`,
/// Q1844 — size 21): a double switch with NO defaults on either
/// level. Outer: `event.target.id` — the only case is
/// `"cmd_zenNewLiveFolder"` (VERBATIM). Inner: the l10n id of
/// `event.sourceEvent.target` — NOTE: the inner switch reads the
/// SOURCE event's target (:139-140), NOT the command event's
/// target. Three l10n-id cases (VERBATIM) map to `createFolder`
/// calls: `"zen-live-folder-github-pull-requests"` to
/// `"github:pull-requests"`, `"zen-live-folder-github-issues"` to
/// `"github:issues"`, `"zen-live-folder-type-rss"` to `"rss"`.
/// `createFolder` (Q1851, NOT_STARTED) — host-wired seam carrying
/// the type string. Host-extract pair (§2): `target_id` =
/// `event.target.id`; `l10n_id` = the source-event
/// `getAttribute("data-l10n-id")` (null rides as None). QUIRKS
/// (probe b401_probe.js 43/43 — Node witness): (1) both switches
/// have NO default — an unknown target.id or an unknown/NULL
/// l10n-id is silently ignored (OC4-OC8); (2) the outer case has
/// no `break` — it is the last case, so unobservable; (3) the
/// getAttribute null and the empty string both fall through (no
/// case matches either).
// CLIPPY (recorded — FINDINGS): the OUTER switch is a SINGLE-case
// switch in the JS (:138 — the only case "cmd_zenNewLiveFolder") —
// clippy single_match would prefer `if target_id == "..."`; the
// match mirror is kept IN FORM (the nonminimal_bool precedent
// family: «JS form kept VERBATIM» — the no-default `_ => {}` arm
// pins the silent-ignore semantics of a case-less switch).
#[allow(clippy::single_match)]
pub fn on_command(target_id: &str, l10n_id: Option<&str>, create_folder: impl FnOnce(&str)) {
    // JS :137 — switch (event.target.id).
    match target_id {
        // JS :138 — case "cmd_zenNewLiveFolder" (VERBATIM).
        "cmd_zenNewLiveFolder" => {
            // JS :139-140 — const target = event.sourceEvent.target;
            // switch (target.getAttribute("data-l10n-id")): the
            // null rides as None, "" rides as Some("").
            match l10n_id {
                // JS :141-144.
                Some("zen-live-folder-github-pull-requests") => {
                    create_folder("github:pull-requests");
                }
                // JS :145-148.
                Some("zen-live-folder-github-issues") => {
                    create_folder("github:issues");
                }
                // JS :149-152.
                Some("zen-live-folder-type-rss") => create_folder("rss"),
                // NO DEFAULT (inner): None / "" / unknown — silent.
                _ => {}
            }
            // JS :154 — the outer case ends WITHOUT `break` — it is
            // the last case, so unobservable (QUIRK).
        }
        // NO DEFAULT (outer): silent ignore.
        _ => {}
    }
}

/// Clean-room port: `deleteFolder(id, deleteFolder = true)`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:401-428`,
/// Q1853 — size 28): the folder-removal leg — `get` the live
/// folder by id (absent → `false`, EVERY seam stays silent),
/// `stop()` it, map-delete, prefix-filter the dismissed items
/// (`${id}:`), then — only when `deleteFolder` — resolve the
/// browser folder via `getFolderForLiveFolder` and `delete()` it,
/// then `saveState()`, then `true`. The `deleteFolder = true`
/// default is host-resolved (§2 — the port takes the resolved
/// bool). The private manager fields ride as CONTAINER
/// PARAMETERS (`&mut HashMap` / `&mut HashSet` — the `get_folder`
/// `&HashMap` precedent: the sibling module cannot reach the
/// private struct fields). QUIRKS (probe b401_probe.js 43/43):
/// (1) the JS REPLACES the dismissed Set with a new one (identity
/// swap) — Rust retains in place (value-equivalent); (2) the
/// `folder.delete()` call (ZenFolder.mjs:174-183) is ASYNC and NOT
/// awaited in the JS — the promise floats (host-resolved,
/// B205/B257); (3) the `saveState()` call rides the JS `= true`
/// default (host-resolved). NOTE: `folder.delete()` has NO queue
/// row — an audit gap (recorded in FINDINGS).
#[allow(clippy::too_many_arguments)]
pub fn delete_folder(
    live_folders: &mut HashMap<String, LiveFolder>,
    dismissed_items: &mut HashSet<String>,
    id: &str,
    delete_folder: bool,
    stop: impl FnOnce(&LiveFolder),
    get_folder_for_live_folder: impl FnOnce(&str) -> Option<u64>,
    folder_delete: impl FnOnce(u64),
    save_state: impl FnOnce(),
) -> bool {
    // JS :402 — const liveFolder = this.liveFolders.get(id);
    // JS :403-405 — if (!liveFolder) { return false; }
    let live_folder_id = match live_folders.get(id) {
        Some(live_folder) => {
            // JS :407 — liveFolder.stop(); — Q1829
            // (ZenLiveFolder.sys.mjs:67-71, NOT_STARTED): a
            // host-wired seam over the folder object (the future
            // stop port or the stub). The folder is STILL in the
            // map at this point — the JS order is stop BEFORE
            // map-delete (probe DF7 pin).
            stop(live_folder);
            // JS :420 — this.getFolderForLiveFolder(liveFolder):
            // the Q1859 body (:592-604, NOT_STARTED) reads ONLY
            // liveFolder.id (:598) — the seam carries the OBJECT
            // id (not the map key) for strict fidelity.
            live_folder.id.clone()
        }
        None => return false,
    };

    // JS :408 — this.liveFolders.delete(id);
    live_folders.remove(id);

    // JS :410 — const prefix = `${id}:`; — the PARAMETER id.
    let prefix = format!("{id}:");

    // JS :412-417 — the dismissed-items prefix filter (the JS
    // source comment: «Remove the dismissed items associated with
    // the folder from the set»). QUIRK: the JS assigns a NEW Set
    // (identity swap); Rust retains in place — value-equivalent
    // (the identity is not observable here).
    dismissed_items.retain(|item_id| !item_id.starts_with(&prefix));

    // JS :419-424 — if (deleteFolder) { const folder =
    // this.getFolderForLiveFolder(liveFolder); if (folder) {
    // folder.delete(); } }
    if delete_folder {
        // Q1859 getFolderForLiveFolder (NOT_STARTED): returns the
        // folder handle (u64 — host domain) or None (the
        // `folder?.isZenFolder` false and the no-window legs,
        // :593-603).
        if let Some(folder) = get_folder_for_live_folder(&live_folder_id) {
            // JS :422 — folder.delete(); — ZenFolder.mjs:174-183
            // (ASYNC; the JS call is NOT awaited — the promise
            // floats; host-resolved, B205/B257). NO queue row
            // exists for this method — an audit gap (FINDINGS).
            folder_delete(folder);
        }
    }

    // JS :426 — this.saveState(); — Q1864 is DONE in THIS batch
    // (the same module): a BARE seam (§2 — the B255/B267
    // precedent, NOT a direct call); the host wires it to the
    // `save_state` port (`soon` rides the JS `= true` default,
    // host-resolved).
    save_state();

    // JS :427 — return true;
    true
}

/// The `data.push({...})` record carrier (JS :669-675) — the five
/// JS keys as fields. Built by `save_state`; the `write_state_to_disk`
/// BARE seam carries it (the host serializes it into the opaque u64
/// handle — the Q1863 doc: «the data rides as an opaque handle»).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveStateRecord {
    /// JS :670 — `id` (the map key the loop iterates).
    pub id: String,
    /// JS :671 — `type: liveFolder.constructor.type`. QUIRK: the JS
    /// reads the CLASS-STATIC field; the Rust mirror reads the
    /// per-instance `type_` — the host populates it per class
    /// (probe SS12: two instances of one class share the type).
    pub type_: String,
    /// JS :672 — `data: liveFolder.serialize()` — the opaque u64
    /// handle (the serialized state — host domain; the Q1898 rss
    /// serialize is DONE, the github one Q1884 NOT_STARTED).
    pub data: u64,
    /// JS :673 — `dismissedItems` (the per-folder prefix filter).
    pub dismissed_items: Vec<String>,
    /// JS :674 — `tabsState`. QUIRK (probe SS8): the JS stores the
    /// SAME array reference in the record AND on the live folder
    /// (`record.tabsState === liveFolder.tabsState`); the Rust
    /// mirror clones — value-equivalent (identity is not
    /// representable).
    pub tabs_state: Vec<TabsState>,
}

/// Clean-room port: `saveState(soon = true)`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:635-680`,
/// Q1864 — size 45): the persistence leg — guarded by
/// `#isInitialized` (§2 host-extract — the field is literally
/// enumerated), then per live folder: the dismissed-items prefix
/// filter, the `getFolderForLiveFolder` resolution (None → the
/// «Assume browser is quitting» RETURN — the ENTIRE save aborts),
/// the tabs-state extraction (the falsy item-id skip; the sublabel
/// null), the `tabsState` write-back (BEFORE the serialize — the
/// order is pinned), the record push — and finally the
/// `#writeStateToDisk(data, soon)` BARE seam. `soon` rides
/// host-resolved (the `= true` default parameter — the W7
/// precedent). QUIRKS (probe b401_probe.js 43/43): (1) the
/// folder-None abort DISCARDS the accumulated `data` (the write
/// fires ZERO times) while the earlier write-backs have ALREADY
/// happened (SS4 — partial side-effect plus full abort); (2) the
/// falsy item-id skip covers null AND the empty string (SS6);
/// (3) the JS Map iterates in INSERTION order — the Rust HashMap
/// is NONDETERMINISTIC (recorded, not fixed); (4) the tabsState
/// identity (SS8) — the record clone diverges from the write-back
/// (value-equivalent).
#[allow(clippy::too_many_arguments)]
pub fn save_state(
    is_initialized: bool,
    soon: bool,
    live_folders: &mut HashMap<String, LiveFolder>,
    dismissed_items: &HashSet<String>,
    get_folder_for_live_folder: &dyn Fn(&str) -> Option<u64>,
    get_tabs: &dyn Fn(u64) -> Vec<u64>,
    get_attribute: &dyn Fn(u64, &str) -> Option<String>,
    serialize: &dyn Fn(&LiveFolder) -> u64,
    write_state_to_disk: impl FnOnce(Vec<SaveStateRecord>, bool),
) {
    // JS :636-638 — if (!this.#isInitialized) { return; }
    if !is_initialized {
        return;
    }

    // JS :640 — let data = [];
    let mut data: Vec<SaveStateRecord> = Vec::new();

    // JS :641 — for (let [id, liveFolder] of this.liveFolders).
    // QUIRK: the JS Map iterates in INSERTION order; the Rust
    // HashMap is NONDETERMINISTIC — the record order may diverge
    // (recorded, not fixed — the FINDINGS order precedents).
    for (id, live_folder) in live_folders.iter_mut() {
        // JS :642 — const prefix = `${id}:`;
        let prefix = format!("{id}:");

        // JS :643-645 — const dismissedItems =
        // Array.from(this.dismissedItems).filter(itemId =>
        // itemId.startsWith(prefix)); QUIRK: the JS Set iteration
        // is insertion-ordered; the Rust HashSet is
        // NONDETERMINISTIC (same quirk family).
        let dismissed_items: Vec<String> = dismissed_items
            .iter()
            .filter(|item_id| item_id.starts_with(&prefix))
            .cloned()
            .collect();

        // JS :647 — const folder = this.getFolderForLiveFolder(
        // liveFolder); — Q1859 (NOT_STARTED) reads ONLY
        // liveFolder.id (:598) — the seam carries the object id.
        let folder = match get_folder_for_live_folder(&live_folder.id) {
            Some(folder) => folder,
            // JS :648-651 — if (!folder) { // Assume browser is
            // quitting. return; } — QUIRK: the RETURN aborts the
            // ENTIRE save — `data` is DISCARDED (the write seam
            // fires ZERO times), but the tabsState write-backs of
            // the folders processed BEFORE this point have ALREADY
            // happened (probe SS4 pin).
            None => return,
        };

        // JS :653 — const tabsState = [];
        let mut tabs_state: Vec<TabsState> = Vec::new();

        // JS :654 — for (const tab of folder.tabs) — the tab
        // handles ride the seam (the DOM collection is host
        // domain).
        for tab in get_tabs(folder) {
            // JS :655 — const itemId = tab.getAttribute(
            // "zen-live-folder-item-id"); — the attribute name
            // rides VERBATIM port-side (the two-argument FFI seam
            // precedent). JS :656-658 — if (!itemId) { continue; }
            // — FALSY: the null (None) AND the empty string both
            // skip.
            let item_id = match get_attribute(tab, "zen-live-folder-item-id") {
                Some(item_id) if !item_id.is_empty() => item_id,
                _ => continue,
            };

            // JS :660-663 — tabsState.push({ itemId, label:
            // tab.getAttribute("zen-show-sublabel") }); — the
            // sublabel read fires ONLY for tabs that pass the
            // itemId gate (the call order is observable). The
            // label rides Option — the JS getAttribute null is not
            // representable as String (probe SS7).
            let label = get_attribute(tab, "zen-show-sublabel");

            tabs_state.push(TabsState { item_id, label });
        }

        // JS :666-667 — «For UI manager to restore tabs state»
        // liveFolder.tabsState = tabsState; — the write-back
        // PRECEDES the serialize (:672) — the order is fixed
        // (probe SS4 depends on it).
        live_folder.tabs_state = tabs_state.clone();

        // JS :669-675 — data.push({ id, type:
        // liveFolder.constructor.type, data: liveFolder.serialize(),
        // dismissedItems, tabsState });
        data.push(SaveStateRecord {
            id: id.clone(),
            type_: live_folder.type_.clone(),
            data: serialize(live_folder),
            dismissed_items,
            tabs_state,
        });
    }

    // JS :678 — this.#writeStateToDisk(data, soon); — Q1863 is
    // DONE in the SAME module: a BARE seam (§2 — the B255/B267
    // precedent, NOT a direct call); the host wires it to the
    // `write_state_to_disk` port, serializing the carrier into the
    // opaque u64 handle (the Q1863 doc: «the data rides as an
    // opaque handle»). `soon` rides host-resolved (the `= true`
    // default parameter — the W7 precedent).
    write_state_to_disk(data, soon);
}

// ---------------------------------------------------------------------------
// B410 (2026-12-21): ZenLiveFoldersManager event-tail + sync-data пара —
// observe / #onActionButtonClick / #onTabGroupRemoved /
// getSyncableFolderData / adoptSyncedFolder
// (ZenLiveFoldersManager.sys.mjs:101-112 / :185-190 / :192-197 /
// :212-221 / :230-247). Clean-room; no original code copied.
// Дом — хвост THIS файла (B401-триада выше). Прецеденты: DIRECT-вызовы
// DONE-ног (get_folder Q1848 / apply_default_state_values Q1857 —
// чистые value-вычисления, B405 _should_show_tab / B409 get_gradient
// прецедент); side-effect DONE-вызовы (delete_folder Q1853 / save_state
// Q1864) — dispatch-/BARE-шов (B255/B267 + THIS-файл save_state →
// write_state_to_disk). Probe: /tmp/opencode/b410_probe.js (32/32).
// ---------------------------------------------------------------------------

/// Syncable-state carrier (Q1849 `getSyncableFolderData`) — the TWO
/// keys the JS `delete` removes (`state.lastFetched` /
/// `state.lastErrorId`). `None` = the key is ABSENT (after the
/// deletes the envelope ALWAYS carries None/None — the probe S2/S3
/// pins). The OTHER duck-typed keys (interval/options/repos/url...)
/// ride HOST-SIDE (the B331 FolderStateValues precedent — the flat
/// carrier keeps only the keys the JS function touches; the
/// `:217` spread-copy is value-preserving for them).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SyncableState {
    /// JS `state.lastFetched` (fetch timestamp — deleted → None).
    pub last_fetched: Option<u64>,
    /// JS `state.lastErrorId` (error id — deleted → None).
    pub last_error_id: Option<String>,
}

/// The `{ type, state }` envelope (Q1849 `:220`) — the sync payload
/// consumed by `adoptSyncedFolder` on ANOTHER device (the
/// round-trip pair; probe S2 type-pin: the static class type rides
/// VERBATIM).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncableEnvelope {
    /// JS `liveFolder.constructor.type` — the provider-class STATIC
    /// (probe S2b: "github"/"rss" — the host seam reads it off the
    /// found folder; the Rust `LiveFolder.type_` instance field is
    /// NOT the same JS read).
    pub folder_type: String,
    /// The syncable state (the two keys deleted; the rest host-side).
    pub state: SyncableState,
}

/// Clean-room port: `observe(_subject, topic, _data)`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:101-112`,
/// Q1842 — size 12): the observer body — `switch (topic)` over ONE
/// case `"wake_notification"` (sleep-wake: re-schedule every fetch)
/// and NO DEFAULT — an unknown topic silently passes (probe O2:
/// `"other-topic"`/`""`/`"Wake_Notification"` → 0 calls; the case
/// string is VERBATIM, case-sensitive). `_subject`/`_data` are
/// UNUSED by the body (probe O5 — host-side); the switch
/// discriminant rides as `topic` (host-extract). The iteration
/// calls `stop()` THEN `start()` per folder (the `:106-107` order —
/// probe O1 adjacency pin); both are ZenLiveFolder item-side
/// methods NOT_STARTED (Q1829 stop / Q1828 start) → host-wired
/// functional seams. QUIRK: `HashMap` iteration order is NOT the
/// JS `Map.values()` insertion order (the save_state
/// NONDETERMINISTIC precedent — recorded, NOT fixed); the
/// per-folder stop→start adjacency IS preserved (probe O1).
/// NON-FLAT export: the `observe` name collides repo-wide (7
/// definitions — boosts/marketplace/glance/sync/tracker precedents) — the
/// canonical path is `zen::live_folders::manager_ops::observe`
/// (the B401 handle_event pattern).
pub fn observe(
    topic: &str,
    live_folders: &HashMap<String, LiveFolder>,
    stop_folder: &dyn Fn(&LiveFolder),
    start_folder: &dyn Fn(&LiveFolder),
) {
    // JS :102 — switch (topic) — ONE case, NO default: unknown
    // topics silently pass (probe O2).
    if topic == "wake_notification" {
        // JS :105 — for (const liveFolder of this.liveFolders.values())
        // — the map VALUES in JS-insertion order; the Rust HashMap
        // order diverges (QUIRK above — the save_state precedent).
        for live_folder in live_folders.values() {
            // JS :106 — liveFolder.stop() — Q1829 seam.
            stop_folder(live_folder);
            // JS :107 — liveFolder.start() — Q1828 seam; the
            // stop→start order per folder is FIXED (probe O1).
            start_folder(live_folder);
        }
    }
    // JS :109 — break (the switch exit — the Rust if-block end IS
    // the exit; no fall-through exists).
}

/// Clean-room port: `#onActionButtonClick(event)`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:185-190`,
/// Q1846 — size 6): the action-button dispatcher — the leading-`#`
/// private convention DROPPED (B171). The event is host-side DOM:
/// the two `getAttribute` reads ride as facts (action_attr =
/// `event.target.getAttribute("live-folder-action")`, l10n_attr =
/// `event.target.getAttribute("data-l10n-id")` — `null` when the
/// attribute is absent, probe A2/A3). The folder lookup is the
/// DIRECT `get_folder` call (Q1848 DONE — the pure value lookup,
/// the B405/B409 precedent); a `null` id short-circuits (JS
/// `Map.get(null)` → undefined → the `?.` skips the dispatch,
/// probe A3/A4). The callee `onActionButtonClick` is the
/// ZenLiveFolder item-side method Q1833 NOT_STARTED → host-wired
/// functional seam carrying the folder + the l10n attribute.
/// QUIRK (facts-in contract): the JS `?.` short-circuit means the
/// l10n attribute is read ONLY when the folder is found (probe
/// A6: 0 reads on the miss path) — the host pre-extracts BOTH
/// attributes (`getAttribute` is pure — no observable divergence;
/// the B408 on_mousedown facts-in precedent).
pub fn on_action_button_click(
    action_attr: Option<&str>,
    l10n_attr: Option<&str>,
    live_folders: &HashMap<String, LiveFolder>,
    on_action_button_click: &dyn Fn(&LiveFolder, Option<&str>),
) {
    // JS :186-187 — const liveFolderId =
    // event.target.getAttribute("live-folder-action");
    // this.getFolder(liveFolderId) — the null id → None leg mirrors
    // Map.get(null) → undefined (probe A3).
    let live_folder = action_attr.and_then(|id| get_folder(live_folders, id));
    // JS :187-189 — ?.onActionButtonClick(
    // event.target.getAttribute("data-l10n-id"));
    // — the `?.` short-circuit: NO dispatch on a nullish folder
    // (probe A4/A6); the l10n attribute rides as the fact (the
    // QUIRK above).
    if let Some(live_folder) = live_folder {
        on_action_button_click(live_folder, l10n_attr);
    }
}

/// Clean-room port: `#onTabGroupRemoved(event)`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:192-197`,
/// Q1847 — size 6): the tab-group-removal gate — the leading-`#`
/// private convention DROPPED (B171). The event is host-side DOM:
/// `tabGroup.isLiveFolder` (the truthy gate `:194` — probe G3:
/// ANY truthy value dispatches, NOT strict `=== true`; the
/// facts-in contract host-extracts it to `bool`) and `tabGroup.id`
/// (VERBATIM forwarded — the empty id included, probe G4). The
/// callee `deleteFolder(tabGroup.id, false)` is Q1853 DONE in
/// THIS module — but the call is side-effectful with an 8-arg
/// fan-out (dismissed_items + 4 seams) → the B406/B407 dispatch-
/// seam precedent (NOT a direct call); the `false` second
/// argument rides HOST-RESOLVED at wiring time (the delete_folder
/// doc: «the `= true` default is host-resolved» — here the call
/// site passes `false` VERBATIM, probe G1/G4 pin).
pub fn on_tab_group_removed(
    is_live_folder: bool,
    tab_group_id: &str,
    delete_folder: impl FnOnce(&str),
) {
    // JS :194 — if (tabGroup.isLiveFolder) — the TRUTHY gate
    // (probe G3: truthy non-boolean dispatches; falsy 0/""/null/
    // undefined/NaN do NOT).
    if is_live_folder {
        // JS :195 — this.deleteFolder(tabGroup.id, false);
        // — the dispatch seam (the `false` literal host-resolved).
        delete_folder(tab_group_id);
    }
}

/// Clean-room port: `getSyncableFolderData(id)`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:212-221`,
/// Q1849 — size 10): the sync-export leg — `liveFolders.get(id)`
/// DIRECT map access (`:213` uses `this.liveFolders.get`, NOT
/// `this.getFolder` — the delete_folder `:402` same pattern); the
/// falsy gate `!liveFolder` → `None` (the Rust Option mirror — an
/// object is always truthy, probe S1). The `:217` spread-copy
/// `{ ...liveFolder.serialize().state }` rides as the OWNED
/// carrier from the `serialize_state` seam (the provider-specific
/// `serialize()` method — Q1884 Github NOT_STARTED / Q1898 Rss
/// DONE — host-wired; the ORIGINAL state object is NOT mutated,
/// probe S4). The two `delete` operations (`:218-219`) set the
/// carrier keys to `None` (absence; probe S2/S3 — the no-op leg
/// when the keys are already absent). The `:220` envelope reads
/// `liveFolder.constructor.type` (the class STATIC — the
/// `constructor_type` seam; the Rust `type_` instance field is a
/// DIFFERENT JS read) AFTER the deletes (the `:220` position —
/// probe S5 order pin: serialize BEFORE the type read).
/// Round-trip: the envelope is the `adoptSyncedFolder` input on
/// another device (probe D4/D5 pair).
pub fn get_syncable_folder_data(
    live_folders: &HashMap<String, LiveFolder>,
    id: &str,
    serialize_state: &dyn Fn(&LiveFolder) -> SyncableState,
    constructor_type: &dyn Fn(&LiveFolder) -> String,
) -> Option<SyncableEnvelope> {
    // JS :213-216 — const liveFolder = this.liveFolders.get(id);
    // if (!liveFolder) { return null; } — the `?` mirrors the
    // falsy gate (the clippy question_mark form; the Option
    // return carries None).
    let live_folder = live_folders.get(id)?;
    // JS :217 — const state = { ...liveFolder.serialize().state };
    // — the spread-copy: the seam returns the OWNED carrier (the
    // original host object untouched — probe S4); the foreign
    // duck-typed keys ride host-side (the carrier doc).
    let mut state = serialize_state(live_folder);
    // JS :218-219 — delete state.lastFetched;
    // delete state.lastErrorId;
    // — delete = key ABSENCE → None (probe S2/S3).
    state.last_fetched = None;
    state.last_error_id = None;
    // JS :220 — return { type: liveFolder.constructor.type, state };
    // — the static class type AFTER the deletes (probe S5).
    let folder_type = constructor_type(live_folder);
    Some(SyncableEnvelope { folder_type, state })
}

/// Clean-room port: `adoptSyncedFolder(id, { type, state } = {})`
/// (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:230-247`,
/// Q1850 — size 18): the sync-import leg — the async twin of
/// `getSyncableFolderData` (the round-trip pair). The
/// `await this.stateRestored.promise` (`:231`) is HOST-SIDE
/// (the B205/B257 host-resolved-seam convention — the promise is
/// NOT modeled; B406 async-стёрт precedent: the host resolves the
/// sync barrier BEFORE the call). The `= {}` default
/// destructuring: config absent → BOTH keys undefined — the
/// facts-in contract carries two separate Options
/// (`provider_type`/`state`); config `null` THROWS in the JS
/// (destructuring null — a host-contract violation, NOT
/// representable; documented). The `:232-234` has-gate fires
/// BEFORE the registry read (probe D7 order). The `registry.get`
/// (`:235`) returns the provider CLASS — an opaque u64 handle
/// (None mirrors undefined — probe D2); the `!ProviderClass || !state`
/// falsy gate (`:236-238` — the state domain is object-or-absent:
/// None gates, Some(anything) — INCLUDING the empty carrier —
/// passes, probe D10). The `:239-243` construction: the `{ ...state }`
/// spread is the carrier CLONE (the ORIGINAL untouched — probe
/// D6) fed through `apply_default_state_values` (Q1857 DONE — the
/// DIRECT pure value call, the B405/B409 precedent; the `||=`
/// FALSY quirks are THAT port's domain) and the
/// `construct_provider` seam builds the folder (the ctor facts
/// `{ id, state, manager }` — the `manager: this` rides
/// host-side). The `:244-246` tail: insert (set) BEFORE start
/// (probe D8 — the start seam receives the INSERTED folder),
/// then `saveState()` — Q1864 DONE but side-effectful → the
/// BARE dispatch seam (the B255/B267 + THIS-file delete_folder →
/// save_state precedent; the 9-arg fan-out rides host-side).
#[allow(clippy::too_many_arguments)]
pub fn adopt_synced_folder(
    id: &str,
    provider_type: Option<&str>,
    state: Option<FolderStateValues>,
    live_folders: &mut HashMap<String, LiveFolder>,
    registry_get: &dyn Fn(Option<&str>) -> Option<u64>,
    construct_provider: &dyn Fn(u64, &str, &FolderStateValues) -> LiveFolder,
    start_provider: &dyn Fn(&LiveFolder),
    save_state: impl FnOnce(),
) {
    // JS :231 — await this.stateRestored.promise — host-side
    // (the convention above; the port body starts AFTER the
    // barrier).
    // JS :232-234 — if (this.liveFolders.has(id)) { return; }
    if live_folders.contains_key(id) {
        return;
    }
    // JS :235 — const ProviderClass = this.registry.get(type);
    // — type undefined → Map.get(undefined) → undefined (probe
    // D4; the host wires None → None).
    let provider_class = registry_get(provider_type);
    // JS :236-238 — if (!ProviderClass || !state) { return; }
    // — the falsy gate: None mirrors undefined (the object domain).
    let (Some(provider_class), Some(state)) = (provider_class, state) else {
        return;
    };
    // JS :240-241 — state: this.#applyDefaultStateValues({ ...state })
    // — the spread-copy is the carrier CLONE (the ORIGINAL
    // untouched — probe D6); Q1857 DONE direct call (the pure
    // value transformation — the B405/B409 precedent).
    let mut ctor_state = state.clone();
    apply_default_state_values(&mut ctor_state);
    // JS :239/242-243 — const liveFolder = new ProviderClass({
    // id, state, manager: this }); — the constructor dispatch
    // (the class handle + the ctor facts; `manager: this` rides
    // host-side in the wired closure).
    let live_folder = construct_provider(provider_class, id, &ctor_state);
    // JS :244 — this.liveFolders.set(id, liveFolder);
    live_folders.insert(id.to_string(), live_folder);
    // JS :245 — liveFolder.start(); — Q1828 seam; the get-after-
    // insert CANNOT miss (the just-inserted key — the if-let
    // mirror avoids expect/panic); the set→start order is FIXED
    // (probe D8).
    if let Some(live_folder) = live_folders.get(id) {
        start_provider(live_folder);
    }
    // JS :246 — this.saveState(); — the BARE dispatch seam
    // (Q1864 DONE side-effectful — the B255/B267 precedent; the
    // parameter name shadows the module fn — the delete_folder
    // save_state same pattern).
    save_state();
}

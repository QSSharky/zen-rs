// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B231: the ZenSpacesSyncEngine accessor family
// --- (ZenSpacesSync.sys.mjs :140/:144/:148/:154/:178) —
// --- Q2909/Q2910/Q2911/Q2912/Q2915 — 5 порта (QUESTIONS #26;
// --- проба b231_probe.js PROBE_OK). DEFERRED (QUESTIONS #26):
// --- Q2896 itemExists (канон item_exists не уникален — порт уже
// --- существует в mod.rs; строка заблокирована коллизией),
// --- Q2901/Q2902 ignoreAll getter+setter (канон ignore_all ×2
// --- строк — решение 1 пакета 2026-12-18: второй top-level порт
// --- в НОВОМ модуле, последующая итерация), семья observer
// --- tracker (Q2903 onStart / Q2904 onStop / Q2905 observe).
// --- Q2906/Q2907/Q2908 _storeObj/_trackerObj/_recordObj —
// --- МОДЕЛИРОВАНЫ В B341 (решение 4 пакета 2026-12-18:
// --- class-reference = host-handle opaque u64; см. хвост файла).

use std::collections::{HashMap, HashSet};

/// Clean-room port: the engine version getter
/// (`get version()` — `src/zen/sync/ZenSpacesSync.sys.mjs:140`,
/// Q2909 — size 3): the VERBATIM constant 3 (the ambient SyncEngine
/// base contract consumes it — host-side). Probe b231_probe.js P1
/// witnesses (exact constant + strict type pin).
#[must_use]
pub fn version() -> u32 {
    // JS: return 3; — the VERBATIM literal.
    3
}

/// Clean-room port: the sync priority getter
/// (`get syncPriority()` — `src/zen/sync/ZenSpacesSync.sys.mjs:144`,
/// Q2910 — size 3): the VERBATIM constant 8 (the ambient SyncEngine
/// base contract consumes it — host-side). Probe b231_probe.js P1
/// witnesses (exact constant + strict type pin).
#[must_use]
pub fn sync_priority() -> u32 {
    // JS: return 8; — the VERBATIM literal.
    8
}

/// Clean-room port: the skipped-record flag getter
/// (`get allowSkippedRecord()` — `src/zen/sync/ZenSpacesSync.sys
/// .mjs:148`, Q2911 — size 5): the VERBATIM constant true. Design
/// rationale (the JS comment, paraphrased): a record that
/// persistently fails to upload is skipped; the snapshot diff
/// retries it on every following sync anyway. Probe b231_probe.js
/// P1 witnesses (exact flag + strict boolean type).
#[must_use]
pub fn allow_skipped_record() -> bool {
    // JS: return true; — the VERBATIM literal.
    true
}

/// Clean-room port: the changed-ids delegation
/// (`async getChangedIDs()` — `src/zen/sync/ZenSpacesSync.sys.mjs
/// :154`, Q2912 — size 3 — ASYNC): ONE delegation leg — the model
/// result flows VERBATIM through the port (the body carries NO
/// await — the async Promise wrapper is host-side; B224
/// sync-port convention). The seam mirrors the model signature
/// (compute_changed_ids → HashMap<String, u64>). NAME-COLLISION
/// NOTE: the canonical get_changed_ids ALSO names the queue row
/// Q2591 (ZenSpaceBookmarksStorage.js:216 — a different body: DB
/// query + row loop); attribution here goes by the test-citation
/// :154 + sim-winner (probe b231_probe.js P2 witnesses).
#[must_use]
pub fn get_changed_ids(
    compute_changed_ids: impl FnOnce() -> HashMap<String, u64>,
) -> HashMap<String, u64> {
    // JS: return ZenSpacesSyncModel.computeChangedIDs(); — the
    // single delegation leg; the result flows verbatim.
    compute_changed_ids()
}

/// Clean-room port: the records-written delegate
/// (`async _onRecordsWritten(succeeded)` —
/// `src/zen/sync/ZenSpacesSync.sys.mjs:178`, Q2915 — size 3 —
/// ASYNC): ONE delegation leg — the succeeded array flows VERBATIM
/// into the model markUploaded; NO return value (the JS call has
/// no .then — the seam carries none, B228 lesson). The async
/// Promise wrapper is host-side (B224 sync-port convention). The
/// seam mirrors the model signature (mark_uploaded takes
/// Vec<String> by value). Leading-`_` dropped by the canonicalizer
/// (B171 pattern). Probe b231_probe.js P3 witnesses.
pub fn on_records_written(succeeded: Vec<String>, mark_uploaded: impl FnOnce(Vec<String>)) {
    // JS: ZenSpacesSyncModel.markUploaded(succeeded); — the single
    // delegation leg; no return.
    mark_uploaded(succeeded);
}

// --- B341: the ZenSpacesSyncEngine REMAINDER family
// --- (ZenSpacesSync.sys.mjs :128/:132/:136/:158) —
// --- Q2906/Q2907/Q2908/Q2913 — 4 порта (решение 4 пакета
// --- 2026-12-18: class-reference getters = host-handle opaque u64;
// --- проба b341_probe.js 18/18). Intra-family расширение
// --- (space_routing.rs прецедент: модуль уже нёс порты семьи).

/// Clean-room port: the store-class reference getter
/// (`get _storeObj()` — `src/zen/sync/ZenSpacesSync.sys.mjs:128`,
/// Q2906 — size 3): the getter returns the module-level
/// `ZenSpacesSyncStore` class reference VERBATIM — no guard, no
/// transform. Clean-room model (the package decision 4, 2026-12-18 —
/// QUESTIONS.md): the host conducts the real class reference as an
/// opaque u64 handle (the injected-value precedent — `database`
/// Q3104; the B238 route-handle precedent); the port rides it back
/// unchanged. The port fabricates NO class value (the B231 GOAL
/// prohibition — фабрикация типа-значения класса запрещена).
/// Leading-`_` dropped by the canonicalizer (B171 pattern). Probe
/// b341_probe.js SO1-SO4.
#[must_use]
pub fn store_obj(store_handle: u64) -> u64 {
    // JS: return ZenSpacesSyncStore; — the class reference rides back
    // VERBATIM (the host conducts it as the opaque handle).
    store_handle
}

/// Clean-room port: the tracker-class reference getter
/// (`get _trackerObj()` — `src/zen/sync/ZenSpacesSync.sys.mjs:132`,
/// Q2907 — size 3): the same class-reference contract as
/// `store_obj` (Q2906) — the module-level `ZenSpacesSyncTracker`
/// reference rides back VERBATIM through the host-conducted opaque
/// u64 handle (the package decision 4, 2026-12-18). Probe
/// b341_probe.js SO1/SO2/SO4.
#[must_use]
pub fn tracker_obj(tracker_handle: u64) -> u64 {
    // JS: return ZenSpacesSyncTracker; — the class reference rides
    // back VERBATIM (the host conducts it as the opaque handle).
    tracker_handle
}

/// Clean-room port: the record-class reference getter
/// (`get _recordObj()` — `src/zen/sync/ZenSpacesSync.sys.mjs:136`,
/// Q2908 — size 3): the same class-reference contract as
/// `store_obj` (Q2906) — the module-level `ZenSpacesSyncRecord`
/// reference rides back VERBATIM through the host-conducted opaque
/// u64 handle (the package decision 4, 2026-12-18). Probe
/// b341_probe.js SO1/SO2/SO3.
#[must_use]
pub fn record_obj(record_handle: u64) -> u64 {
    // JS: return ZenSpacesSyncRecord; — the class reference rides
    // back VERBATIM (the host conducts it as the opaque handle).
    record_handle
}

/// Clean-room port: the reconciliation override
/// (`async _reconcile(item)` — `src/zen/sync/ZenSpacesSync.sys.mjs
/// :158`, Q2913 — size 17 — ASYNC with NO internal await — B224
/// sync-port convention): the body removes the accepted record id
/// from the base SyncEngine `_modified` outgoing set and answers the
/// VERBATIM true — the incoming record always applies (the design
/// comment `:159-172`: the base reconciliation would wrongly drop
/// incoming changes whose id is also in the local changed set; an
/// accepted id must leave the outgoing set so a later upload in the
/// same sync cannot overwrite the accepted record with stale
/// pre-apply state). Carrier: `item_id` ONLY — the body reads the
/// `.id` field (the space_element principle — the carrier holds the
/// READ fields; the host maps the item to its id). The `_modified`
/// set rides as the host-extracted `HashSet` (JS `Set` semantics —
/// uniqueness; an ABSENT id is a delete no-op). Written-state
/// convention (the B338 `on_download_added` precedent): the port
/// CONSUMES the input set and returns the NEW state + verdict — the
/// JS in-place mutation of `this._modified` is host-applied. The
/// EMPTY-STRING id is a REGULAR key — this body carries NO falsy
/// guard (the learner family's `!commandId` guard is NOT here;
/// `Set.delete("")` removes a present empty key). Leading-`_`
/// dropped by the canonicalizer (B171 pattern). Probe
/// b341_probe.js RC1-RC10.
#[must_use]
pub fn reconcile(mut modified: HashSet<String>, item_id: String) -> (HashSet<String>, bool) {
    // JS: this._modified.delete(item.id); — Set.delete removes the id
    // when present (an absent id is a no-op); the JS delete-return is
    // discarded by the body.
    modified.remove(&item_id);
    // JS: return true; — the VERBATIM verdict literal (the incoming
    // record always applies).
    (modified, true)
}

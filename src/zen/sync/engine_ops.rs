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
// --- строк), Q2906/Q2907/Q2908 _storeObj/_trackerObj/_recordObj
// --- (геттеры ссылок на классы — в Rust нет первоклассных
// --- значений классов), семья observer tracker (Q2903 onStart /
// --- Q2904 onStop / Q2905 observe).

use std::collections::HashMap;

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

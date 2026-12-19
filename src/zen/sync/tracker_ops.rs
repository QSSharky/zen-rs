// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Disposition of a `ZenSpacesSyncTracker` engine-op override; observed
/// empty contract.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncTrackerOpDisposition {
    /// The tracker hook has no behavior in the Spaces sync engine.
    NoBehavior,
}

/// Clean-room `trackRemainingChanges()` of `ZenSpacesSyncTracker`. Original `src/zen/sync/ZenSpacesSync.sys.mjs:176`
/// details: FUNCTIONS.md (track_remaining_changes).
#[must_use]
pub fn track_remaining_changes() -> SyncTrackerOpDisposition {
    SyncTrackerOpDisposition::NoBehavior
}

// --- Q2901: ignoreAll (ZenSpacesSync.sys.mjs:85) ---

/// Clean-room port: the `ignoreAll` getter (`get ignoreAll() { return
/// this._ignoreAll; }`, `src/zen/sync/ZenSpacesSync.sys.mjs:85`,
/// Q2901 — size 3, SYNC, dom=no ffi=no): the identity read of the
/// tracker's own `_ignoreAll` field (initial `false` per the class
/// field). The B092 `editing_workspace_id` getter precedent (state
/// reference in, value out, `#[must_use]` on the pure read). The
/// `score` member of the same `this` belongs to the EXTERNAL
/// services-sync `Tracker` base class (:5-9 import — host-extract,
/// FINDINGS record). Siblings (name-only — the B169 audit lesson):
/// the setter port `set_ignore_all` (Q2902) and the observer
/// `observe` (Q2905 — the direct consumer of this read, probe
/// b352_probe.js G1-G7).
#[must_use]
pub fn ignore_all(ignore_all: &bool) -> bool {
    // JS :86 — return this._ignoreAll;
    *ignore_all
}

// --- Q2902: ignoreAll (ZenSpacesSync.sys.mjs:89) ---

/// Clean-room port: the `ignoreAll` setter (`set ignoreAll(value) {
/// this._ignoreAll = value; }`, `src/zen/sync/ZenSpacesSync.sys.mjs:89`,
/// Q2902 — size 3, SYNC, dom=no ffi=no): the identity write of the
/// tracker's own `_ignoreAll` field. The B325 `set_data` setter
/// precedent (the JS-accessor does NOT map to the Rust name — the
/// queue canonical `ignore_all` is taken by the getter head; this
/// row stays NOT_STARTED per the B303/B325 conservative default —
/// the port stays in code with tests). The value rides VERBATIM —
/// no coercion, no guard (probe b352_probe.js S1-S7; S6 — the
/// setter returns `undefined`, the Rust `()`). Sibling (name-only):
/// the getter `ignore_all` (Q2901).
pub fn set_ignore_all(ignore_all: &mut bool, value: bool) {
    // JS :90 — this._ignoreAll = value;
    *ignore_all = value;
}

// --- Q2905: observe (ZenSpacesSync.sys.mjs:105) ---

/// VERBATIM topic constant of the ZenSpacesSyncModel module
/// (`export const SIDEBAR_COLLECTED_TOPIC = "zen-sidebar-data-collected";`,
/// `src/zen/sync/ZenSpacesSyncModel.sys.mjs:45`) — the comparison
/// operand of the observer's invalidate leg (:109). The B351
/// SKIP_TYPE constants precedent (in-repo export, name kept).
pub const SIDEBAR_COLLECTED_TOPIC: &str = "zen-sidebar-data-collected";

/// Clean-room port: the `observe(subject, topic)` application-observer
/// method (`src/zen/sync/ZenSpacesSync.sys.mjs:105`, Q2905 — size 16,
/// SYNC, dom=no ffi=no): the early-return guard on the host-extracted
/// `ignoreAll` read (:106 — the getter call is host-side, Q2901 port),
/// the topic-STRICT invalidate leg (`!==` — probe O4: case-sensitive;
/// the `ZenSpacesSyncModel.invalidate()` call :110 — seam; the sibling
/// Q2949 row is canonical-name-collision, the CALL itself is a plain
/// seam), and the try/catch pending leg (:112-119): `hasPendingChanges`
/// `Err` (the JS throw) routes to the error log WITHOUT the score bump
/// (probe O7/O9 — the invalidate fires BEFORE the try, so the throw
/// path keeps it). The `subject` parameter is DEAD (never read —
/// recorded, not fixed; the glance `observe` Q1218 precedent). SEAMS:
/// `score` — the caller-owned external-base field (`this.score +=`,
/// :115 — `+=` accumulates, probe O8); `score_increment` — the
/// SCORE_INCREMENT_XLARGE ambient import (:11 — the EXTERNAL
/// services-sync constant, value not in the repo, host-resolved,
/// FINDINGS record); `sync_log` — the `syncLog` module import (:14 —
/// the syncDebug gate rides host-side inside the seam, the B333
/// sync_log precedent; the message template :114 is VERBATIM with the
/// topic interpolation, probe O10); `log_error` — the `console.error`
/// catch leg (:118 — the caught object `e` rides host-side, the
/// message VERBATIM, probe O11). The 8-argument fan-out — the B090
/// `#[allow(clippy::too_many_arguments)]` precedent. Probes
/// b352_probe.js O1-O12.
#[allow(clippy::too_many_arguments)]
pub fn observe(
    ignore_all: bool,
    topic: &str,
    score: &mut f64,
    score_increment: f64,
    invalidate: impl FnOnce(),
    has_pending_changes: impl FnOnce() -> Result<bool, ()>,
    sync_log: impl FnOnce(String),
    log_error: impl FnOnce(String),
) {
    // JS :106-108 — if (this.ignoreAll) { return; }
    if ignore_all {
        return;
    }
    // JS :109-111 — if (topic !== SIDEBAR_COLLECTED_TOPIC) {
    //     ZenSpacesSyncModel.invalidate();
    // }
    if topic != SIDEBAR_COLLECTED_TOPIC {
        invalidate();
    }
    // JS :112-119 — try { if (ZenSpacesSyncModel.hasPendingChanges()) {
    //     syncLog(`tracker: pending changes after ${topic}, requesting sync`);
    //     this.score += SCORE_INCREMENT_XLARGE;
    //   } } catch (e) { console.error("ZenSpacesSync: change detection failed:", e); }
    match has_pending_changes() {
        Ok(true) => {
            // JS :114 — syncLog(`tracker: pending changes after ${topic}, requesting sync`);
            sync_log(format!(
                "tracker: pending changes after {topic}, requesting sync"
            ));
            // JS :115 — this.score += SCORE_INCREMENT_XLARGE;
            *score += score_increment;
        }
        Ok(false) => {}
        Err(()) => {
            // JS :118 — console.error("ZenSpacesSync: change detection failed:", e);
            // — the caught object rides host-side (the B333 rest-args
            // precedent); the message rides VERBATIM.
            log_error("ZenSpacesSync: change detection failed:".to_string());
        }
    }
}

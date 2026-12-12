// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `observe()` of `gZenMarketplaceManager`.
///
/// Original `src/browser/components/preferences/zen-settings.js:144-146`:
/// `async observe() { await this._buildModsList(); }` — the marketplace
/// manager's preference-observer hook (observer registered against
/// `gZenMods.updatePref`; removal at `:41`). The observable contract is:
/// one `observe()` performs exactly one `_buildModsList()` build. The
/// builder is injected as `impl FnOnce()` (same closure-injection precedent
/// as `active_when_days`); its internal guards (`!this.modsList`,
/// `_doNotRebuildModsList`, `:308-318`) belong to the separate
/// `_buildModsList` position and are not modeled here. Recorded inferences:
/// the JS `await` async ordering and the `Services.prefs` observer
/// registration are outside the modeled domain (no FFI, no event loop); the
/// synchronous call-once contract is what this unit asserts. No DOM, no
/// `modsList` element, no `gZenMods` access.
///
/// Queue note: the canonical name `observe` covers 12 original positions
/// (Q0004 here plus Q0411/Q0417/Q0447/Q0613/Q0660/Q0980/Q1264/Q1286/Q1479/
/// Q1984 with distinct bodies, sizes 5-27); name-based matching marks them
/// DONE with `equivalence unverified` notes — only this zen-settings.js:144
/// contract is modeled here; the other bodies are rework candidates,
/// recorded not dropped.
pub fn observe(build_mods_list: impl FnOnce()) {
    build_mods_list();
}

/// File-import picker timeout, milliseconds.
///
/// Original `src/browser/components/preferences/zen-settings.js:219`:
/// `setTimeout(() => { ... }, 60000)` inside the `_importThemes()` promise
/// executor.
pub const IMPORT_TIMEOUT_MS: u64 = 60_000;

/// Event observed on the file-import picker promise; the three outcomes the
/// executor arms listeners/timer for (`zen-settings.js:206-226`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileImportEvent {
    /// The `change` listener fired on the file input (`:208-214`).
    FileSelected,
    /// The 60000 ms timeout callback ran (`:216-221`).
    TimeoutReached,
    /// The `cancel` listener fired on the file input (`:223-226`).
    Cancelled,
}

/// Resolution of the file-import promise for an observed event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileImportResolution {
    /// `resolve(file)` — the awaiting side proceeds with the chosen file
    /// (`:213`).
    ResolveFile,
    /// `resolve(null)` after the warn "Import timeout reached, aborting."
    /// (`:217-220`); the awaiting side aborts via `if (!file) { return; }`
    /// (`:231-233`).
    ResolveNullAbort,
    /// No resolution: the timeout is cleared and the promise stays pending —
    /// the awaiting side never wakes (recorded observation quirk of the
    /// original `:223-226`: the cancel listener calls `clearTimeout(timeout)`
    /// but never `resolve`).
    PendingForever,
}

/// Outcome of one observed event on the import promise: the resolution plus
/// whether a pending timeout was cleared on this path (`timeout_cleared`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileImportOutcome {
    pub resolution: FileImportResolution,
    pub timeout_cleared: bool,
}

/// Clean-room `Promise` construction inside `gZenMarketplaceManager._importThemes()`.
///
/// Original `src/browser/components/preferences/zen-settings.js:206-221`:
/// `const filePromise = new Promise(resolve => { input.addEventListener(
/// "change", ...); timeout = setTimeout(..., 60000); });` — the queue's
/// canonical name `Promise` covers the JS host built-in constructor call at
/// this position. This unit models only the observed Zen contract of the
/// construction, resolved exactly once per event: `change` → `resolve(file)`
/// after clearing the pending timeout (`if (timeout) clearTimeout(timeout)`,
/// `:209-211`; the executor runs synchronously, so on any later event the
/// timeout exists); 60000 ms → `resolve(null)` with the abort warn; `cancel`
/// → `clearTimeout` only, promise stays pending (quirk recorded, not
/// "fixed"). No JS runtime semantics fabricated: no then/await machinery, no
/// event loop, no timer thread — the pure decision for an observed event is
/// the observable contract. `event.target.files[0]`, `file.text()`,
/// `JSON.parse`, `window.ZenInstallMod` (`:235-243`) are separate positions,
/// not modeled. No DOM, no FFI, no panic (enum-only domain).
#[must_use]
pub fn promise(event: FileImportEvent) -> FileImportOutcome {
    match event {
        FileImportEvent::FileSelected => FileImportOutcome {
            resolution: FileImportResolution::ResolveFile,
            timeout_cleared: true,
        },
        FileImportEvent::TimeoutReached => FileImportOutcome {
            resolution: FileImportResolution::ResolveNullAbort,
            timeout_cleared: false,
        },
        FileImportEvent::Cancelled => FileImportOutcome {
            resolution: FileImportResolution::PendingForever,
            timeout_cleared: true,
        },
    }
}

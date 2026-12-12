// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Clean-room `isRollingVersion()`.
///
/// Original `src/zen/about/zen-about.js:65`:
/// `return version.includes("t");` — static method of `nsZenAboutDialog`;
/// per the doc comment (`:58-63`), Twilight ("rolling") versions carry a "t"
/// and change daily, so a build date is the only way to tell two apart.
/// JS `String.prototype.includes` is a case-sensitive substring test;
/// Rust `str::contains('t')` is the same contract (substring, case-sensitive).
/// Call sites observed: `:84` (`Services.appinfo.version`), `:215` (update
/// version string). No DOM, no FFI, no panic on any `&str` (pure scan).
#[must_use]
pub fn is_rolling_version(version: &str) -> bool {
    version.contains('t')
}

/// Clean-room `buildDate()`.
///
/// Original `src/zen/about/zen-about.js:73`:
/// `` return `${buildID.slice(0, 4)}-${buildID.slice(4, 6)}-${buildID.slice(6, 8)}`; ``
/// — static method formatting a build id such as `"20261029120000"` as an ISO
/// date. JS `String.prototype.slice(a, b)` with `a < b`: the end clamps to the
/// string length and a start at/after the length yields `""`. Reproduced
/// exactly by slicing UTF-16 code units (`encode_utf16`), the unit JS slices
/// over, so short inputs yield the same empty parts (e.g. `"2026"` → `"2026--"`).
/// Recorded divergence (out-of-domain input, unknown): a lone surrogate inside
/// a JS string is preserved verbatim, while `from_utf16_lossy` replaces it
/// with U+FFFD; real inputs are ASCII build ids. No panic on any `&str`;
/// no DOM, no `Services.appinfo` access (callers pass the id as data).
#[must_use]
pub fn build_date(build_id: &str) -> String {
    let units: Vec<u16> = build_id.encode_utf16().collect();
    let part = |from: usize, to: usize| -> String {
        let end = to.min(units.len());
        if from >= end {
            return String::new();
        }
        String::from_utf16_lossy(&units[from..end])
    };
    format!("{}-{}-{}", part(0, 4), part(4, 6), part(6, 8))
}

/// Clean-room `checkForUpdates()`.
///
/// Original `src/zen/about/zen-about.js:221-223`:
/// `checkForUpdates() { this.#updater?.check(); }` — instance method of
/// `nsZenAboutDialog`. `#updater` starts `null` (`:27`) and is assigned
/// `new lazy.AppUpdater()` in `#initUpdater()` (`:189`); the optional chain
/// `?.` is the observed null-guard: dispatch exactly one `check()` when an
/// updater exists, do nothing when it is still null. The updater itself
/// (AppUpdater: AUS/network/FFI) is outside the modeled domain — injected as
/// `Option<&dyn Fn()>` (closure-injection precedent: `observe`,
/// `active_when_days`). No DOM, no FFI, no command execution, no panic on any
/// input (the guard is the whole contract).
pub fn check_for_updates(updater: Option<&dyn Fn()>) {
    if let Some(check) = updater {
        check();
    }
}

/// Clean-room `startDownload()`.
///
/// Original `src/zen/about/zen-about.js:225-227`:
/// `startDownload() { this.#updater?.allowUpdateDownload(); }` — sibling
/// instance method with the same observed null-guard dispatch contract:
/// exactly one `allowUpdateDownload()` when an updater exists, nothing when
/// null (`#updater` lifecycle `:27`, `:189`). The actual download start
/// (AppUpdater/FFI/network) is outside the modeled domain — closure
/// injection, same precedent. Separate original position from
/// `check_for_updates` (different method invoked); no DOM, no FFI, no
/// command execution, no panic.
pub fn start_download(updater: Option<&dyn Fn()>) {
    if let Some(allow) = updater {
        allow();
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
pub struct ZenLibraryUtils;

// --- Q1097: isLibraryCopy (ZenLibraryUtils.sys.mjs:74) ---

/// The attribute pinning a library-copy element: the original
/// `LIBRARY_COPY_ATTRIBUTE` (`ZenLibraryUtils.sys.mjs:63`); the observed
/// writer pins the value `"true"` (`ZenLibrarySpacesSection.mjs:532`).
pub const LIBRARY_COPY_ATTRIBUTE: &str = "zen-library-copy";

/// Carrier for the library-copy probe target: the injected `hasAttribute`
/// method handle. `None` models the second `?.` hop — the member itself
/// nullish (no target, no method).
#[derive(Clone, Copy)]
pub struct LibraryCopyTarget {
    pub has_attribute: Option<fn(&str) -> bool>,
}

/// Clean-room `isLibraryCopy(target)` (`ZenLibraryUtils.sys.mjs:74-76`, queue Q1097): `!!target?.hasAttribute?.(LIBRARY_COPY_ATTRIBUTE)`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn is_library_copy(target: Option<LibraryCopyTarget>) -> bool {
    target
        .and_then(|target| target.has_attribute)
        .is_some_and(|has_attribute| has_attribute(LIBRARY_COPY_ATTRIBUTE))
}

// --- Q1104: downloadString (ZenLibraryUtils.sys.mjs:209) ---

/// Opaque pass-through handle for the Fluent arguments. The unit never
/// reads members; the sole observed argument shape is `{ start, end }`
/// at the `joinDownloadStatus` call site (`:223`) — its construction is
/// a separate queue position, not this unit's business.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DownloadStringArgs(pub u64);

/// Clean-room `downloadString(id, args)` (`ZenLibraryUtils.sys.mjs:209-211`, queue Q1104): `return lazy.l10n.formatValueSync(id, args);` — pure
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn download_string(
    format_value_sync: &dyn Fn(&str, Option<DownloadStringArgs>) -> String,
    id: &str,
    args: Option<DownloadStringArgs>,
) -> String {
    format_value_sync(id, args)
}

// --- Q1106: isBlocked (ZenLibraryUtils.sys.mjs:231) ---

/// Carrier for a download's error member: the injected
/// `becauseBlockedByReputationCheck` boolean.
#[derive(Clone, Copy)]
pub struct BlockedDownloadError {
    pub because_blocked_by_reputation_check: bool,
}

/// Carrier for any download: the `error` member folds the nullish case
/// into `None` — the `?.` hop of the original. `download` itself is
/// never nullish at the observed positions (every call site passes a
/// download object — recorded).
#[derive(Clone, Copy)]
pub struct BlockedDownload {
    pub error: Option<BlockedDownloadError>,
}

/// Clean-room `isBlocked(download)` (`ZenLibraryUtils.sys.mjs:231-233`, queue Q1106): `!!download.error?.becauseBlockedByReputationCheck`
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn is_blocked(download: BlockedDownload) -> bool {
    download
        .error
        .is_some_and(|error| error.because_blocked_by_reputation_check)
}

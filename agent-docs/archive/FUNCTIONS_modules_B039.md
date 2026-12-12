# Архив FUNCTIONS — модули батча B039 (3 секции)
# Перенесено из FUNCTIONS.md (исходные строки 14–22, ротация при появлении B041). История сохраняется.

## Модуль: ZenLibraryDownloadsSection / hideDownload (B039)
Clean-room `#hideDownload(download)` (`src/zen/library/sections/ZenLibraryDownloadsSection.mjs:469-471`, Q1505) — `src/zen/library/sections/downloads.rs` (family-file append, B037/B038 precedent): `pub fn hide_download<E>(download: &DownloadRow, delete_download: impl FnOnce(&DownloadRow) -> Result<(), E>)` (`:425`) — carrier `&DownloadRow` = opaque ZST handle (Q1487 precedent, empty member surface); `let _ = delete_download(download);` models `.catch(console.error)`: Result consumed, not propagated; synchronous panics propagate (JS `.catch` does not catch sync throws — ported as-is, recorded in FINDINGS B039); 7 tests (`tests/zen_downloads_hide_download_tests.rs`).

## Модуль: ZenLibraryHistorySection / showingClosed (B039)
Clean-room `get #showingClosed()` (`src/zen/library/sections/ZenLibraryHistorySection.mjs:276-278`, Q1532) — `src/zen/library/sections/history.rs` (family-file append): `#[must_use] pub fn showing_closed(is_filter_active: impl Fn(&str, &str) -> bool) -> bool` (`:115`) — literals `"source"`/`"closed"` pinned inside the unit (B038 `active_types` kind-literal precedent); Q1598 `isFilterActive` unported ⇒ seam `impl Fn` (read-only predicate mirroring the original); tests use interior mutability (`Cell`/`RefCell`) since the seam is `Fn`; 7 tests (`tests/zen_library_showing_closed_tests.rs`).

## Модуль: ZenLibraryHistorySection / formatUrl (B039)
Clean-room `#formatUrl(url)` (`src/zen/library/sections/ZenLibraryHistorySection.mjs:637-639`, Q1555) — `src/zen/library/sections/history.rs` (family-file append): `#[must_use] pub fn format_url(url: &str) -> String` (`:166`) — statics `SCHEME_PREFIX_RE` `^https?://(www\.)?` + `TRAILING_SLASH_RE` `/$` (anchored ⇒ replace ≡ replace-first); divergent family: Q1485 Downloads sister pending under `downloads_format_url` (audit flipped both rows by canonical-name match); node v24 ground-truth corpus (29 cases + 1000-slash input) identical; 7 tests (`tests/zen_library_format_url_tests.rs`).

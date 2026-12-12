# Архив FUNCTIONS — модули батча B054 (3 секции)
# Перенесено из FUNCTIONS.md (исходные строки 29–37, ротация при появлении B056). История сохраняется полностью.

## Модуль: nsZenMods / modsRootPath (B054)
Clean-room `get modsRootPath()` (`src/zen/mods/ZenMods.mjs:416-418`, публичный getter класса `nsZenMods`, Q2021): `#[must_use] pub fn mods_root_path(profile_dir: &str, join: impl FnOnce(&str, &str, &str) -> String) -> String` (`src/zen/mods/lib.rs:217`) — 3-компонентный join-шов `join(profile_dir, "chrome", "zen-themes")`; литералы pinned через шов (`"zen-themes"` = 10 симв., без `.css`); re-export в `src/zen/mods/mod.rs`; тесты 7/7 (`tests/zen_mods_mods_root_path_tests.rs`).

## Модуль: nsZenMods / modsDataFile (B054)
Clean-room `get modsDataFile()` (`src/zen/mods/ZenMods.mjs:420-422`, публичный getter класса `nsZenMods`, Q2022): `#[must_use] pub fn mods_data_file(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String` (`src/zen/mods/lib.rs:243`) — 2-компонентный join-шов `join(profile_dir, "zen-themes.json")` (15 симв.); re-export в `src/zen/mods/mod.rs`; тесты 7/7 (`tests/zen_mods_mods_data_file_tests.rs`).

## Модуль: ZenModsMarketplaceParent / modsManager (B054)
Clean-room `get modsManager()` (`src/zen/mods/actors/ZenModsMarketplaceParent.sys.mjs:10-12`, публичный getter actor-класса `ZenModsMarketplaceParent extends JSWindowActorParent`, Q2052): `#[must_use] pub fn mods_manager(resolve_gzen_mods: impl FnOnce() -> ZenMods) -> ZenMods` (`src/zen/mods/marketplace_parent.rs:30`) — resolver-seam `impl FnOnce() -> ZenMods`; цепочка `browsingContext.topChromeWindow.gZenMods` полностью host-side (DOM-типы не фабриковались); re-export в `src/zen/mods/mod.rs`; тесты 7/7 (`tests/zen_mods_mods_manager_tests.rs`).


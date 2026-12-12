# Архив FUNCTIONS — модули батча B055 (3 секции)
# Перенесено из FUNCTIONS.md (исходные строки 30–38, ротация при появлении B057). История сохраняется полностью.

## Модуль: ZenModsMarketplaceParent / updateChildProcesses (B055)
Clean-room `async updateChildProcesses(modId)` (`src/zen/mods/actors/ZenModsMarketplaceParent.sys.mjs:65-67`, метод actor-класса `ZenModsMarketplaceParent extends JSWindowActorParent`, Q2054): `pub fn update_child_processes(mod_id: &str, send_async_message: impl FnOnce(&str, ModChangedPayload))` (`src/zen/mods/marketplace_parent.rs:69`) — send-шов с фиксированным каналом-константой `MOD_CHANGED_MESSAGE` = "ZenModsMarketplace:ModChanged" (29 симв.) и payload `ModChangedPayload { mod_id }`; async→sync-шов (quirk записан); re-export в `src/zen/mods/mod.rs`; тесты 7/7 (`tests/zen_mods_update_child_processes_tests.rs`).

## Модуль: ZenSessionManager / storeFilePath (B055)
Clean-room приватный геттер `#storeFilePath` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:130-132`, класс `ZenSessionManager`, Q2060): `#[must_use] pub fn store_file_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String` (`src/zen/sessionstore/zen_session_manager.rs:233`) — 2-компонентный join-шов с наблюдаемой константой `FILE_NAME` = "zen-sessions.jsonlz4" (20 симв., `:49`); re-export в `src/zen/sessionstore/mod.rs`; тесты 7/7 (`tests/sessionstore_store_file_path_tests.rs`).

## Модуль: ZenSessionManager / backupFolderPath (B055)
Clean-room приватный геттер `#backupFolderPath` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:134-136`, Q2061): `#[must_use] pub fn backup_folder_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String` (`src/zen/sessionstore/zen_session_manager.rs:261`) — 2-компонентный join-шов с инлайновым литералом "zen-sessions-backup" (19 симв.; в отличие от именованной константы `FILE_NAME` у sibling — записано); re-export в `src/zen/sessionstore/mod.rs`; тесты 7/7 (`tests/sessionstore_backup_folder_path_tests.rs`).


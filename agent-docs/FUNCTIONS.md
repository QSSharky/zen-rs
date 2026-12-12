# Функции (FUNCTIONS) — описания реализованных модулей

## Индекс архива (token-оптимизация, с B035)
- Ранние модули (без batch-тега) + батчи B005–B027 (исходные строки 1–1046, 149 секций): `archive/FUNCTIONS_modules_early_B005-B027.md`
- Модули батча B033 (исходные строки 8–22, 5 секций, ротация при появлении B035): `archive/FUNCTIONS_modules_B033.md`
- Модули батча B034 (исходные строки 9–13, 2 секции, ротация при появлении B036): `archive/FUNCTIONS_modules_B034.md`
- Модули батча B035 (исходные строки 10–15, 3 секции, ротация при появлении B037): `archive/FUNCTIONS_modules_B035.md`
- Модули батча B036 (исходные строки 11–17, 3 секции, ротация при появлении B038): `archive/FUNCTIONS_modules_B036.md`
- Модули батча B037 (исходные строки 12–17, 3 секции, ротация при появлении B039): `archive/FUNCTIONS_modules_B037.md`
- Модули батча B038 (исходные строки 13–18, 3 секции, ротация при появлении B040): `archive/FUNCTIONS_modules_B038.md`
- Модули батча B039 (исходные строки 14–22, 3 секции, ротация при появлении B041): `archive/FUNCTIONS_modules_B039.md`
- Модули батча B040 (исходные строки 15–23, 3 секции, ротация при появлении B042): `archive/FUNCTIONS_modules_B040.md`
- Модули батча B041 (исходные строки 16–24, 3 секции, ротация при появлении B043): `archive/FUNCTIONS_modules_B041.md`
- Модули батча B042 (исходные строки 17–25, 3 секции, ротация при появлении B044): `archive/FUNCTIONS_modules_B042.md`
- Модули батча B043 (исходные строки 18–26, 3 секции, ротация при появлении B045): `archive/FUNCTIONS_modules_B043.md`
- Модули батча B044 (исходные строки 19–27, 3 секции, ротация при появлении B046): `archive/FUNCTIONS_modules_B044.md`
- Модули батча B045 (исходные строки 20–28, 3 секции, ротация при появлении B047): `archive/FUNCTIONS_modules_B045.md`
- Модули батча B046 (исходные строки 21–28, 3 секции, ротация при появлении B048): `archive/FUNCTIONS_modules_B046.md`
- Модули батча B047 (исходные строки 22–29, 3 секции, ротация при появлении B049): `archive/FUNCTIONS_modules_B047.md`
- Модули батча B048 (исходные строки 23–31, 3 секции, ротация при появлении B050): `archive/FUNCTIONS_modules_B048.md`
- Модули батча B049 (исходные строки 24–32, 3 секции, ротация при появлении B051): `archive/FUNCTIONS_modules_B049.md`
- Модули батча B050 (исходные строки 25–33, 3 секции, ротация при появлении B052): `archive/FUNCTIONS_modules_B050.md`
- Модули батча B051 (исходные строки 26–34, 3 секции, ротация при появлении B053): `archive/FUNCTIONS_modules_B051.md`
- Модули батча B052 (исходные строки 27–35, 3 секции, ротация при появлении B054): `archive/FUNCTIONS_modules_B052.md`
- Модули батча B053 (исходные строки 28–35, 3 секции, ротация при появлении B055): `archive/FUNCTIONS_modules_B053.md`
- Модули батча B054 (исходные строки 29–37, 3 секции, ротация при появлении B056): `archive/FUNCTIONS_modules_B054.md`
- Архивы постоянно лежат в `ctx_index`; поиск модулей — через `ctx_search`, архив не читается целиком.
- Правило (GOAL.md §8): здесь остаются последние 2 батча; новые секции дописываются в конец с тегом `(BXXX)`; при появлении третьего батча самый старый переносится в `archive/`.

## Модуль: ZenModsMarketplaceParent / updateChildProcesses (B055)
Clean-room `async updateChildProcesses(modId)` (`src/zen/mods/actors/ZenModsMarketplaceParent.sys.mjs:65-67`, метод actor-класса `ZenModsMarketplaceParent extends JSWindowActorParent`, Q2054): `pub fn update_child_processes(mod_id: &str, send_async_message: impl FnOnce(&str, ModChangedPayload))` (`src/zen/mods/marketplace_parent.rs:69`) — send-шов с фиксированным каналом-константой `MOD_CHANGED_MESSAGE` = "ZenModsMarketplace:ModChanged" (29 симв.) и payload `ModChangedPayload { mod_id }`; async→sync-шов (quirk записан); re-export в `src/zen/mods/mod.rs`; тесты 7/7 (`tests/zen_mods_update_child_processes_tests.rs`).

## Модуль: ZenSessionManager / storeFilePath (B055)
Clean-room приватный геттер `#storeFilePath` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:130-132`, класс `ZenSessionManager`, Q2060): `#[must_use] pub fn store_file_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String` (`src/zen/sessionstore/zen_session_manager.rs:233`) — 2-компонентный join-шов с наблюдаемой константой `FILE_NAME` = "zen-sessions.jsonlz4" (20 симв., `:49`); re-export в `src/zen/sessionstore/mod.rs`; тесты 7/7 (`tests/sessionstore_store_file_path_tests.rs`).

## Модуль: ZenSessionManager / backupFolderPath (B055)
Clean-room приватный геттер `#backupFolderPath` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:134-136`, Q2061): `#[must_use] pub fn backup_folder_path(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String` (`src/zen/sessionstore/zen_session_manager.rs:261`) — 2-компонентный join-шов с инлайновым литералом "zen-sessions-backup" (19 симв.; в отличие от именованной константы `FILE_NAME` у sibling — записано); re-export в `src/zen/sessionstore/mod.rs`; тесты 7/7 (`tests/sessionstore_backup_folder_path_tests.rs`).

## Модуль: ZenSessionManager / debounceRegeneration (B056)
Clean-room `#debounceRegeneration()` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:651-653`, приватный метод класса `ZenSessionManager`, Q2080; ATTR_STRIP-hazard): `pub fn debounce_regeneration(arm: impl FnOnce())` (`src/zen/sessionstore/zen_session_manager.rs:288`) — одиночная делегация `this.#deferredBackupTask.arm();`, шов zero-argument, без `#[must_use]` (unit-команда); `lazy.DeferredTask`/`.arm()` не портированы (поле `#deferredBackupTask` `:100` = null, конструируется `:118`; проверено: единственное совпадение по `arm` — `arm_drop_landing` в drag_and_drop — не Related); consumer `:633` (save flow, после `lazy.ZenLiveFoldersManager.saveState(soon)`); JSDoc `:646-650` — debounce кластеров пересоздания бэкапа; тесты 7/7 (`tests/sessionstore_debounce_regeneration_tests.rs`).

## Модуль: ZenWindowSync / browserWindowsList (B056)
Clean-room `get #browserWindowsList()` (`src/zen/sessionstore/ZenWindowSync.sys.mjs:165-167`, приватный геттер, Q2095; ATTR_STRIP-hazard): `Array.from(this.#browserWindows)` → `#[must_use] pub fn browser_windows_list<T>(source: impl IntoIterator<Item = T>) -> Vec<T>` (`src/zen/sessionstore/zen_window_sync.rs:78`, существующий carrier AS-IS, module-level функция для class-члена — precedent B055); источник `#browserWindows` (`:148-160`) — генератор-объект по `lazy.BrowserWindowTracker.orderedWindows`, фильтр `getWindowId && !closed && !gZenWorkspaces?.privateWindowOrDisabled` host-side (не фабрикуется; iterable инжектится швом); consumers `:245` (`.length`) и `:1147` (`.find(win => win !== aWindow)`); family-пин: sibling `firstSyncedWindow` (`:170-176`, observation-only — голова списка == его возврат); тесты 7/7 (`tests/sessionstore_browser_windows_list_tests.rs`).

## Модуль: ZenWindowSync / removeSyncHandler (B056)
Clean-room `removeSyncHandler(aHandler)` (`src/zen/sessionstore/ZenWindowSync.sys.mjs:464-466`, Q2109): `pub fn remove_sync_handler<T: ?Sized>(a_handler: &T, delete: impl FnOnce(&T))` (`src/zen/sessionstore/zen_window_sync.rs:108`, тот же carrier AS-IS); `#syncHandlers = new Set()` (`:114`, host-side) — операция `delete` инжектится одноаргументным швом; оригинал отбрасывает boolean-возврат `Set.delete` → unit-тип шва (запись, не fabrication); guard отсутствует — sibling `addSyncHandler` (`:452-457`) защищён `!aHandler || this.#syncHandlers.has(aHandler)`, remove-сторона оригинала без guard (faithful, записано как quirk); handler по ссылке (caller сохраняет владение, зеркалит JS reference-семантику); consumers `ZenLiveFoldersManager.sys.mjs:77` и `src/zen/tests/window_sync/head.js:34`; тесты 7/7 (`tests/sessionstore_remove_sync_handler_tests.rs`).


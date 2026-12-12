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
- Модули батча B055 (исходные строки 30–38, 3 секции, ротация при появлении B057): `archive/FUNCTIONS_modules_B055.md`
- Архивы постоянно лежат в `ctx_index`; поиск модулей — через `ctx_search`, архив не читается целиком.
- Правило (GOAL.md §8): здесь остаются последние 2 батча; новые секции дописываются в конец с тегом `(BXXX)`; при появлении третьего батча самый старый переносится в `archive/`.

## Модуль: ZenSessionManager / debounceRegeneration (B056)
Clean-room `#debounceRegeneration()` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:651-653`, приватный метод класса `ZenSessionManager`, Q2080; ATTR_STRIP-hazard): `pub fn debounce_regeneration(arm: impl FnOnce())` (`src/zen/sessionstore/zen_session_manager.rs:288`) — одиночная делегация `this.#deferredBackupTask.arm();`, шов zero-argument, без `#[must_use]` (unit-команда); `lazy.DeferredTask`/`.arm()` не портированы (поле `#deferredBackupTask` `:100` = null, конструируется `:118`; проверено: единственное совпадение по `arm` — `arm_drop_landing` в drag_and_drop — не Related); consumer `:633` (save flow, после `lazy.ZenLiveFoldersManager.saveState(soon)`); JSDoc `:646-650` — debounce кластеров пересоздания бэкапа; тесты 7/7 (`tests/sessionstore_debounce_regeneration_tests.rs`).

## Модуль: ZenWindowSync / browserWindowsList (B056)
Clean-room `get #browserWindowsList()` (`src/zen/sessionstore/ZenWindowSync.sys.mjs:165-167`, приватный геттер, Q2095; ATTR_STRIP-hazard): `Array.from(this.#browserWindows)` → `#[must_use] pub fn browser_windows_list<T>(source: impl IntoIterator<Item = T>) -> Vec<T>` (`src/zen/sessionstore/zen_window_sync.rs:78`, существующий carrier AS-IS, module-level функция для class-члена — precedent B055); источник `#browserWindows` (`:148-160`) — генератор-объект по `lazy.BrowserWindowTracker.orderedWindows`, фильтр `getWindowId && !closed && !gZenWorkspaces?.privateWindowOrDisabled` host-side (не фабрикуется; iterable инжектится швом); consumers `:245` (`.length`) и `:1147` (`.find(win => win !== aWindow)`); family-пин: sibling `firstSyncedWindow` (`:170-176`, observation-only — голова списка == его возврат); тесты 7/7 (`tests/sessionstore_browser_windows_list_tests.rs`).

## Модуль: ZenWindowSync / removeSyncHandler (B056)
Clean-room `removeSyncHandler(aHandler)` (`src/zen/sessionstore/ZenWindowSync.sys.mjs:464-466`, Q2109): `pub fn remove_sync_handler<T: ?Sized>(a_handler: &T, delete: impl FnOnce(&T))` (`src/zen/sessionstore/zen_window_sync.rs:108`, тот же carrier AS-IS); `#syncHandlers = new Set()` (`:114`, host-side) — операция `delete` инжектится одноаргументным швом; оригинал отбрасывает boolean-возврат `Set.delete` → unit-тип шва (запись, не fabrication); guard отсутствует — sibling `addSyncHandler` (`:452-457`) защищён `!aHandler || this.#syncHandlers.has(aHandler)`, remove-сторона оригинала без guard (faithful, записано как quirk); handler по ссылке (caller сохраняет владение, зеркалит JS reference-семантику); consumers `ZenLiveFoldersManager.sys.mjs:77` и `src/zen/tests/window_sync/head.js:34`; тесты 7/7 (`tests/sessionstore_remove_sync_handler_tests.rs`).

## Модуль: ZenWindowSync / on_TabAddedToEssentials (B057)
Clean-room `on_TabAddedToEssentials(aEvent)` (`src/zen/sessionstore/ZenWindowSync.sys.mjs:1571-1573`, публичный метод класса `ZenWindowSync`, Q2151; JSDoc нет): `#[must_use] pub fn on_tab_added_to_essentials<T, R>(a_event: T, on_tab_move: impl FnOnce(T) -> R) -> R` (`src/zen/sessionstore/zen_window_sync.rs:138`, существующий carrier AS-IS, module-level функция — precedent B055) — однострочная делегация `return this.on_TabMove(aEvent);` с форвардом результата (вызывающий цепляет `.then()` на `:1548`/`:1564`); `on_TabMove` (`:1532-1535`, Q2148) не портирован → цель делегации инжектится generic-швом, promise-механика host-side; регистрация: EVENTS-массив `:61` ("TabAddedToEssentials", 20 символов); семья: твин `on_TabRemovedFromEssentials` (`:1575-1577`, Q2152) и sibling `on_TabGroupMoved` (`:1739-1741`, observation only); тесты 7/7 (`tests/sessionstore_on_tab_added_to_essentials_tests.rs`).

## Модуль: ZenWindowSync / on_TabRemovedFromEssentials (B057)
Clean-room `on_TabRemovedFromEssentials(aEvent)` (`src/zen/sessionstore/ZenWindowSync.sys.mjs:1575-1577`, публичный метод класса, Q2152; JSDoc нет): `#[must_use] pub fn on_tab_removed_from_essentials<T, R>(a_event: T, on_tab_move: impl FnOnce(T) -> R) -> R` (`src/zen/sessionstore/zen_window_sync.rs:165`, тот же carrier AS-IS) — байт-идентичная делегация `on_TabMove` (Q2148, не портирован), зеркало твина Q2151; регистрация: EVENTS `:62` ("TabRemovedFromEssentials", 24 символа); sibling `on_TabGroupMoved` (`:1739-1741`, observation only) — та же однострочная форма; тесты 7/7 (`tests/sessionstore_on_tab_removed_from_essentials_tests.rs`).

## Модуль: nsZenSettings / windowURL (B057)
Clean-room `get windowURL()` (`src/zen/settings/ZenSettings.sys.mjs:16-18`, геттер класса `nsZenSettings`, Q2165; JSDoc нет): `#[must_use] pub fn window_url() -> 'static str` (`src/zen/settings/lib.rs:97`, существующий carrier initial-import AS-IS) — возвращает private-константу `SETTINGS_WINDOW_URL` (`:11-12`, 73 символа) дословно; consumer `src/zen/tests/settings/head.js:38` (`win.location.href == ZenSettings.windowURL`), константа используется напрямую `:76` (openPreferences, host side); siblings: `windowType` (Q2166, observation only — "Zen:Settings", 12 символов) и геттер `window` (`:26-32`, перечисляет открытые окна настроек); initial-import поле struct'а `ZenSettings.window_url` (`lib.rs:7`/`:14`) несёт тот же литерал — coexistence записана, не унифицирована; тесты 7/7 (`tests/zen_settings_window_url_tests.rs`).


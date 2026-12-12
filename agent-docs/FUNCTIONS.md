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
- Архивы постоянно лежат в `ctx_index`; поиск модулей — через `ctx_search`, архив не читается целиком.
- Правило (GOAL.md §8): здесь остаются последние 2 батча; новые секции дописываются в конец с тегом `(BXXX)`; при появлении третьего батча самый старый переносится в `archive/`.

## Модуль: nsZenMods / handleDisableMods (B053)
Clean-room `async #handleDisableMods()` (`src/zen/mods/ZenMods.mjs:56-58`, приватный async-метод класса `nsZenMods`, Q2003; ATTR_STRIP-hazard): `pub fn handle_disable_mods(rebuild_mods_stylesheet: impl FnOnce())` (`src/zen/mods/lib.rs:157`) — одиночная делегация `await this.#rebuildModsStylesheet();` без payload и без return; шов zero-argument (тело не читает членов receiver'а помимо делегации); цель делегации — `#rebuildModsStylesheet` (Q2007, `:81`, не начата; читает host state → host side); wiring: `:517` bind + `:519` addObserver(`"zen.themes.disable-all"`), flipping — `zen-settings.js:130`; async-завершение host-side (precedent `collapse_all_folders` Q0967); тесты 7/7 (`tests/zen_mods_handle_disable_mods_tests.rs`).

## Модуль: nsZenMods / getStylesheetPathForMod (B053)
Clean-room `#getStylesheetPathForMod(mod)` (`src/zen/mods/ZenMods.mjs:60-62`, приватный метод класса `nsZenMods`, Q2004; ATTR_STRIP-hazard): `PathUtils.join(this.getModFolder(mod.id), "chrome.css")` → `#[must_use] pub fn get_stylesheet_path_for_mod(mod_folder: &str, join: impl FnOnce(&str, &str) -> String) -> String` (`src/zen/mods/lib.rs:184`); шов 2-аргументный — двухкомпонентный `PathUtils.join` (precedent: `legacy_file_path`, `kbs/shortcuts.rs:79`; трёхкомпонентный sibling — `style_sheet_path` B052); граница шва — вывод `getModFolder` (портированный `get_mod_folder`, `lib.rs:83`, Q2023; `mod.id` извлечён на границе, семантика не пересоздаётся); литерал `"chrome.css"` (10 символов) дословно; quirk порта: `PathBuf::join("")` — хвостовой разделитель (в портированном `get_mod_folder`, не чинится); consumer `:260` (`mod._filePath` — host side); тесты 7/7 (`tests/zen_mods_get_stylesheet_path_for_mod_tests.rs`).

## Модуль: nsZenMods / updatePref (B053)
Clean-room `get updatePref()` (`src/zen/mods/ZenMods.mjs:412-414`, публичный getter класса `nsZenMods`, Q2020): `#[must_use] pub fn update_pref() -> &'static str { "zen.mods.updated-value-observer" }` (`src/zen/mods/lib.rs:136`) — константная identity-функция (31 символ дословно): без receiver'а и шва (не читает ни `this`, ни host state); потребители: `zen-settings.js:36`/`:40` (add/removeObserver), `ZenMods.mjs:518`/`:523` (rebuild-обсервер), `:629-633` (`triggerModsUpdate`); сосуществует с полем структуры `update_pref: String` (`lib.rs:13`) — разные namespaces; тесты 7/7 (`tests/zen_mods_update_pref_tests.rs`).
## Модуль: nsZenMods / modsRootPath (B054)
Clean-room `get modsRootPath()` (`src/zen/mods/ZenMods.mjs:416-418`, публичный getter класса `nsZenMods`, Q2021): `#[must_use] pub fn mods_root_path(profile_dir: &str, join: impl FnOnce(&str, &str, &str) -> String) -> String` (`src/zen/mods/lib.rs:217`) — 3-компонентный join-шов `join(profile_dir, "chrome", "zen-themes")`; литералы pinned через шов (`"zen-themes"` = 10 симв., без `.css`); re-export в `src/zen/mods/mod.rs`; тесты 7/7 (`tests/zen_mods_mods_root_path_tests.rs`).

## Модуль: nsZenMods / modsDataFile (B054)
Clean-room `get modsDataFile()` (`src/zen/mods/ZenMods.mjs:420-422`, публичный getter класса `nsZenMods`, Q2022): `#[must_use] pub fn mods_data_file(profile_dir: &str, join: impl FnOnce(&str, &str) -> String) -> String` (`src/zen/mods/lib.rs:243`) — 2-компонентный join-шов `join(profile_dir, "zen-themes.json")` (15 симв.); re-export в `src/zen/mods/mod.rs`; тесты 7/7 (`tests/zen_mods_mods_data_file_tests.rs`).

## Модуль: ZenModsMarketplaceParent / modsManager (B054)
Clean-room `get modsManager()` (`src/zen/mods/actors/ZenModsMarketplaceParent.sys.mjs:10-12`, публичный getter actor-класса `ZenModsMarketplaceParent extends JSWindowActorParent`, Q2052): `#[must_use] pub fn mods_manager(resolve_gzen_mods: impl FnOnce() -> ZenMods) -> ZenMods` (`src/zen/mods/marketplace_parent.rs:30`) — resolver-seam `impl FnOnce() -> ZenMods`; цепочка `browsingContext.topChromeWindow.gZenMods` полностью host-side (DOM-типы не фабриковались); re-export в `src/zen/mods/mod.rs`; тесты 7/7 (`tests/zen_mods_mods_manager_tests.rs`).


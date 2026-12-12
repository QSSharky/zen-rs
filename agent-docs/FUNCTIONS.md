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
- Архивы постоянно лежат в `ctx_index`; поиск модулей — через `ctx_search`, архив не читается целиком.
- Правило (GOAL.md §8): здесь остаются последние 2 батча; новые секции дописываются в конец с тегом `(BXXX)`; при появлении третьего батча самый старый переносится в `archive/`.

## Модуль: DiaProfileMigrator / displayNameL10nID (B052)
Clean-room `static get displayNameL10nID()` (`src/zen/migration/ZenProfileMigrators.sys.mjs:199-201`, класс `DiaProfileMigrator`, Q1999): `#[must_use] pub fn display_name_l10n_id() -> &'static str { "migration-wizard-migrator-display-name-dia" }` (`src/zen/migration/profile_migrators.rs:49`) — тот же носитель, что и `key` (B051); единственный `static get displayNameL10nID` в файле; базовый класс бросает "FileMigrator.displayNameL10nID must be overridden." (`engine/browser/components/migration/FileMigrators.sys.mjs:45-47`); потребители: `ZenWelcome.mjs:569-573` — `l10n.formatValue(migrator.constructor.displayNameL10nID) || nameId` (raw-id fallback).

## Модуль: DiaProfileMigrator / brandImage (B052)
Clean-room `static get brandImage()` (`src/zen/migration/ZenProfileMigrators.sys.mjs:203-205`, класс `DiaProfileMigrator`, Q2000): `#[must_use] pub fn brand_image() -> &'static str { "chrome://browser/content/zen-images/migration/dia.png" }` (`src/zen/migration/profile_migrators.rs:73`); базовый класс НЕ бросает, а возвращает дефолт "chrome://global/skin/icons/defaultFavicon.svg" (`engine/browser/components/migration/FileMigrators.sys.mjs:56-58`); потребители: `ZenWelcome.mjs:578` (`brandImage || kDefaultBrandImage`, константа `:532` равна базовому дефолту) и `migration-wizard.mjs:544-547` (CSS `content: url(...)`).

## Модуль: nsZenMods / styleSheetPath (B052)
Clean-room `get #styleSheetPath()` (`src/zen/mods/ZenMods.mjs:52-54`, класс `nsZenMods`, Q2002; приватный getter — ATTR_STRIP-hazard): `PathUtils.join(PathUtils.profileDir, "chrome", "zen-themes.css")` → `#[must_use] pub fn style_sheet_path(profile_dir: &str, join: impl FnOnce(&str, &str, &str) -> String) -> String` (`src/zen/mods/lib.rs:108`); шов 3-аргументный — трёхкомпонентный `PathUtils.join` (precedent 2-arg: `legacy_file_path`, `kbs/shortcuts.rs:79`); литералы инлайн (в оригинале инлайновые); потребители: `ZenMods.mjs:69` (`IOUtils.readUTF8`) и `:289` (`IOUtils.write`); sibling-join'ы `:417` ("chrome", "zen-themes" без `.css`), `:421` ("zen-themes.json") и `:61` (`chrome.css` в папке мода) — не путать.

## Модуль: nsZenMods / handleDisableMods (B053)
Clean-room `async #handleDisableMods()` (`src/zen/mods/ZenMods.mjs:56-58`, приватный async-метод класса `nsZenMods`, Q2003; ATTR_STRIP-hazard): `pub fn handle_disable_mods(rebuild_mods_stylesheet: impl FnOnce())` (`src/zen/mods/lib.rs:157`) — одиночная делегация `await this.#rebuildModsStylesheet();` без payload и без return; шов zero-argument (тело не читает членов receiver'а помимо делегации); цель делегации — `#rebuildModsStylesheet` (Q2007, `:81`, не начата; читает host state → host side); wiring: `:517` bind + `:519` addObserver(`"zen.themes.disable-all"`), flipping — `zen-settings.js:130`; async-завершение host-side (precedent `collapse_all_folders` Q0967); тесты 7/7 (`tests/zen_mods_handle_disable_mods_tests.rs`).

## Модуль: nsZenMods / getStylesheetPathForMod (B053)
Clean-room `#getStylesheetPathForMod(mod)` (`src/zen/mods/ZenMods.mjs:60-62`, приватный метод класса `nsZenMods`, Q2004; ATTR_STRIP-hazard): `PathUtils.join(this.getModFolder(mod.id), "chrome.css")` → `#[must_use] pub fn get_stylesheet_path_for_mod(mod_folder: &str, join: impl FnOnce(&str, &str) -> String) -> String` (`src/zen/mods/lib.rs:184`); шов 2-аргументный — двухкомпонентный `PathUtils.join` (precedent: `legacy_file_path`, `kbs/shortcuts.rs:79`; трёхкомпонентный sibling — `style_sheet_path` B052); граница шва — вывод `getModFolder` (портированный `get_mod_folder`, `lib.rs:83`, Q2023; `mod.id` извлечён на границе, семантика не пересоздаётся); литерал `"chrome.css"` (10 символов) дословно; quirk порта: `PathBuf::join("")` — хвостовой разделитель (в портированном `get_mod_folder`, не чинится); consumer `:260` (`mod._filePath` — host side); тесты 7/7 (`tests/zen_mods_get_stylesheet_path_for_mod_tests.rs`).

## Модуль: nsZenMods / updatePref (B053)
Clean-room `get updatePref()` (`src/zen/mods/ZenMods.mjs:412-414`, публичный getter класса `nsZenMods`, Q2020): `#[must_use] pub fn update_pref() -> &'static str { "zen.mods.updated-value-observer" }` (`src/zen/mods/lib.rs:136`) — константная identity-функция (31 символ дословно): без receiver'а и шва (не читает ни `this`, ни host state); потребители: `zen-settings.js:36`/`:40` (add/removeObserver), `ZenMods.mjs:518`/`:523` (rebuild-обсервер), `:629-633` (`triggerModsUpdate`); сосуществует с полем структуры `update_pref: String` (`lib.rs:13`) — разные namespaces; тесты 7/7 (`tests/zen_mods_update_pref_tests.rs`).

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
- Архивы постоянно лежат в `ctx_index`; поиск модулей — через `ctx_search`, архив не читается целиком.
- Правило (GOAL.md §8): здесь остаются последние 2 батча; новые секции дописываются в конец с тегом `(BXXX)`; при появлении третьего батча самый старый переносится в `archive/`.

## Модуль: ZenMediaCard / refreshVisibility (B050)
Clean-room `refreshVisibility()` (`src/zen/media/ZenMediaController.sys.mjs:164-166`, класс `ZenMediaCard`, Q1908): `pub fn refresh_visibility(should_be_visible: bool, set_hidden: impl FnOnce(bool))` (`src/zen/media/lib.rs`) — одиночная делегация `this.setHidden(!this.shouldBeVisible);` с отрицанием видимости; булев домен исчерпывающий (true→set_hidden(false), false→set_hidden(true)); шов `impl FnOnce(bool)` непрозрачен по правилу носителей; потребители `:161`/`:211`/`:530`/`:693`; тесты 7/7 (`tests/zen_media_refresh_visibility_tests.rs`).

## Модуль: ZenMediaCard / updateMuteState (B050)
Clean-room `updateMuteState()` (`src/zen/media/ZenMediaController.sys.mjs:307-309`, класс `ZenMediaCard`, Q1918): `pub fn update_mute_state(element: u64, audio_muted: bool, toggle_attribute: impl FnOnce(u64, &str, bool))` (`src/zen/media/lib.rs`) — одиночная делегация `this.element.toggleAttribute("muted", this.browser.audioMuted);`, имя атрибута `"muted"` перенесено дословно; домен element × audio_muted исчерпывающий на шве (4 комбинации вызова); потребители `:77`/`:341`/`:544`; тесты 7/7 (`tests/zen_media_update_mute_state_tests.rs`).

## Модуль: ZenMediaController / frontCard (B050)
Clean-room `get frontCard()` (`src/zen/media/ZenMediaController.sys.mjs:548-550`, класс `ZenMediaController`, Q1936): `#[must_use] pub fn front_card(front_to_back: &[u64], is_hidden: impl Fn(u64) -> bool) -> Option<u64>` (`src/zen/media/lib.rs`) — тело `front_to_back.iter().copied().find(|&element| !is_hidden(element))`, точно повторяющее оригинал `this.#orderedCards.find(card => !card.element.hidden) ?? null` (`#orderedCards` `:552-555` — стек, newest впереди); null↔None: пустой стек → None, все скрыты → None, первый нескрытый в порядке front-to-back → Some; потребитель `:792`; тесты 7/7 (`tests/zen_media_front_card_tests.rs`).

## Модуль: ZenMediaController / hasVisibleCards (B051)
Clean-room `get #hasVisibleCards()` (`src/zen/media/ZenMediaController.sys.mjs:557-559`, приватный getter класса `ZenMediaController`, Q1938): `#[must_use] pub fn has_visible_cards(cards: &[u64], is_hidden: impl Fn(u64) -> bool) -> bool` (`src/zen/media/lib.rs:219`); тело `cards.iter().any(|&element| !is_hidden(element))` — `some` short-circuits; шов `is_hidden` — `element.hidden` (DOM, не портирован); без `.reverse()` (в отличие от `#orderedCards` Q1937 — порядок вставки не влияет на результат); потребители `:748` (`#refreshToolbarVisibility`) и `:772` (hide-анимация).

## Модуль: ZenMigrationUtils / colorBrightness (B051)
Clean-room `colorBrightness([r, g, b])` (`src/zen/migration/ZenMigrationUtils.sys.mjs:221-223`, свободная функция модуля, Q1966): `#[must_use] pub fn color_brightness(rgb: [f64; 3]) -> u8` (`src/zen/migration/arc_readers.rs:284`); `floor(brightest / 255 * 100 + 0.5)` — ECMA-262 round (`glance/manager_easing.rs:29-30`); домен 0..=255 (`arc_color` клампит каналы); quirk: при NaN JS `Math.max` возвращает NaN, а `f64::max` игнорирует NaN (дивергенция вне наблюдаемого домена); единственный потребитель `spaceThemeFromArc` `:230` (Q1967 pending) — lightness шарится по всем gradient colors.

## Модуль: DiaProfileMigrator / key (B051)
Clean-room `static get key()` (`src/zen/migration/ZenProfileMigrators.sys.mjs:195-197`, класс `DiaProfileMigrator`, Q1998): `#[must_use] pub fn key() -> '&static str { "dia" }` — НОВЫЙ модуль `src/zen/migration/profile_migrators.rs:27`; константная свободная функция (precedent `library_progress`, `zen_library.rs:132`); единственный `static get key` в файле (`ArcProfileMigrator` `:96` собственного `key` не определяет); потребители engine `MigrationUtils.sys.mjs:399-406`/`:420-427` (registry + duplicate-key guard).

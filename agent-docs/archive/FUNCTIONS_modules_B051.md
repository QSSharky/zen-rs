# Архив FUNCTIONS — модули батча B051 (3 секции)
# Перенесено из FUNCTIONS.md (исходные строки 26–34, ротация при появлении B053). История сохраняется полностью.

## Модуль: ZenMediaController / hasVisibleCards (B051)
Clean-room `get #hasVisibleCards()` (`src/zen/media/ZenMediaController.sys.mjs:557-559`, приватный getter класса `ZenMediaController`, Q1938): `#[must_use] pub fn has_visible_cards(cards: &[u64], is_hidden: impl Fn(u64) -> bool) -> bool` (`src/zen/media/lib.rs:219`); тело `cards.iter().any(|&element| !is_hidden(element))` — `some` short-circuits; шов `is_hidden` — `element.hidden` (DOM, не портирован); без `.reverse()` (в отличие от `#orderedCards` Q1937 — порядок вставки не влияет на результат); потребители `:748` (`#refreshToolbarVisibility`) и `:772` (hide-анимация).

## Модуль: ZenMigrationUtils / colorBrightness (B051)
Clean-room `colorBrightness([r, g, b])` (`src/zen/migration/ZenMigrationUtils.sys.mjs:221-223`, свободная функция модуля, Q1966): `#[must_use] pub fn color_brightness(rgb: [f64; 3]) -> u8` (`src/zen/migration/arc_readers.rs:284`); `floor(brightest / 255 * 100 + 0.5)` — ECMA-262 round (`glance/manager_easing.rs:29-30`); домен 0..=255 (`arc_color` клампит каналы); quirk: при NaN JS `Math.max` возвращает NaN, а `f64::max` игнорирует NaN (дивергенция вне наблюдаемого домена); единственный потребитель `spaceThemeFromArc` `:230` (Q1967 pending) — lightness шарится по всем gradient colors.

## Модуль: DiaProfileMigrator / key (B051)
Clean-room `static get key()` (`src/zen/migration/ZenProfileMigrators.sys.mjs:195-197`, класс `DiaProfileMigrator`, Q1998): `#[must_use] pub fn key() -> '&static str { "dia" }` — НОВЫЙ модуль `src/zen/migration/profile_migrators.rs:27`; константная свободная функция (precedent `library_progress`, `zen_library.rs:132`); единственный `static get key` в файле (`ArcProfileMigrator` `:96` собственного `key` не определяет); потребители engine `MigrationUtils.sys.mjs:399-406`/`:420-427` (registry + duplicate-key guard).


# Архив FUNCTIONS — модули батча B050 (3 секции)
# Перенесено из FUNCTIONS.md (исходные строки 25–33, ротация при появлении B052). История сохраняется полностью.

## Модуль: ZenMediaCard / refreshVisibility (B050)
Clean-room `refreshVisibility()` (`src/zen/media/ZenMediaController.sys.mjs:164-166`, класс `ZenMediaCard`, Q1908): `pub fn refresh_visibility(should_be_visible: bool, set_hidden: impl FnOnce(bool))` (`src/zen/media/lib.rs`) — одиночная делегация `this.setHidden(!this.shouldBeVisible);` с отрицанием видимости; булев домен исчерпывающий (true→set_hidden(false), false→set_hidden(true)); шов `impl FnOnce(bool)` непрозрачен по правилу носителей; потребители `:161`/`:211`/`:530`/`:693`; тесты 7/7 (`tests/zen_media_refresh_visibility_tests.rs`).

## Модуль: ZenMediaCard / updateMuteState (B050)
Clean-room `updateMuteState()` (`src/zen/media/ZenMediaController.sys.mjs:307-309`, класс `ZenMediaCard`, Q1918): `pub fn update_mute_state(element: u64, audio_muted: bool, toggle_attribute: impl FnOnce(u64, &str, bool))` (`src/zen/media/lib.rs`) — одиночная делегация `this.element.toggleAttribute("muted", this.browser.audioMuted);`, имя атрибута `"muted"` перенесено дословно; домен element × audio_muted исчерпывающий на шве (4 комбинации вызова); потребители `:77`/`:341`/`:544`; тесты 7/7 (`tests/zen_media_update_mute_state_tests.rs`).

## Модуль: ZenMediaController / frontCard (B050)
Clean-room `get frontCard()` (`src/zen/media/ZenMediaController.sys.mjs:548-550`, класс `ZenMediaController`, Q1936): `#[must_use] pub fn front_card(front_to_back: &[u64], is_hidden: impl Fn(u64) -> bool) -> Option<u64>` (`src/zen/media/lib.rs`) — тело `front_to_back.iter().copied().find(|&element| !is_hidden(element))`, точно повторяющее оригинал `this.#orderedCards.find(card => !card.element.hidden) ?? null` (`#orderedCards` `:552-555` — стек, newest впереди); null↔None: пустой стек → None, все скрыты → None, первый нескрытый в порядке front-to-back → Some; потребитель `:792`; тесты 7/7 (`tests/zen_media_front_card_tests.rs`).


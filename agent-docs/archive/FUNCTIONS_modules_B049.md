# Архив FUNCTIONS — модули батча B049 (3 секции)
# Перенесено из FUNCTIONS.md (исходные строки 24–32, ротация при появлении B051). История сохраняется полностью.

## Модуль: ZenMediaCard / onPositionstateChange (B049)
Clean-room `#onPositionstateChange(event)` (`src/zen/media/ZenMediaController.sys.mjs:134-136`, Q1902): `pub fn on_positionstate_change(event: u64, update_position_state: impl FnOnce(u64))` (`src/zen/media/lib.rs`) — одиночная делегация `this.updatePositionState(event);`; DOM-event — непортированный host-object, входит как непрозрачный handle `u64` (прецедент `is_sharing`), шов непрозрачен (Q1915 pending, `:246`); ровно один вызов на вызов, handle без изменений; регистрация `#controllerListeners` `:50`, луп `:57-60`; семья ×1; тесты — `tests/zen_media_on_positionstate_change_tests.rs` (7).

## Модуль: ZenMediaCard / onSupportedKeysChange (B049)
Clean-room `#onSupportedKeysChange()` (`src/zen/media/ZenMediaController.sys.mjs:143-145`, Q1904): `pub fn on_supported_keys_change(update_supported_keys: impl FnOnce())` (`src/zen/media/lib.rs`) — одиночная делегация `this.updateSupportedKeys();`, шов безаргументный непрозрачный (Q1914 pending, `:239`; прецедент адаптера Q1769 `on_view_close`, `little_window/chrome.rs:45`); регистрация `:52`; семья ×1; тесты — `tests/zen_media_on_supported_keys_change_tests.rs` (7).

## Модуль: ZenMediaCard / onDeactivated (B049)
Clean-room `#onDeactivated()` (`src/zen/media/ZenMediaController.sys.mjs:152-154`, Q1906): `pub fn on_deactivated(destroy: impl FnOnce())` (`src/zen/media/lib.rs`) — одиночная делегация `this.destroy();`; шов непрозрачен по правилу носителей (Q1932 DONE, но порт живёт в `settings/lib.rs:48`, другой носитель, эквивалентность НЕ проверена); семья ×2 divergent — каноническое имя Q1906 (rank 3), сестра Q1803 (`ZenLittleWindowChrome.mjs:451`, consumer `:74`) получает module-prefixed имя при порте; аудит перевёл Q1803 в DONE по canonical-имени; регистрация `:54`; тесты — `tests/zen_media_on_deactivated_tests.rs` (7).


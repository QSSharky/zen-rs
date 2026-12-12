# Архив FINDINGS — заметки батча B048 (easy batch: filter, storePath, isSharing)
# Перенесено из FINDINGS.md (исходные строки 143–157, ротация при появлении B050).

## B048: easy batch (3 units) — filter, storePath, isSharing

- Q0720 `filter` observed (`src/zen/common/emojis/ZenEmojiPicker.mjs:155`): место вызова HOF `Array.prototype.filter` внутри `#onSearchInput` (:150–173) с предикатом `emoji.tags.some(...)`; не отдельное определение функции — поймана alt4-фиксом HOF-колбэков §5-экстрактора; `get #emojis()` — ленивый загрузчик :88–99 (`lazy.ZenEmojisData` не портирован).
- Q0720 дизайн: `pub fn filter<'a, T>(items: &'a [T], predicate: impl Fn(&T) -> bool) -> Vec<&'a T>` (`src/zen/common/emoji_ops.rs:106`) — generic-HOF над срезом со швом-предикатом (прецедент `for_each`); не путать с iterator-методом `.filter()`; предикат эмодзи остаётся у вызывающей стороны (аргумент-замыкание); реэкспорт `common/mod.rs:34` (явный список).
- Q1861 `storePath` observed (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:612–614`): `get #storePath()` возвращает `PathUtils.join(PathUtils.profileDir, this.#saveFilename)`; `#saveFilename = "zen-live-folders.jsonlz4"` (:35); потребители — сохранение/загрузка состояния live-folders.
- Q1861 дизайн: `pub fn store_path(profile_dir: &str, save_filename: &str, join: impl FnOnce(&str, &str) -> String) -> String` (`src/zen/live_folders/lib.rs:160`) — шов PathUtils FFI (дескриптор `join` передаёт вызывающая сторона); порядок аргументов profileDir-first закреплён тестом; реэкспорт `live_folders/mod.rs` (список lib).
- Q1899 `isSharing` observed (`src/zen/media/ZenMediaController.sys.mjs:80–82`): `get isSharing()` возвращает `!this.controller` у класса `ZenMediaCard` (:23, тот же файл); цели B049 — геттеры контроллера :134/:143/:152.
- Q1899 дизайн: `pub fn is_sharing(controller: Option<u64>) -> bool` (`src/zen/media/lib.rs:54`) — непрозрачный handle (прецедент); носитель `ZenMediaCard` не тронут AS-IS (реэкспорт глот-макро в `media/mod.rs`); JS-truthiness (`!controller` истинно и для `0`/`""`/`null`) смоделирована как presence: `None`→true, `Some(_)`→false; nullish-строки не фабриковались.
- Мёртвое дерево: `src/zen/tests/` не объявлен в `src/zen/mod.rs` — никогда не компилировался; в `src/zen/tests/media_tests.rs` лежит устаревший черновик `test_media_card_is_sharing`, совпадающий с семантикой Q1899 — только справка, не источник порта.
- Family flip: канонические имена flip'нуты ровно в 17 позиций в DONE (filter ×13, storePath ×3, isSharing ×1) с пометкой `canonical-name-match; equivalence unverified`; итоги DONE=808/NOT_STARTED=2405 (всего 3213).
- Quirks: filter — индексная/массивная/truthiness/sparse-семантика (дыры пропускаются, индекс — исходный); store_path — без нормализации пути, пустое имя файла проходит как есть; is_sharing — truthiness vs presence (см. дизайн).
- §5-дух — баг тестового оракула исправлен сразу: `domain_small_exhaustive_oracle` паниковал на `mask >> 8` для `u8` в debug — предикат переписан на явный match битов 0..3, маска 0..16; регресс входит в 7 тестов.
- Тесты: `tests/zen_common_filter_tests.rs`, `tests/zen_live_folders_store_path_tests.rs`, `tests/zen_media_is_sharing_tests.rs` — по 7 на функцию, 21/21 зелёные.
- Baselines: compare-progress (repo root) **2655/696/54/441/2202**; тесты **1682/0/0**; clippy 191; check 118; очередь DONE=808/NOT_STARTED=2405.


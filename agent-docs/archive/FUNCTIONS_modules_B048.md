# Архив FUNCTIONS — модули батча B048 (3 секции)
# Перенесено из FUNCTIONS.md (исходные строки 23–31, ротация при появлении B050). История сохраняется полностью.

## Модуль: ZenEmojiPicker / filter (B048)
Clean-room `filter` (Q0720; место вызова `.filter(...)` в `src/zen/common/emojis/ZenEmojiPicker.mjs:155` внутри `#onSearchInput` :150–173, предикат `emoji.tags.some(...)`): `pub fn filter<'a, T>(items: &'a [T], predicate: impl Fn(&T) -> bool) -> Vec<&'a T>` (`src/zen/common/emoji_ops.rs:106`) — generic-HOF над срезом со швом-предикатом (прецедент `for_each`); предикат эмодзи остаётся у вызывающей стороны (`lazy.ZenEmojisData` не портирован); реэкспорт `common/mod.rs`.

## Модуль: ZenLiveFoldersManager / storePath (B048)
Clean-room `get #storePath()` (Q1861; `src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:612–614`, `#saveFilename = "zen-live-folders.jsonlz4"` :35): `pub fn store_path(profile_dir: &str, save_filename: &str, join: impl FnOnce(&str, &str) -> String) -> String` (`src/zen/live_folders/lib.rs:160`) — шов PathUtils FFI, порядок аргументов profileDir-first закреплён тестом; реэкспорт `live_folders/mod.rs`.

## Модуль: ZenMediaCard / isSharing (B048)
Clean-room `get isSharing()` (Q1899; `src/zen/media/ZenMediaController.sys.mjs:80–82`, класс `ZenMediaCard` :23): `pub fn is_sharing(controller: Option<u64>) -> bool` (`src/zen/media/lib.rs:54`) — непрозрачный handle (прецедент), носитель `ZenMediaCard` AS-IS; truthiness `!this.controller` смоделирована как presence (`None`→true, `Some(_)`→false).


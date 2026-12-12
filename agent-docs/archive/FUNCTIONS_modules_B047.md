# Архив FUNCTIONS — модули батча B047 (3 секции)
# Перенесено из FUNCTIONS.md (исходные строки 22–29, ротация при появлении B049). История сохраняется полностью.

## Модуль: nsZenLiveFolderProvider / requestSave (B047)
Clean-room `requestSave()` (`src/zen/live-folders/ZenLiveFolder.sys.mjs:121-123`, Q1803): `request_save(manager: &ZenLiveFoldersManager)` (`src/zen/live_folders/live_folder.rs`) — the single delegation `this.manager.saveState();`; the `this.manager` read goes in as the projection (Q1762 pattern), no seam — the callee `save_state` is already ported at its own queue position (Q1831, AS-IS mocked; the JS `saveState(soon = true)` `:635` default argument, the call site passes nothing); consumers `:77` (fetch success path, before `manager.onLiveFolderFetch`) and `ZenLiveFoldersManager.sys.mjs:445` (error path, followed by `return`).

## Модуль: ZenLiveFoldersManager / getFolder (B047)
Clean-room `getFolder(id)` (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:201-203`, Q1817): `get_folder<'a>(live_folders: &'a HashMap<String, LiveFolder>, id: &str) -> Option<&'a LiveFolder>` (`src/zen/live_folders/lib.rs`) — the pure `Map` lookup under `// Public API`; the private field `liveFolders` (`:42` init `new Map()`; writers `:244`/`:309`/`:709`, delete `:408` — recorded) goes in as the projection (Q1762 pattern); free function — the field is private and no insertion port exists; JS miss (`undefined`) → `None`; consumers `:187` (optional chaining) + UI `:56`/`:197` (namespace-shape calls).

## Модуль: ZenLiveFoldersManager / makeCompositeId (B047)
Clean-room `#makeCompositeId(folderId, itemId)` (`src/zen/live-folders/ZenLiveFoldersManager.sys.mjs:606-608`, Q1827): `make_composite_id(folder_id: &str, item_id: &str) -> String` (`src/zen/live_folders/lib.rs`) — the template join with the constant `:`, verbatim; the private `#` helper ports as `pub fn` (queue position per the audit); no `this` read → free function (B046 rule); quirk recorded, not fixed: non-injective on `:` — `("a:b","c")` == `("a","b:c")` → `"a:b:c"`; all three call sites pass `(liveFolder.id, item.id)` (`:451`/`:502`/`:533`).

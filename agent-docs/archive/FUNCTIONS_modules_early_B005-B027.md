# Архив FUNCTIONS — ранние модули (без batch-тега) + батчи B005–B027
# Перенесено из FUNCTIONS.md (исходные строки 1–1046, 149 секций). История сохранена полностью; поиск через ctx_search.

## Модуль: ZenWelcome
Управляет экраном приветствия.

### Функции:
- `start_zen_welcome()`: Инициализирует и запускает экран приветствия.
- `fetch_ad_blocker()`: Получает данные о блокировщике рекламы.
- `clear_browser_elements()`: Очищает элементы браузера.
- `animate_initial_stage()`: Запускает начальную анимацию.
- `center_window_on_screen()`: Центрирует окно на экране.
- `lock_window_size(width, height)`: Блокирует размер окна.
- `unlock_window_size()`: Разблокирует размер окна.
- `initialize_zen_welcome()`: Инициализирует ресурсы приветствия.

## Модуль: ZenDragAndDrop
Управляет логикой перетаскивания элементов.

### Функции:
- `new()`: Создает новый экземпляр `ZenDragAndDrop`.
- `get_drag_image_opacity()`: Возвращает прозрачность изображения перетаскивания.
- `drop_landing_armed()`: Проверяет, "вооружена" ли зона приземления.
- `drag_images()`: Возвращает список изображений перетаскивания.
- `on_drag_start(opacity)`: Обрабатывает начало перетаскивания.
- `on_drag_end()`: Обрабатывает окончание перетаскивания.
- `arm_drop_landing(armed)`: Устанавливает состояние "вооруженности" зоны приземления.
- `add_drag_image(image)`: Добавляет изображение к перетаскиванию.
- `add_drop_landing_rect(x, y, w, h)`: Добавляет прямоугольник зоны приземления.
- `take_drop_landing_rects()`: Извлекает список прямоугольников зоны приземления.
- `essential_tile_rect(event, dragged_tab)`: Вычисляет прямоугольник для "важных" плиток.
- `make_drag_image_non_essential(event)`: Делает изображение перетаскивания не "важным".
- `drag_image_clones(dragged_tab)`: Возвращает клоны изображения перетаскивания.

## Модуль: ZenMigrationUtils
Утилиты для миграции данных.

### Функции:
- `new()`: Создает новый экземпляр `ZenMigrationUtils`.
- `import_items(items, win, options)`: Импортирует элементы.
- `flatten_tabs(items)`: Разворачивает структуру вкладок/папок.
- `apply_items(win, items, workspace_id, parent_folder, depth, context)`: Применяет элементы.
- `create_lazy_tab(win, item, container_tab_id)`: Создает "ленивую" вкладку.
- `pin_tab_into(win, tab, workspace_id, parent_folder)`: Закрепляет вкладку.
- `filter_arc_plan(plan, profile_id)`: Фильтрует план ARC.
- `parse_arc_sidebar(json)`: Парсит боковую панель ARC.
- `apply_arc_sidebar(plan, win, context)`: Применяет план ARC.
- `container_id_for_arc_profile(profile_id)`: Получает ID контейнера для профиля ARC.

## Модуль: ZenUrlbarController
Контроллер URL-бара.

### Функции:
- `new()`: Создает новый экземпляр `ZenUrlbarController`.
- `is_owner(close_seq)`: Проверяет, является ли текущая сессия владельцем.
- `handle_new_tab(were_passed_url, search_clipboard, where_to_open, override_preference)`: Обрабатывает создание новой вкладки.
- `handle_urlbar_close(close_seq)`: Обрабатывает закрытие URL-бара.
- `revert()`: Возвращает URL-бар к исходному состоянию.
- `trim_url(a_url)`: Обрезает URL (удаляет домены, слеши и т.д.).
- `show_domain_only()`: Проверяет, нужно ли показывать только домен.

## Модуль: ZenSpacesSyncModel
Основная модель данных для синхронизации пространств.

### Функции:
- `new(file_path)`: Создает новый экземпляр `ZenSpacesSyncModel`.
- `invalidate()`: Сбрасывает кэш проекций.
- `get_all_record_ids()`: Получает все ID записей.
- `item_exists(id)`: Проверяет существование записи по ID.
- `project_record(id)`: Получает проекцию по ID.
- `is_sidebar_ready()`: Проверяет, инициализирована ли боковая панель.
- `compute_changed_ids()`: Вычисляет измененные ID.
- `has_pending_changes()`: Проверяет наличие ожидающих изменений.
- `mark_uploaded(ids)`: Помечает записи как загруженные.
- `note_applied(id, cleartext)`: Записывает примененную запись.
- `projections()`: Строит полный список проекций.
- `collect_held_ids(ctx, sidebar, pending)`: Собирает ID отложенных элементов.
- `is_tab_record_material(tab_data)`: Проверяет, является ли вкладка материалом для записи.
- `is_syncable_tab(tab_data)`: Проверяет, синхронизируема ли вкладка.
- `project_containers(map)`: Добавляет проекции контейнеров.
- `project_spaces(map, ctx, spaces)`: Добавляет проекции пространств.
- `project_folders(map, ctx, pending)`: Добавляет проекции папок.
- `project_tabs(map, ctx)`: Добавляет проекции вкладок.
- `project_splits(map, ctx)`: Добавляет проекции разделений.
- `project_layout(map, ctx, spaces)`: Добавляет проекцию макета.
- `child_sequence(ctx, scope)`: Строит упорядоченный список дочерних ID.
- `scope_child_folder(ctx, scope, folder_id)`: Находит прямого дочернего элемента папки.
- `tab_identity(tab_data)`: Вычисляет идентичность вкладки (URL, title, icon).
- `projection_context(sidebar)`: Строит контекст проекции.
- `digest_all()`: Вычисляет хеши всех проекций.
- `digest_all_internal(map)`: Вычисляет хеши для переданного мапа.
- `get_pending_ids()`: Возвращает ID отложенных элементов.
- `get_applied_stamp_now()`: Возвращает текущий stamp примененных изменений.
- `get_current_stamp()`: Возвращает текущий stamp боковой панели.
- `get_sidebar_data()`: Возвращает данные боковой панели.
- `guid_for_context_id(user_context_id, create)`: Возвращает GUID контейнера.
- `record_digest(kind, data)`: Вычисляет base64 SHA-256 хеш канонического JSON.
- `canonical_json(value)`: Детерминистичная сериализация JSON.
- `syncable_icon_url(icon)`: Нормализует URL иконки.

## Модуль: ZenSpacesSyncStore
Хранилище для записей синхронизации.

### Функции:
- `new()`: Создает новый экземпляр `ZenSpacesSyncStore`.
- `get_all_ids()`: Получает все ID записей.
- `create_record(id, collection)`: Создает новую запись.
- `apply_incoming_batch(records, count_telemetry)`: Применяет входящий пакет записей.
- `ZenSpacesSyncApplier::apply_batch(records)`: Категоризирует incoming records; DOM/`win` побочные эффекты не в core.
- `ZenSpacesSyncApplier::categorize_incoming(records, sync_normal_tabs)`: Чистая категоризация `incoming` + `handled`.
- `ZenSpacesSyncApplier::resolve_container_id(container_guid, ensure_builtin_container)`: `no guid -> Ok(0)`, unknown -> `Err`.
- `ordered_space_uuids` / `changed_space_order`: `applyOrdering` layout `spaces`.
- `context_id_for_guid` / `builtin_id_for_guid`: `ZenSpacesSyncModel.contextIdForGuid`.
- `apply_containers_filter`: `applyContainers` `if(!data.name)continue`.
- `ordered_essential_tab_ids`: `applyOrdering` `essentials` `len>1`.
- `apply_ordering_core`.
- `partition_container_deletions`.
- `ordered_children`.
- `apply_relative_order_moves`.
- `container_apply_fields`.
- `container_apply_action`.
- `should_propagate_space_order`.
- `ordered_children_with_start`.
- `container_deletion_action`.
- `apply_containers_fail_id`.
- `register_container_guid_call`.
- `space_apply_fields` / `space_visual_changed` / `space_container_changed`.
- `apply_spaces_core`.
- `apply_spaces_resolve`.
- `apply_tabs_core`.
- `apply_tab_update_core`.
- `update_tab_identity_core`.
- `apply_folder_membership_core`.
- `ordered_folders_by_depth`.
- `apply_splits_core`.
- `delete_splits_core`.
- `delete_tabs_core`.
- `delete_folders_core`.
- `delete_spaces_core`.
- `route_tombstones_core`.
- `folder_apply_fields`.
- `apply_folders_core`.
- `folder_icon_changed` / `folder_parent_changed`.
- `apply_ordering_assemble`.
- `apply_tabs_core_with_fail`.
- `ensure_builtin_container` / `register_container_guid` / `forget_container_guid` / `builtin_container_preset`.
- `ContextualIdentityService`.
- `wipe()`: Очищает хранилище.

## Модуль: ZenMediaCard
Структура для отображения медиа-карточек.

### Функции:
- `new()`: Создает новый экземпляр `ZenMediaCard`.

## Модуль: ZenSpaceManager
Менеджер рабочих мест.

### Функции:
- `new()`: Создает новый экземпляр `ZenSpaceManager`.
- `switch_tab_if_needed(tab)`: Переключает вкладку, если необходимо.
- `get_default_container()`: Получает ID контейнера по умолчанию.
- `on_window_resize(event)`: Обрабатывает изменение размера окна.
- `fix_tab_insert_location(tab)`: Исправляет место вставки вкладки.
- `update_overflowing_tabs()`: Обновляет статус переполнения вкладок.
- `handle_tab_close_window()`: Обрабатывает закрытие вкладки/окна.

## Модуль: ZenDownloadAnimation
Конфигурация анимации загрузки.

### Функции:
- `new()`: Создает новый экземпляр `ZenDownloadAnimation`.
- `init()`: Инициализирует слушатели загрузки.
- `handle_new_download()`: Обрабатывает новую загрузку.
- `animate_download(start_position)`: Анимирует загрузку.
- `calculate_distance(start, end)`: Вычисляет расстояние.
- `calculate_optimal_arc(start, end, distance)`: Вычисляет оптимальную дугу.

## Модуль: ZenAboutDialog
Модель данных для диалогового окна "О программе".

### Функции:
- `new()`: Создает новый экземпляр `ZenAboutDialog`.
- `get_version()`: Получает версию.
- `get_build_info()`: Получает информацию о сборке.

## Модуль: ZenFolderComponent
Визуальный компонент папки.

### Функции:
- `new()`: Создает новый экземпляр `ZenFolderComponent`.

## Модуль: ZenFoldersManager
Менеджер логики папок.

### Функции:
- `new()`: Создает новый экземпляр `ZenFoldersManager`.
- `init()`: Инициализирует менеджер папок.
- `init_context_menu()`: Инициализирует контекстное меню.
- `init_tabs_popup()`: Инициализирует всплывающее окно вкладок.
- `init_event_listeners()`: Инициализирует слушатели событий.
- `format_relative_time(timestamp)`: Форматирует относительное время.
- `group_is_collapsible_pins(group)`: Проверяет, является ли группа складной.


## Модуль: split_view
Управление разделением экрана.

### Функции:
- `new()`: Создает новый экземпляр `ZenViewSplitter`.
- `create_empty_split(side)`: Создает пустое разделение (`vsep`/`hsep`).
- `calculate_layout_tree(tabs, grid_type)`: Строит дерево макета (`vsep`, `hsep`, `grid`).
- `ZenViewSplitterNodes::add_leaf(tab, size_in_parent)`: Добавляет листовой узел.
- `ZenViewSplitterNodes::add_split(direction, size_in_parent)`: Добавляет узел разделения.
- `ZenViewSplitterNodes::set_children(parent_index, children_indices)`: Устанавливает дочерние узлы.
- `ZenViewSplitterNodes::add_child(parent_index, child_index, prepend)`: Добавляет дочерний узел.
- `ZenViewSplitterNodes::height_in_parent(node_index)`: Высота в родителе.
- `ZenViewSplitterNodes::width_in_parent(node_index)`: Ширина в родителе.
- `ZenViewSplitterNodes::get_split_node_from_tab(tab)`: Находит индекс листового узла по вкладке.
- `ZenViewSplitterNodes::apply_grid_layout(node_index)`: Рекурсивно вычисляет `position_to_root`.
- `ZenViewSplitterNodes::remove_node(to_remove)`: Удаляет ссылку на узел, перераспределяет `size_in_parent`.
- `ZenViewSplitter::remove_group(group_index)`: Удаляет `_data[groupIndex]`, корректирует `current_view`.
- `ZenViewSplitter::split_tabs(tabs, grid_type, initial_index)`: `splitTabs` core без DOM; `filter_split_tabs`.
- `ZenViewSplitter::existing_split_tab(tabs)`: `tabs.find(tab=>tab.splitView)`.
- `ZenViewSplitter::remove_tab_from_group(tab, group_index)`: `_data` core без DOM.
- `ZenViewSplitter::apply_grid_to_tabs(tabs)`: `tab.splitView=true`.
- `ZenViewSplitter::reset_tab_state(tab, for_unsplit)`: `tab.splitView=false`.

## SessionStore
- `SessionStore::promise_all_windows_restored`, `SessionSaver::run_delayed`. no-op core.


- `reset_position_to_root`.


- `apply_ordering_failed`.

- `folder_live_upgrade`.

- `ordered_apply_ordering_inputs`.

- `apply_relative_order_filter`.

- `apply_relative_order_same_parent`.

- `DOCUMENT_POSITION_PRECEDING`.

- `apply_relative_order_preceding`.

- `apply_relative_order_should_move`.

- `apply_relative_order_can_move`.

- `apply_relative_order_advance_prev`.

- `apply_relative_order_after_prev`.

- `apply_relative_order_prev_parent_present`.

- `apply_relative_order_prev_present_and_parent`.

- `apply_relative_order_should_move_check`.

- `apply_relative_order_move_call`.

## TODO missing functions
- `TODO.md` sorted `[NOT STARTED]` generated by `compare_progress.py`.

- `apply_relative_order_moves_pairs`.

- `apply_relative_order_moves_from_flags`.

- `apply_relative_order_move`.

- `apply_relative_order`.

- `apply_ordering`.

- `apply_ordering_failed_with_inputs`.






































- `split_view_tab_mark`.















- `ContextualIdentityService::get_public_identity_from_id_note`.

- `SessionStore::promise_all_windows_restored_note`.

## Модуль: ZenPGOTraining
Clean-room `accent` packing + `log` (B017).

### Функции:
- `accent(r, g, b, contrast)`.
- `BOOST_ACCENTS`.
- `log(message, dump)` (+ `PGO_LOG_PREFIX`) — B017, см. секцию ниже.

## Модуль: ZenPGOTraining / log (B017)
Clean-room логгер `log` (`src/zen/common/sys/ZenPGOTraining.sys.mjs:10-12`, Q0741) — файл `src/zen/common/pgo_training.rs` (семейство nsZenPGOTraining: `accent`, `BOOST_ACCENTS`). Оригинал: `function log(message) { dump(`[ZenPGOTraining] ${message}\n`); }` — message интерполируется между закреплённым префикс-литералом и завершающим newline; `dump` — bare chrome global (в файле нет import-строк — verified; `Services`/`Ci` там тоже bare): side effect — host state, инжектируется `FnOnce(String)` таргетом, никогда не fabricated. Наблюдаемые call sites (`:83`/`:90`/`:101`/`:120`/`:146`/`:153`/`:247`/`:276`) — каждый передаёт один template string. Queue note: canonical name `log` имеет ТРИ позиции — Q0741 (этот юнит, реализован), Q0809 (`ZenCompactMode.mjs:151` — ДРУГОЕ тело: `console.debug("[Zen Compact Mode]", ...args)` под `_canDebugLog` guard — покрыт canonical-name match, тело pending под deviation name), Q0255 (ambient `.d.ts` declaration `function log(aMsg: string): void;` — scope decision pending). Precedent B013 `currentBrowser`/B014 `sidebar`. B017 also: `accent` — убрана no-op маска `& u32::MAX` (clippy "this operation has no effect"; bit-identical: x & u32::MAX ≡ x для всех u32; doc обновлён). File: `src/zen/common/pgo_training.rs:29`.

## Модуль: ZenVerticalTabsManager / rebuildURLBarMenus (B017)
Clean-room `rebuildURLBarMenus` (`src/zen/common/modules/ZenVerticalTabsManager.mjs:668-670`, Q0725) — файл `src/zen/common/vertical_tabs_manager.rs` (семейство Q0705/Q0706). Оригинал: `rebuildURLBarMenus() { gURLBar.updatePlaceholder(); }` — bare chrome global `gURLBar` (import-строка его не биндит; in-file потребители `:334`/`:339`/`:343`/`:345` читают его bare). Значение глобала и тело метода — host state: receiver инжектируется карриером `URLBar` (opaque, identity-тег модельный — recorded), метод — `FnOnce(URLBar)` таргетом; имя метода живёт host-side на границе шва — observable content юнита = receiver forwarding. Наблюдаемый потребитель: `:661` (внутри try-блока toolbar update, до transition reset). File: `src/zen/common/vertical_tabs_manager.rs:82`.

## Модуль: nsZenUIMigration / clearVariables (B017)
Clean-room `clearVariables` (`src/zen/common/sys/ZenUIMigration.sys.mjs:53-55`, Q0774) — новый файл `src/zen/common/ui_migration.rs` (семейство nsZenUIMigration). Оригинал: `clearVariables() { this._migrationVersion = this.MIGRATION_VERSION; }` — присваивание идёт через сеттер `_migrationVersion` (`:41-43`, Q0772: `Services.prefs.setIntPref(this.PREF_NAME, value)` при `PREF_NAME = "zen.ui.migration.version"` (`:18`) — FFI-сторона отдельная позиция, NOT_STARTED); карриер моделирует pref-value slot. Записываемое значение — наблюдаемая классовая константа `MIGRATION_VERSION = 9` (`:19`), закреплена (`pub const`). Write unconditional (без guard, без read-back). Domain int-pref сверх "int" не наблюдался — i32 model (NSPR int32; recorded as unknown). Наблюдаемый потребитель: `init` (`:31`, Q0770 — legacy scaffold в `downloads/lib.rs`). File: `src/zen/common/ui_migration.rs:29`.

## Модуль: ZenProgressBar / onStateChange + onLocationChange (B017)
Clean-room пара delegation-входов (`src/zen/common/sys/ui/ZenProgressBar.sys.mjs:20-22` и `:24-26`, Q0785/Q0786) — новый файл `src/zen/common/progress_bar.rs` (семейство ZenProgressBar; единственный import файла — `ZenUIComponent`). Оригинал: `onStateChange(aWebProgress) { this.#checkBrowserProgress(aWebProgress); }` и `onLocationChange(webProgress) { this.#checkBrowserProgress(webProgress); }` — однострочные делегации приватному `#checkBrowserProgress` (`:64`, Q0789 — своя позиция, NOT_STARTED; private-`#`-method free-function seam, B013 precedent). Вызовы в оригинале un-awaited (fire-and-forget; чекер async — awaits `#promise`); юниты моделируют синхронный delegation seam, async-завершение таргета — host-side (recorded). Карриер `WebProgress` — opaque identity-тег (progress-объекты — host state; members не читаются). Parameter names различаются (`aWebProgress` vs `webProgress`) — оба форвардятся as-is (recorded). Наблюдаемые потребители: внешняя progress-listener регистрация (host side, через `listenBrowserTabsProgress` `:16`) и sibling `on_TabSelect` (`:31` — вызывает `onLocationChange`). File: `src/zen/common/progress_bar.rs:44` и `:58`.

## Модуль: ZenGradientGenerator
Clean-room `getAccentColorForUI`.

### Функции:
- `get_accent_color_for_ui(accent_color, is_dark_mode, instance_is_dark_mode)`.

## Модуль: ZenModsMarketplaceChild
Clean-room `actionButton` pure lookup; no Firefox DOM.

### Функции:
- `action_button(elements)`.
- `ActionButton::new`.
- `ACTION_BUTTON_ID`.
- `action_button_uninstall(elements)`.
- `ACTION_BUTTON_UNINSTALL_ID`.

## Модуль: ZenMediaController
Clean-room `activateMediaControls` pure request; no DOM/ZenMediaCard.

### Функции:
- `activate_media_controls(media_controller, browser, cards)`.
- `MediaController`.
- `MediaController::new`.
- `MediaBrowser`.
- `MediaBrowser::new`.
- `MediaCardEntry`.
- `MediaCardEntry::new`.
- `MediaCardRequest`.

## Модуль: ZenMediaController / activateMediaDeviceControls
Clean-room `activateMediaDeviceControls` pure request; no DOM/ZenMediaCard.

### Функции:
- `activate_media_device_controls(browser, cards)`.
- `MediaDeviceBrowser`.
- `MediaDeviceBrowser::new`.
- `MediaDeviceCard`.
- `MediaDeviceCard::new`.
- `MediaDeviceActivation`.

## Модуль: ZenViewSplitter / activateSplitView
Clean-room `activateSplitView` pure state+grid request; no DOM.

### Функции:
- `activate_split_view(splitter, split_data, reset)`.
- `SplitViewActivation`.

## Модуль: ZenLibraryHistorySection
Clean-room `#activeDaysOld`.

### Функции:
- `active_days_old(active_when_days)`.
- `HISTORY_DAYS_OLD`.

## Модуль: ZenFolder / activeGroups
Clean-room `activeGroups`; no DOM.

### Функции:
- `active_groups(groups, current_index)`.
- `FolderGroup`.
- `FolderGroup::new`.

## Модуль: ZenSpaceIcons / activeIndex
Clean-room `activeIndex`; no DOM.

### Функции:
- `active_index(buttons, selected)`.
- `WorkspaceButton`.
- `WorkspaceButton::new`.

## Модуль: ZenSpaceManager / activeScrollbox
Clean-room `activeScrollbox`; no DOM.

### Функции:
- `active_scrollbox(active_workspace_element, fallback_arrow_scrollbox)`.
- `ActiveWorkspaceElement::new`.
- `Scrollbox`.
- `Scrollbox::new`.

## Модуль: ZenLibrary / activeSection
Clean-room `activeSection`.

### Функции:
- `active_section(zen_library_sections, active_tab)`.

## Модуль: ZenLibraryHistorySection / activeSort
Clean-room `#activeSort`.

### Функции:
- `active_sort(is_filter_active)`.
- `SORT_OPTIONS`.

## Модуль: ZenFolders / activeSpaceFolders
Clean-room `activeSpaceFolders`; no DOM.

### Функции:
- `active_space_folders(folders_enabled, root_zen_folders)`.

## Модуль: ZenLibrary / activeTab
Clean-room `activeTab`.

### Функции:
- `active_tab(library)`.

## Модуль: ZenFolder / activeTabs
Clean-room `activeTabs`.

### Функции:
- `active_tabs(folder)`.
- `ActiveTabsFolder`.
- `ActiveTabsFolder::new`.

## Модуль: ZenLibrarySearchSection / activeWhenDays
Clean-room `activeWhenDays`.

### Функции:
- `active_when_days(is_filter_active)`.
- `WHEN_DAYS`.

## Модуль: ZenSpaceManager / activeWorkspace
Clean-room `activeWorkspace`.

### Функции:
- `active_workspace(manager)`.

## Модуль: ZenSpaceManager / activeWorkspaceElement
Clean-room `activeWorkspaceElement`; no DOM.

### Функции:
- `active_workspace_element(active_workspace, workspace_elements)`.
- `WorkspaceElement`.
- `WorkspaceElement::new`.

## Модуль: ZenSpaceManager / activeWorkspaceIndicator
Clean-room `activeWorkspaceIndicator`.

### Функции:
- `active_workspace_indicator(active_workspace_element)`.
- `WorkspaceIndicator`.
- `WorkspaceIndicator::new`.
- `WorkspaceElement::with_indicator`.

## Модуль: ZenSpaceManager / activeWorkspaceStrip
Clean-room `activeWorkspaceStrip`.

### Функции:
- `active_workspace_strip(has_initialized_tabs_strip, active_workspace_element, fallback_arrow_scrollbox)`.
- `WorkspaceElement::with_tabs_container`.

## Модуль: ZenVerticalTabsManager / actualWindowButtons
Clean-room `actualWindowButtons`; no DOM.

### Функции:
- `actual_window_buttons(cached, is_windows_styled_buttons, titlebar_buttonbox_container, nav_bar_titlebar_buttonbox_container)`.
- `WindowButtons`.
- `WindowButtons::new`.
- `TITLEBAR_BUTTONBOX_CONTAINER_SELECTOR`.
- `NAV_BAR_TITLEBAR_BUTTONBOX_CONTAINER_SELECTOR`.
- `ACTUAL_WINDOW_BUTTONS_OVERFLOWS`.

## Модуль: ZenModsMarketplaceChild / addButtons
Clean-room `addButtons`.

### Функции:
- `add_buttons(action_button, action_button_uninstall, is_theme_installed)`.
- `AddButtonsOutcome`.

## Модуль: ZenSpaceManager / addChangeListeners
Clean-room `addChangeListeners`.

### Функции:
- `add_change_listeners(change_listeners, func, opts)`.
- `ChangeListener`.
- `ChangeListener::new`.
- `ChangeListenerOptions`.

## Модуль: ZenGradientGenerator / addColorToCustomList
Clean-room `addColorToCustomList`; no XUL/DOM.

### Функции:
- `add_color_to_custom_list(custom_color_list, color)`.
- `CustomColorListItem`.

## Модуль: ZenGradientGenerator / addCustomColor
Clean-room `addCustomColor`.

### Функции:
- `add_custom_color(color, color_opacity)`.

## Модуль: EventTarget / addEventListener
Clean-room `addEventListener`.

### Функции:
- `add_event_listener(listeners, event_type, callback, options)`.
- `EventListener`.
- `EventListener::new`.
- `EventListenerOptions`.

## Модуль: ZenCompactMode / addHasPolyfillObserver
Clean-room `addHasPolyfillObserver`.

### Функции:
- `add_has_polyfill_observer(sidebar, toolbar_wrapper)`.
- `SelectorExistenceObserver`.
- `HasPolyfillObservers`.
- `HAS_POLYFILL_ATTRIBUTES`.
- `ZEN_COMPACT_MODE_ACTIVE`.
- `SIDEBAR_OBSERVER_SELECTOR`.
- `TOOLBAR_OBSERVER_SELECTOR`.
- `TOOLBAR_WRAPPER_ID`.

## Модуль: ZenKeyboardShortcuts / addKeys
Clean-room `addKeys`.

### Функции:
- `add_keys(keys, zen_keys)`.
- `KeyData`.
- `KeyCategoryMap`.
- `AddKeysResult`.

## Модуль: EventTarget / addListener
Clean-room `addListener`.

### Функции:
- `add_listener(listeners, listener)`.

## Модуль: ZenCompactMode / addMouseActions
Clean-room `addMouseActions`.

### Функции:
- `add_mouse_actions(urlbar_target, hoverable_elements, document_element_target, document_target)`.
- `MouseActionRegistration`.
- `MouseActions`.

## Модуль: ZenPinnedTabsObserver / addPinnedTabListener
Clean-room `addPinnedTabListener`.

### Функции:
- `add_pinned_tab_listener(listeners, handler)`.
- `PinnedTabListener`.

## Модуль: ZenSpaceManager / addPopupListeners
Clean-room `addPopupListeners`.

### Функции:
- `add_popup_listeners(workspace_actions_target, container_tab_menu_target)`.
- `PopupListenerRegistration`.
- `PopupListeners`.

## Модуль: ZenZapDissolve / mix1
Clean-room `mix1` (GLSL-хелпер шейдера zap-dissolve).

### Функции:
- `mix1(a, b, t)`.

## Модуль: ZenFolder / pinned
Clean-room `pinned`: геттер + наблюдённо игнорируемый сеттер.

### Функции:
- `ZenFolderPinned::pinned()`.
- `ZenFolderPinned::set_pinned(value)` → `PinnedSetterDisposition`.
- `PinnedSetterDisposition`.

## Модуль: ZenFolders / toCssValue
Clean-room `toCssValue` (внутренний хелпер `#animateItem`).

### Функции:
- `to_css_value(prop, value)`.
- `CssPropertyValue`.

## Модуль: ZenLibrarySearchSection / onSearchChanged
Clean-room `onSearchChanged` (пустой хук базового класса).

### Функции:
- `on_search_changed()` → `SectionHookDisposition`.
- `SectionHookDisposition`.

## Модуль: ZenLibrarySearchSection / onFiltersChanged
Clean-room `onFiltersChanged` (пустой хук базового класса).

### Функции:
- `on_filters_changed()` → `SectionHookDisposition`.

## Модуль: ZenLibrarySections / onListScrolledToEnd
Clean-room `onListScrolledToEnd`: базовый пустой хук + пагинационные оверрайды Downloads/History.

### Функции:
- `on_list_scrolled_to_end()` → `SectionHookDisposition`.
- `downloads_on_list_scrolled_to_end(visible_count, limit, page_size)` → `(usize, bool)`.
- `history_on_list_scrolled_to_end(exhausted, has_places_query, limit, page_size)` → `(usize, bool)`.
- `PAGE_SIZE` = 100.

## Модуль: nsZenWorkspaceCreation / connectedMoveCallback
Clean-room `connectedMoveCallback` (пустой lifecycle-хук кастомного элемента).

### Функции:
- `connected_move_callback()` → `ElementMoveDisposition`.
- `ElementMoveDisposition`.

## Модуль: ZenSpacesSyncStore / changeItemID
Clean-room `changeItemID` (наблюдённо подавленный engine-op).

### Функции:
- `change_item_id(id, new_id)` → `SyncStoreOpDisposition`.
- `SyncStoreOpDisposition`.

## Модуль: ZenSpacesSyncTracker / trackRemainingChanges
Clean-room `trackRemainingChanges` (пустой оверрайд Tracker-контракта).

### Функции:
- `track_remaining_changes()` → `SyncTrackerOpDisposition`.
- `SyncTrackerOpDisposition`.

## Модуль: gZenMarketplaceManager / observe
Clean-room `observe` (observer-хук: ровно одна сборка mods-списка на вызов).

### Функции:
- `observe(build_mods_list)` (closure-injection; вызов билдера ровно один раз).

## Модуль: nsZenAboutDialog / version+update ops
Clean-room операции диалога About: определение rolling-версии, форматирование build id, null-guard диспетчёр апдейта.

### Функции:
- `is_rolling_version(version)` → `bool` (`includes("t")`).
- `build_date(build_id)` → `String` (ISO-дата из 8 первых UTF-16 юнитов, JS slice-семантика).
- `check_for_updates(updater)` (Option<&dyn Fn()>; диспетч `check()` при наличии апдейтера).
- `start_download(updater)` (Option<&dyn Fn()>; диспетч `allowUpdateDownload()`).

## Модуль: gZenMarketplaceManager / _importThemes Promise
Clean-room контракт конструирования file-import promise (разрешение ровно один раз на событие).

### Функции:
- `promise(event)` → `FileImportOutcome` (enum-событие change/timeout/cancel → resolve(file)/resolve(null)/pending + флаг очистки таймаута).
- `IMPORT_TIMEOUT_MS` = 60000.
- `FileImportEvent`, `FileImportOutcome`, `FileImportResolution`.

## Модуль: ZenBoostShareDialog / boost data + pan guards + distance
Clean-room операции диалога шаринга boost: проекция цепочки boostData, guard-диспетч drag-pan, эвклидово расстояние.

### Функции:
- `boost_data(boost)` → `&ShareBoostData` (цепочка `boost.boostEntry.boostData`, carriers только с наблюдаемыми членами).
- `zen::boosts::add_event_listener(DragPointerEvent)` → `DragDispatchDisposition` (button/drag guards мousedown :264 / mousemove :272; module-qualified — distinct unit from the common/event_listeners `add_event_listener` bullet above).
- `distance(a, b)` → `f64` (`Math.hypot(dx, dy)`).
- `ShareDialogBoost`, `ShareBoostEntry`, `ShareBoostData`, `DragPointerEvent`, `DragDispatchDisposition`.

## Модуль: ZenBoostsEditor / isDarkMode mirror
Clean-room зеркало dark-state opener-темпикера.

### Функции:
- `is_dark_mode(picker)` → `bool` (прямое чтениеleaf `gZenThemePicker.isDarkMode`).
- `OpenerThemePicker`.

## Модуль: ZenBoostsEditor / inspector + close button handlers (B005)
Clean-room диспетчи кнопок инспектора и закрытия редактора boost (closure-injection, ровно один вызов на нажатие).

### Функции:
- `zen::boosts::on_inspector_button_pressed(send_query)` → `()` (ровно один `sendQuery("ZenBoost:OpenInspector")`, BoostsEditor :641-643; транспорт JSActor — вне модели).
- `zen::boosts::on_close_pressed(close_window)` → `()` (ровно один `editorWindow.close()`, BoostsEditor :1573-1575; окно — host-граница, вне модели).

## Модуль: ZenBoostsManager / shared-domain host comparison (B005)
Clean-room проверка валидности shared-домена через сравнение хоста распарсенного URL.

### Функции:
- `url(domain, parsed_url_host)` → `bool` (хост == lowercased domain; `None` = путь catch → false, BoostsManager :821-824; WHATWG-парсинг инжектится, не переизобретается).

## Модуль: ZenSelectorComponent / clamp (B005)
Clean-room клампирующая функция поверх ES-семантики `Math.min`/`Math.max`.

### Функции:
- `clamp(x, min, max)` → `f64` (`Math.min(Math.max(x, min), max)`, SelectorComponent :566-568; NaN-пропагация и signed-zero пары — spec-каскад `js_max`/`js_min`, не Rust `f64::min/max`).

## Модуль: ZapOverlay / mode getter (B005)
Clean-room зеркало приватного поля `#mode` оверлея zap.

### Функции:
- `mode(state)` → `&str` (прямое чтение `#mode`, ZapOverlayChild :51-53; carrier `ZapOverlay { mode }` гарантирует наличие поля).
- `ZapOverlay`.

## Модуль: nsZenEmojiPicker / getSVGURL (B006)
Clean-room построитель URL selectable-иконки: фиксированный `chrome://`-префикс + интерполяция `icon`.

### Функции:
- `zen::common::get_svgurl(icon)` → `String` (`getSVGURL`, EmojiPicker :301-303; имя юнита по конвенции canonical_name — TODO.md:778 `get_svgurl`, нормализатор не разделывает слитные заглавные `SVGURL`).

## Модуль: ZenBoostsChild / notify dispatch (B006)
Clean-room actor-диспетчи уведомлений: фиксированное имя сообщения `ZenBoost:Notify` + payload `{ topic, msg }`; транспорт `sendAsyncMessage` инжектится (closure-injection).

### Функции:
- `zen::boosts::send_notify(topic, msg, send_async_message)` → `()` (ровно один диспатч `"ZenBoost:Notify"` c `NotifyPayload { topic, msg }`; JS default `msg = null` → `None`, BoostsChild :436-438).
- `zen::boosts::on_picker_selection(css_selector, send_notify_dispatch)` → `()` (ровно один `sendNotify("selector-picker-picked", cssSelector)`, BoostsChild :318-320; привязка callback :309).
- `NotifyPayload<'a>` (наблюдаемые поля `topic`, `msg`; ничего не fabricated).

## Модуль: ZapOverlay / handleSelectComponentSelect (B006)
Clean-room диспатч select-callback'а: ровно один `#handleZap(cssSelector, this.#mode)`; приватный `#handleZap` — не позиция очереди, инжектится.

### Функции:
- `zen::boosts::handle_select_component_select(state, css_selector, handle_zap)` → `()` (форвардит `(css_selector, &state.mode)` в заданном порядке, ZapOverlayChild :99-101; binding :41).

## Модуль: ZenBoostShareDialog / buildSmoothPath (B007)
Clean-room построитель SVG-пути: `M` в первой точки, `Q`-кривые с midpoint'ами по каждой паре соседних точек, `L` до последней; канонический канал ошибки JS (`TypeError` при `path.length === 0`) смоделирован как `None`.

### Функции:
- `zen::boosts::build_smooth_path(points)` → `Option<String>` (`buildSmoothPath`, ShareDialog :465-478; пустой вход → `None` — модель `TypeError`; `Q` midpoints `(pj+pi)/2` ≙ `(p[j]+p[i])/2`; формат строки: `"M x y"` → `" Q … x y"` → `" L x y"`; координаты `{}`-форматированы без научной нотации).

## Модуль: ZenBoostsEditor / resolveFontSlot + toXY (B007)
Clean-room резолв слота шрифта boost'а по списку GENERIC-меток и чистая полярно-декартова проекция; обе функции чистые, без зависимостей.

### Функции:
- `zen::boosts::resolve_font_slot(slot, installed)` → `Option<String>` (`resolveFontSlot`, Editor :431-439; пустой слот → `None` — `installed[undefined]` ≙ miss; const `GENERIC_FONT_LABELS` — 6 системных меток; кастом JS-quirk `in`-prototype вне домена входа — записано в FINDINGS; owned `String` вместо `<&'a str>` — generic-blindness обход, см. FINDINGS).
- `zen::boosts::to_xy(deg, ra, cx, cy)` → `(f64, f64)` (`toXY`, Editor :1149-1152, стрелочная функция closure-capture `cx`/`cy` → явные параметры; `x = cx + ra * cos(rad)`, `y = cy + ra * sin(rad)`, `rad = (deg - 90) * PI / 180`; `Math.PI` ≙ `std::f64::consts::PI`).

## Модуль: ZenBoostsManager / getActiveBoostId (B007)
Clean-room чтение active boost id домена; `#getDomainEntry` — приватный `#`-метод (не позиция очереди, B006 precedent) и хост `Map` не fabric'ится: lookup инжектится closure-injection.

### Функции:
- `zen::boosts::get_active_boost_id(domain, get_domain_entry)` → `Option<String>` (`getActiveBoostId`, Manager :156-163; `entry = #getDomainEntry(domain)`, затем `entry.activeBoostID ?? null` → `and_then` по `Option`; carrier `DomainEntry { active_boost_id }` — type-guaranteed, наблюдение :106-111 `#createDomainEntry`).
- `DomainEntry` (наблюдаемое поле `active_boost_id: Option<String>`; ничего не fabricated).

## Модуль: ZenUIManager / urlbar delegates (B008, дописан B009)
Clean-room тонкие делегации `ZenUIManager` → приватному полю `#urlbar = new nsZenUrlbarController()` (`:41`); инстанс контроллера — host state, не fabric'ится, каждая диспатч-цель инжектится `impl FnOnce` (closure-injection precedent: B005/B006). Канонические имена делегаций совпадают ещё с 5 позициями контроллера (Q2109/Q2110/Q2111/Q2113/Q2106) — queued DONE через canonical-name-match; equivalence unverified (записано в FINDINGS).

### Функции:
- `zen::common::revert_urlbar(revert)` → `()` (`revertUrlbar`, ZenUIManager :626-628; `this.#urlbar.revert();` — ровно один диспатч, без аргументов и возврата; цель `revert()` контроллера :191 — отдельная позиция, legacy-scaffold в `urlbar/lib.rs:122`).
- `zen::common::on_urlbar_open(on_urlbar_open)` → `()` (`onUrlbarOpen`, :630-632; цель контроллера :304 — `#openedOnTab = new WeakRef(...)` + `setTimeout`, отдельная позиция).
- `zen::common::on_urlbar_close(on_urlbar_close)` → `()` (`onUrlbarClose`, :634-636; цель контроллера :313 — proxystate-read, отдельная позиция).
- `zen::common::enable_commands_mode(event, enable_commands_mode)` → `()` (`enableCommandsMode`, :638-640; `event` форвардится нетронутым; opaque carrier `CommandsModeEvent` — члены не наблюдались на этой позиции, не fabricated; цель контроллера :352 `event.preventDefault()` — отдельная позиция).
- `zen::common::get_open_uilink_where(url, browser, open_uilink_where, get_open_uilink_where)` → `String` (`getOpenUILinkWhere`, :642-644; все три аргумента форварятся, результат цели — verbatim; `@returns {string}` контроллера :418; opaque carrier `MozBrowser` — `@param {MozBrowser}` :416, члены не наблюдались здесь).
- `zen::common::matches_close_token(close_token, event, matches_close_token)` → `bool` (`matchesCloseToken`, :618-620, B009; оба аргумента форварятся, результат цели — verbatim; `@returns {boolean}` контроллера :173; opaque-карриеры `CloseToken` (`@param {object}`, :171) и `UrlbarClosedEvent` (`@param {CustomEvent} — A ZenURLBarClosed event.`, :172); цель контроллера :175 — позиция Q2106, name-matched через это же каноническое имя).
- `MozBrowser`, `CommandsModeEvent`, `CloseToken`, `UrlbarClosedEvent` (opaque-карриеры наблюдённых параметров; members unknown — не fabricated shape, не fabricated DOM).

## Модуль: ZenUIManager / toast + popup-tracking delegates (B009)
Clean-room делегации `ZenUIManager` → `#toasts = new nsZenToastManager()` (`:40`) и `#popupTrackingElements = new Set()` (`:45`); host state не fabric'ится, операции цели инжектятся `impl FnOnce` (B005-B008 precedent).

### Функции:
- `zen::common::show_toast(message_id, options, show)` → `ToastShowPromise` (`showToast`, :312-314, doc :306-311 «Shows a toast message. See nsZenToastManager.show for the options.»; цель `async show` — Promise-хендл форвардится verbatim; `options = {}` default — target-side; opaque-карриеры `ToastShowOptions` / `ToastShowPromise` — no then/await machinery, marketplace.rs `promise` precedent).
- `zen::common::hide_toast(message_id, hide)` → `()` (`hideToast`, :322-324, doc :316-321 «Takes a toast down before its timeout...»; цель `hide` синхронна, без возврата — ZenToasts.mjs:72).
- `zen::common::add_popup_tracking_attribute(element, add)` → `()` (`addPopupTrackingAttribute`, :427-429, doc :422-426 «Adds the 'has-popup-menu' attribute...»; один `Set.prototype.add` диспатч; `Element` — opaque carrier `PopupElement`, no fabricated DOM).
- `zen::common::remove_popup_tracking_attribute(element, remove)` → `()` (`removePopupTrackingAttribute`, :431-433; один `Set.prototype.delete` диспатч; без doc-комментария — наблюдение).
- `ToastShowOptions`, `ToastShowPromise`, `PopupElement` (opaque-карриеры; members unknown — не fabricated shape).

## Модуль: ZenBoostsChild / zap-bar dispatch (B010)
Clean-room `sendZapBarUpdate` — диспатч zap-списка в chrome bar: фиксированное имя сообщения + payload `{ entries }`. Приватный `#sendToZapBar(name, data)` (`ZenBoostsChild.sys.mjs:415-421`, try/catch вокруг `sendAsyncMessage` — сообщение при мёртвом акторе дропается) — не позиция очереди (B006 precedent), инжектится `impl FnOnce`; transport `sendAsyncMessage` — FFI-граница actor-base-class, вне моделируемого домена (как `send_notify` B006).

### Функции:
- `zen::boosts::send_zap_bar_update(entries, send_to_zap_bar)` → `()` (`sendZapBarUpdate`, Child :404-406, doc :399-403 «Sends the current zap list to the chrome bar»; `@param {{selector: string, count: number}[]} entries`; ровно один диспатч `#sendToZapBar("ZenBoost:ZapBarUpdate", { entries })`; observed caller `ZenZapOverlayChild.sys.mjs:181` (entries строятся :171-178 через `querySelectorAll(selector).length`, catch → 0) — отдельная позиция; opaque carrier `ZapBarEntry` — члены элементов на этой позиции делегации не наблюдались, не fabricated; payload `ZapBarUpdatePayload { entries }` — единственное наблюдаемое поле).

## Модуль: promiseInitialized getters (ZenSessionStore + ZenStartup, B010)
Один канонический юнит покрывает 2 позиции: идентичный getter `get promiseInitialized() { return this.#initialized.promise; }` в обоих классах; `#initialized = Promise.withResolvers()` (ZenSessionStore.mjs:8, ZenStartup.mjs:18) — host state, не fabric'ится; карриер отражает полный наблюдаемый набор членов (`promise`, `resolve`); `reject` — часть результата `withResolvers()` по host API, но ни разу не тронут в этих файлах — не наблюдался, не fabricated (записано как unknown). Без JS-runtime-семантики: no withResolvers machinery, no then/await (marketplace.rs / `ToastShowPromise` B009 precedent).

### Функции:
- `zen::common::promise_initialized(resolvers)` → `InitializedPromise` (`promiseInitialized`, ZenSessionStore.mjs:17-19 + ZenStartup.mjs:26-28, doc :14-16 «Resolves once Firefox's SessionStore has finished initializing.» / :22-25 «Resolves once the window has been laid out, the session restored and every startup-ordered Zen feature initialized.»; чистое чтение члена `.promise`; позиции Q0650 + Q0657 — equivalence observed на обеих).

## Модуль: ZenStartup / update-sweep delegate (B010)
Clean-room делегация `ZenStartup.playWindowSweepAnimation()` → импортированной свободной функции из `./ZenUpdates.mjs` (import :7); цель `export async function playWindowSweepAnimation()` (ZenUpdates.mjs:71, await `gZenWorkspaces.promiseInitialized` + DOM/`requestIdleCallback`/`gReduceMotion`/`motion.animate`) — отдельная позиция очереди, не моделируется (no fabricated DOM); async-цель → Promise-хендл форвардится verbatim, no then/await machinery (marketplace.rs / B009 precedent). Наблюдаемые вызовы метода: ZenSpacesSyncApplier.sys.mjs:210, ZenShareManager.mjs:780 (fire-and-forget); цель также await'ится внутри `createWindowUpdateAnimation` (ZenUpdates.mjs:64).

### Функции:
- `zen::common::play_window_sweep_animation(play_window_sweep_animation)` → `SweepAnimationPromise` (`playWindowSweepAnimation`, ZenStartup.mjs:231-233, doc :227-230 «Entry point for privileged modules (e.g. the sync applier) to play the update sweep animation in this window.»; ровно один диспатч без аргументов, хендл — результат цели verbatim; позиция Q0665; opaque carrier `SweepAnimationPromise` — internals не наблюдались на этой позиции).

## Модуль: ZenMigrationUtils / Arc readers (B011)
Clean-room четыре модульно-приватные свободные функции чтения Arc-данных из `src/zen/migration/ZenMigrationUtils.sys.mjs` (единственный export файла — singleton `ZenMigrationUtils`, :729; arc*-функции — свободные, in-file call sites :202, :369, :385-387). Все — plain-data readers: inputs — инъектируемые carrier-структуры (наблюдаемые члены), host state нет, DOM/FFI нет. Наблюдённые константы: `kArcDefaultProfile = "Default"` (:54), `kArcDefaultSpaceId = "thebrowser.company.defaultPersonalSpaceID"` (:39). `typeof`-гарды JS pinned типами carrier'ов (записано, не fabricated).

### Функции:
- `zen::migration::arc_profile_id(marker)` → `String` (`arcProfileId`, :112-117, doc :104-111 «The Chromium profile directory an Arc profile marker refers to. Arc writes `{ default: {} }` for its main profile and `{ custom: { _0: { directoryBasename } } }` for the others.»): non-empty `directoryBasename` → verbatim, иначе `"Default"`; `custom: None` покрывает обе nullish-ступени `marker?.custom?._0` (observationally identical, записано). Carrier: `ArcProfileMarker { custom: Option<ArcCustomProfile> }`, `ArcCustomProfile { directory_basename: Option<String> }` (`_0`-слот). Без trim (в отличие от arcSpaceTitle).
- `zen::migration::arc_space_title(space, index)` → `String` (`arcSpaceTitle`, :119-124): trim-нутый non-empty title → trimmed; иначе `id === kArcDefaultSpaceId ? "Personal" : "Space ${index + 1}"` (`index as u128 + 1` — no overflow panic; bignum-расхождение на `usize::MAX` записано). Carrier: `ArcSpace { title: Option<String>, id: String }`. Caller `:386` (`plan.spaces.length`) — отдельная позиция.
- `zen::migration::arc_space_icon(space)` → `Option<String>` (`arcSpaceIcon`, :126-137): non-empty `emoji_v2` → verbatim; иначе integer `emoji` в `0..=0x10FFFF` → `char::from_u32` (RangeError-зона вне диапазона → `None`, как catch `:134` → undefined); иначе `None`. Carriers: `ArcSpaceIconSource { custom_info: Option<ArcCustomInfo> }`, `ArcCustomInfo { icon_type: Option<ArcIconType> }`, `ArcIconType { emoji_v2: Option<String>, emoji: Option<i64> }`. Recorded divergence: surrogate-range `0xD800..=0xDFFF` — JS даёт lone surrogate, Rust `String` не может его нести (`char::from_u32` → None) → модель даёт `None`; inference: реальные emoji-data не-surrogate.
- `zen::migration::arc_color(color)` → `Option<[f64; 3]>` (`arcColor`, :144-158, doc :139-143 «8-bit `[r, g, b]`, or null for a missing or fully transparent color»): `None`/пропуск канала/`alpha <= 0` → `None`; иначе clamp [0,1] → `*255` → round (NaN проходит clamp и round в обеих языках — verified; ±Inf → 1/0 как `Math.min`/`Math.max`). Carrier: `ArcColor { red, green, blue, alpha: Option<f64> }` (`typeof number`-гард pinned типом; NaN-канал допустим).

## Модуль: ZenBoostsChild / zap-selector add dispatch (B011)
Clean-room `addZapSelector(selector, mode = "zap")` — диспатч add-заявки в parent-actor под фиксированным именем `"ZenBoost:ZapSelector"` с payload `{ action: "add", selector, domain, mode }`. Приватный getter `#hostWithoutPort` (:195-198, `browsingContext.topWindow?.location.host` → `split(":")[0]`) — не позиция очереди (B006 precedent); его результат — host state (DOM/FFI-сторона browsing context) — инжектится вычисленным `domain: Option<&str>` (`None` = JS `undefined`), не пересчитывается. Транспорт `sendQuery` — метод базового класса `JSWindowActorChild` (`extends`, :13) — FFI-граница (как `sendAsyncMessage` у `send_notify` B006); на этой позиции fire-and-forget (без `return`, contrast `getZapSelectors` :212). JS default `mode = "zap"` (:326, doc :324 «"zap" hides the selection, "focus" hides everything else») → `None` → `"zap"`; observed callers `ZenZapOverlayChild.sys.mjs:133` (один аргумент) / `:144` (два аргумента). Sibling `clearZapSelectors` (:340) / `removeZapSelector` (:355) — отдельные позиции очереди, здесь не моделируются.

### Функции:
- `zen::boosts::add_zap_selector(selector, domain, mode, send_query)` → `()` (`addZapSelector`, Child :326-334; doc :322-325): ровно один диспатч `sendQuery("ZenBoost:ZapSelector", { action: "add", selector, domain, mode })`; payload-carrier `ZapSelectorAddPayload<'a> { action, selector, domain, mode }` — четыре наблюдаемых поля, nothing fabricated; фиксированные константы: message name (:328), action `"add"` (:329), default mode `"zap"` (:326).

## Модуль: ZenDownloadAnimation / easing (B012)
Clean-room `easeInOutQuad` — in-file функция внутри `#createArcAnimationSequence` (`src/zen/downloads/ZenDownloadAnimation.mjs:292-294`), ничего не захватывает (`t` — собственный параметр) → свободная функция. Observed caller `:299` (`progress = i / steps`) — отдельная позиция; `steps`/`CONFIG` — host state, не fabricated.

### Функции:
- `zen::downloads::ease_in_out_quad(t)` → `f64` (`easeInOutQuad`, :292-294, Q0854): `t < 0.5 ? 2 * t * t : -1 + (4 - 2 * t) * t` — форма ветвей и порядок операций зеркают ternary. Границы непрерывны (0.5 → 0.5 в обеих ветвях; sandbox-verified). Без range guard (inference: total on f64); NaN → вторая ветвь и propagation. File: `src/zen/downloads/download_animation.rs:30`.

## Модуль: ZenGlanceManager / easing (B012)
Clean-room две in-file функции анимационной последовательности glance (`src/zen/glance/ZenGlanceManager.mjs`). `easeOutCubic` (:856-858) ничего не захватывает. `springEase` (:861-863) захватывает `openingSpring` (`:860`: `this.#openingSpring().progress` — `number[]` равноточечных сэмплов пружины, doc `:935`); продюсер `#openingSpring()` (:919-928, приватный — НЕ позиция очереди) читает host state (`gZenUIManager.springProgress(...)`, Services-сторона) → сэмплы инжектятся как `&[f64]`, не fabricated. Observed caller `:868` (`direction === "opening" ? springEase(progress) : easeOutCubic(progress)`) — отдельная позиция.

### Функции:
- `zen::glance::ease_out_cubic(t)` → `f64` (`easeOutCubic`, :856-858, Q0987): `1 - Math.pow(1 - t, 6)`. RECORDED: имя «Cubic», а наблюдаемый экспонент `6` (шестая степень, не куб) — модель сохраняет наблюдаемое, имя не «чинит». `powi(6)` vs libm `Math.pow` могут расходиться в последнем ulp на не-точных основаниях (recorded; тесты — точные двоичные значения). File: `src/zen/glance/manager_easing.rs:47`.
- `zen::glance::spring_ease(spring, x)` → `Option<f64>` (`springEase`, :861-863, Q0988): `spring[Math.round(x * (spring.length - 1))]`. JS `Math.round` = `floor(x + 0.5)` для конечных x (узел `-0.5 → -0.0` index-эквивалентен 0); NaN → None (JS `arr[NaN]` = undefined); отрицательный индекс → None; индекс ≥ len → None через `get` (+Inf сатурается в касте → None). `length - 1` в f64 — пустая пружина даёт `-1.0` без usize-underflow. JS-гард NaN/negative нужен: Rust-сатурающие касты `as usize` дают 0 для NaN и отрицательных (sandbox-verified) — явные ветви моделируют JS-сторону. File: `src/zen/glance/manager_easing.rs:59`.

## Модуль: ZenCompactMode / state getter (B012)
Clean-room `shouldBeCompact` — getter синглтона (`src/zen/compact-mode/ZenCompactMode.mjs:162-164`): `return !gZenVerticalTabsManager.hidesTabsToolbar;`. Операнд — host state (getter глобального vertical-tabs менеджера; строка `"hidesTabsToolbar"` в `ZenVerticalTabsManager.mjs:747`, потребление `:405`; НЕ позиция очереди — recorded) → инжектится вычисленным `bool`, не пересчитывается (B011 `add_zap_selector` precedent). Observed consumer: `set preference` (:168-170) — отдельная позиция.

### Функции:
- `zen::compact_mode::should_be_compact(hides_tabs_toolbar)` → `bool` (`shouldBeCompact`, :162-164, Q0811):Plain negation инжектированного значения; `bool`-карриер тотален (JS `!`-coercion не-bool-операнда pinned типом — recorded, не fabricated). File: `src/zen/compact_mode/compact_state.rs:32`.

## Модуль: ZenThemeModifier / element separation (B012)
Clean-room `elementSeparation` — getter theme-модификатора (`src/zen/common/zenThemeModifier.js:200-202`): `return Math.min(lazy.elementSeparation, kZenMaxElementSeparation);`. Константа `kZenMaxElementSeparation = 12` (:34). `lazy.elementSeparation` — lazy-pref getter (`defineLazyPreferenceGetter(lazy, "elementSeparation", "zen.theme.content-element-separation", 8)`, :22-27) — host state на `Services.prefs`-стороне (FFI-граница), наблюдаемый default 8 → инжектится числом. Не-числовой домен префа — unknown на этой позиции (recorded). Observed caller `:158` — отдельная позиция.

### Функции:
- `zen::common::element_separation(value)` → `f64` (`elementSeparation`, :200-202, Q0805) + `ZEN_MAX_ELEMENT_SEPARATION = 12.0` (:34): `Math.min(value, 12)` с JS-NaN-семантикой — `Math.min(NaN, k) = NaN`, тогда как Rust `f64::min` возвращает ДРУГОЙ операнд при NaN (sandbox-verified) → явная NaN-ветвь. ±Inf: `min(Inf,12)=12`, `min(-Inf,12)=-Inf` — одинаково в обоих языках. File: `src/zen/common/theme_modifier.rs:41`.

## Модуль: ZenGlanceManager / state accessors + command dispatch (B013)
Clean-room пять юнитов из `src/zen/glance/ZenGlanceManager.mjs`: четыре state-геттера и диспетчер командного сета. Все читают host state менеджера — поле `#detached` (`:67` initial `null`, присваивается хост-объект в `:136-143`, сброс `:204`) и карту `#glances` по id glance (заполняется `#registerGlance` в `:405-412`: `{ tab: newTab, parentTab: currentTab, browser: newTab.linkedBrowser }`; id — `#currentGlanceID`, `:411`). Лупапы (`#glances.get(this.#currentGlanceID)`, `#detached?.browser`) — precomputed host values, инжектятся carrier-ами, не fabricated (value/closure-injection precedent B005-B012). `#`-геттеры — приватные члены класса, но очередь фиксирует каждый как позицию; смоделированы свободными функциями над инжектированными carrier-ами. Carrier-модель: `GlanceNode` — opaque node handle (Browser/Tab элемент), `identity`-тег стоит за JS reference identity; членов ноды на этих позициях не наблюдается и не моделируется. `null`/`undefined` сливаются в `None` (различия null-vs-undefined карриер не проводит — recorded).

### Функции:
- `zen::glance::detached_browser(host)` → `Option<GlanceNode>` (`detachedBrowser`, :69-71, Q0972): `this.#detached?.browser ?? null` — optional-chain чтение члена `browser` хост-объекта с коалесценцией в `null`. Хост-объект (`:136-143`): наблюдения `host`, `wrapper`, `browser`, `startPoint`, `closing`, `resolveClosed`; юнит читает только `browser` (остальные не fabricated). File: `src/zen/glance/manager_accessors.rs:96`.
- `zen::glance::current_browser(entry)` → `Option<GlanceNode>` (`currentBrowser`, :266-268, Q0976): `this.#glances.get(this.#currentGlanceID)?.browser` — выбор члена `browser` записи карты. JSDoc `:264`: "The current browser or null". Queue note: canonical name покрывает вторую позицию Q0633 (`ZenCommonUtils.mjs:35`, static getter `Services.wm.getMostRecentWindow("navigator:browser")` — другая форма; покрыта canonical-name match, equivalence unverified). File: `src/zen/glance/manager_accessors.rs:112`.
- `zen::glance::current_tab(entry)` → `Option<GlanceNode>` (`currentTab`, :275-277, Q0977): `?.tab` — тот же лупап/injection, член `tab`. JSDoc `:273`. File: `src/zen/glance/manager_accessors.rs:124`.
- `zen::glance::current_parent_tab(entry)` → `Option<GlanceNode>` (`currentParentTab`, :284-286, Q0978): `?.parentTab` — член `parentTab`. JSDoc `:282`. File: `src/zen/glance/manager_accessors.rs:136`.
- `zen::glance::handle_main_command_set(command_id, detached, close_detached_glance, close_glance, split_glance)` (`handleMainCommandSet`, :245-259, Q0975): диспетчер по карте `commandHandlers` с двумя фиксированными ключами — `cmd_zenGlanceClose` (truthiness `this.#detached` выбирает `closeDetachedGlance()` vs `closeGlance({ onTabClose: true })`) и `cmd_zenGlanceSplit` (`splitGlance()`); `const handler = commandHandlers[command.id]; if (handler) { handler(); }` — неизвестный id → без вызова (exact key match). `command.id` — инжектированная вычисленная `&str` (`event.target` — host state); три метода менеджера инжектируются `impl FnOnce` (closure-injection precedent). File: `src/zen/glance/manager_accessors.rs:157`.

## Модуль: ZenFolder / isZenFolder (B014)
Clean-room константный геттер `isZenFolder` (`src/zen/folders/ZenFolder.mjs:110-112`, Q0892) — файл `src/zen/folders/zen_folder.rs` (семейство nsZenFolder/nsZenFolders: сюда же `active_groups`/`active_tabs` из ZenFolder.mjs и `active_space_folders` из ZenFolders.mjs — конвенция файла). Оригинал: `get isZenFolder() { return true; }` на классе `nsZenFolder extends MozTabbrowserTabGroup` (`:11`) — константный геттер, членов receiver не читает; receiver-домен смоделирован opaque-хандлов `ZenFolderHandle` (identity-тег = модельный тег JS reference identity, не член оригинала — recorded, B013 GlanceNode precedent); тело — константа. потребители: truthiness-чтения (`el?.isZenFolder`, `!folder?.isZenFolder` — ZenSpacesSyncApplier.sys.mjs:228/:445) и patch-сайт `=== true` (SessionStore-sys-mjs.patch:250) — value domain пинится в строгий bool `true`. File: `src/zen/folders/zen_folder.rs:108`.

## Модуль: ZenFolders / folder duration getters (B014)
Clean-room два приватных `#`-геттера длительностей (`src/zen/folders/ZenFolders.mjs:1710-1712` и `:1714-1716`, Q0952/Q0953) — класс `nsZenFolders extends nsZenDOMOperatedFeature` (`:38`); `#`-геттеры — приватные члены класса, но очередь фиксирует каждую позицию; смоделированы свободными функциями. Оба: `return this._dontAnimateFolder ? 0 : 0.18/0.2;`. Поле `_dontAnimateFolder` не имеет сайта присваивания в `src/` (recorded: producer side unobserved — поле `undefined` → falsy); truthiness инжектится вычисленным `bool` (карриер сворачивает undefined/null/falsy в одну сторону — B013 precedent). Дробные литералы `0.18`/`0.2` — ближайшие f64, идентичные JS `Number` parse (оба correctly rounded; пинятся bit-exact в тестах). Потребители: animation — `:1782`, `:2000`, `:2063`, `:2088`, `:2214`, `:2274`, `:2315`, `:2349`; reveal — `:2303` (отдельные позиции). File: `src/zen/folders/zen_folder.rs:126` и `:144`.

## Модуль: ZenVerticalTabsManager / navigatorToolbox (B014)
Clean-room identity-форвардер `navigatorToolbox` (`src/zen/common/modules/ZenVerticalTabsManager.mjs:51-53`, Q0706) — новый файл `src/zen/common/vertical_tabs_manager.rs` (аксессоры объекта-менеджера; менеджер — object literal: `toggleExpand` `:45-49`, `initRightSideOrderContextMenu` `:55`). Оригинал: `get navigatorToolbox() { return gNavToolbox; }` — bare chrome global (import-строка его не биндит; единственный in-file потребитель `:682` читает `const toolbox = gNavToolbox;` в `_updateMaxWidth` — отдельная позиция). Значение глобала — host state, инжектится хэндлом `NavToolbox` (opaque, identity-тег модельный — recorded), никогда не recomputed. Тот же глобал форвардится compact-mode `sidebar` (`ZenCompactMode.mjs:202-204`, своя позиция — отдельное имя над тем же карриером). File: `src/zen/common/vertical_tabs_manager.rs:42`.

## Модуль: ZenCompactMode / sidebar (B014)
Clean-room identity-форвардер `sidebar` (`src/zen/compact-mode/ZenCompactMode.mjs:202-204`, Q0814) — новый файл `src/zen/compact_mode/sidebar.rs`. Оригинал: `get sidebar() { return gNavToolbox; }` — тот же bare global `gNavToolbox`, что и `navigatorToolbox` (ZenVerticalTabsManager.mjs:51-53): две отдельные позиции, два отдельных имени, один инжектированный карриер `NavToolbox` (определён в `zen::common`, импортирован сюда — cross-module import precedent). Сibling `get sidebarIsOnRight()` (`:192-200`, prefs-backed `"zen.tabs.vertical.right-side"` с кэшем `_sidebarIsOnRight`) — отдельная позиция, не спутана. Canonical-name note: имя `sidebar` в очереди также покрыывает `ZenSessionManager.sys.mjs:467` (`get #sidebar() { return this.#sidebarObject.data; }`) и `:475` (`set #sidebar(data) { this.#sidebarObject.data = data; }`) — другие тела, canonical-name match, equivalence unverified (recorded в FINDINGS; B013 currentBrowser/Q0633 precedent). File: `src/zen/compact_mode/sidebar.rs:35`.

## Модуль: ZenVerticalTabsManager / toggleExpand (B015)
Clean-room prefs-тугл `toggleExpand` (`src/zen/common/modules/ZenVerticalTabsManager.mjs:45-49`, Q0705) — файл `src/zen/common/vertical_tabs_manager.rs` (аксессоры объекта-менеджера; менеджер — object literal). Оригинал: `const newVal = !Services.prefs.getBoolPref("zen.view.sidebar-expanded"); Services.prefs.setBoolPref("zen.view.sidebar-expanded", newVal); Services.prefs.setBoolPref("zen.view.use-single-toolbar", false);`. `Services` — bare chrome global (import-строка его не биндит — grep evidence; тот же bare-global паттерн, что и `gNavToolbox`). FFI-граница `Services.prefs`: чтение инжектится `impl FnOnce() -> bool`, две записи — одним `impl FnMut(&str, bool)` таргетом (наблюдаемое тело вызывает один и тот же метод `setBoolPref` дважды — stateful-сервис, вызываемый повторимо; ключи — наблюдаемые литералы, порядок пинится: expanded первым, single-toolbar `false` вторым). Не-bool домен префа (`getBoolPref` без default может throw) — unknown на этой позиции (recorded; theme_modifier Q0805 precedent). Наблюдаемый потребитель: `zen-sets.js:118` (`cmd_zenToggleSidebar: () => gZenVerticalTabsManager.toggleExpand()`). Queue note: `no_op_risk=medium`/`complexity=complex` — FFI-зависимость, снятая инжектом. File: `src/zen/common/vertical_tabs_manager.rs:76`.

## Модуль: ZenCompactMode / sidebarIsOnRight (B015)
Clean-room кэшированный геттер `sidebarIsOnRight` (`src/zen/compact-mode/ZenCompactMode.mjs:192-200`, Q0813) — файл `src/zen/compact_mode/sidebar.rs` (семейство compact-mode singleton). Оригинал: cache hit (`typeof this._sidebarIsOnRight !== "undefined"`) → возврат кэша; miss → `this._sidebarIsOnRight = Services.prefs.getBoolPref("zen.tabs.vertical.right-side")` → возврат. Член receiver-а `_sidebarIsOnRight` — кэш; присваивание `:196` делает запись наблюдаемой → карриер = инжектированный `&mut Option<bool>` (`undefined` сворачивается в `None` — B014 fold precedent). Наблюдаемые сайты присваивания: `:196` (этот геттер) и `:597` (`_updateSidebarIsOnRight`, Q0832) — оба присваивают только результат `getBoolPref`; `null` в кэше (`typeof null === "object"` — был бы hit) недостижим через наблюдаемые producer-ы (recorded, not dropped). `Services` — bare global; чтение префа инжектится `FnOnce`-таргетом, никогда не fabricated. Наблюдаемые потребители (truthiness): `:477`, `:479`, `:515`, `:523`, `:619` (все in-file). Queue note: `no_op_risk=medium` — обе стороны различимы (hit без чтения, miss с чтением+кэшированием). File: `src/zen/compact_mode/sidebar.rs:74`.

## Модуль: ZenSessionManager / sidebar object getters (B015)
Clean-room два геттера sidebar-объекта (`src/zen/sessionstore/ZenSessionManager.sys.mjs:72-74` и `:471-473`, Q1444/Q1460) — класс `nsZenSidebarObject` (`:65-77`; приватный слот `#sidebar = {}` на `:66`); поле менеджера `#sidebarObject = new nsZenSidebarObject()` (`:96`). `get dataWithoutCloning() { return this.#sidebar; }` — as-is (сibling `get data()` `:68-70` клонирует через `Cu.cloneInto` — отдельная позиция Q1443; `set data` guard `typeof data !== "object"` `:76-77` — слот всегда объект, Q1445, отдельная позиция). `get #sidebarWithoutCloning()` — приватный `#`-геттер менеджера (очередь фиксирует позицию — свободная функция), делегирует object-геттеру над инжектированным карриером; receiver-цепочка manager → `#sidebarObject` пинит позицию (Q1460 vs Q1444 — разные имена, разные receiver-ы). Карриеры: `ZenSidebarObject` (наблюдаемый член `#sidebar`) + opaque `ZenSidebarState` (identity-тег модельный — recorded; shape session state не наблюдается через эти геттеры — recorded; initial `{}` не наблюдаем через геттеры — recorded). Единственный reader `dataWithoutCloning` в `src/` — `:472`. Legacy scaffold-структура в файле (pre-audit mock, поле `sidebar_without_cloning`) юнитами не читается (recorded). File: `src/zen/sessionstore/zen_session_manager.rs:85` и `:106`.

## Модуль: ZenFolder / group (B015)
Clean-room геттер `group` (`src/zen/folders/ZenFolder.mjs:103-108`, Q0891) — файл `src/zen/folders/zen_folder.rs` (семейство nsZenFolder/nsZenFolders). Оригинал: `if (gBrowser.isTabGroup(this.parentElement?.parentElement)) { return this.parentElement.parentElement; } return null;`. `gBrowser` — bare chrome global (0 import-строк в файле — grep evidence); его член `isTabGroup` — host-шва, инжектированная `FnOnce`-предикатом. Наблюдаемый домен члена (patch-сторона): static `Tabbrowser.isTabGroup` (`Tabbrowser-sys-mjs.patch:1038-1042`): `!!(element?.tagName == "tab-group" || element?.tagName == "zen-folder")`; instance-форвардер (`:1052-1054`) делегирует static — `null`/`undefined` отвечают `false`, поэтому сворачивание `?.`-цепочки (`undefined`) и second-level `null` в одну `None`-сторону behaviorally safe на этой шве (inference, recorded). Второй `.parentElement` — прямой (без `?.`): латентный throw на `null` при truthy-предикате недостижим через наблюдаемый домен (recorded, not dropped). Два чтения цепочки отвечают одним значением (мутации между ними нет — inference, recorded). Карриер `FolderElement`: наблюдаемый член `parentElement` (рекурсивный Box — DOM-домен гомогенен) + identity-тег модельный (recorded). Потребители: `ZenFolders.mjs:109` (`target.group`), `:111` (`target.parentElement.group`), `:354` (`group.group`), `:405-407` (`tab?.group`, `group?.group`). File: `src/zen/folders/zen_folder.rs:200`.

## Модуль: ZenCompactMode / _updateSidebarIsOnRight (B016)
Clean-room observer-колбэк `updateSidebarIsOnRight` (`src/zen/compact-mode/ZenCompactMode.mjs:596-600`, Q0832) — файл `src/zen/compact_mode/sidebar.rs` (семейство compact-mode singleton; Q0813/Q0814 siblings). Оригинал: `this._sidebarIsOnRight = Services.prefs.getBoolPref("zen.tabs.vertical.right-side");` — unconditional read+write того же cache-члена и того же pref-ключа, что и геттер `sidebarIsOnRight` (Q0813). Наблюдаемая регистрация: `:96-99` (`init()` — `Services.prefs.addObserver("zen.tabs.vertical.right-side", this._updateSidebarIsOnRight.bind(this))`) — every pref notification перечитывает и перезаписывает кэш (без short-circuit, в отличие от hit-стороны геттера). `Services` — bare global; чтение инжектируется `FnOnce`-таргетом; ключ — наблюдаемый литерал, пинится. Карриер — тот же `&mut Option<bool>` (`undefined`→None — B014/B015 precedent). Queue-флаги `no_op_risk=medium`/`complexity=complex` — FFI-зависимость, снятая инжектом (Q0705 precedent). File: `src/zen/compact_mode/sidebar.rs:117`.

## Модуль: ZenSessionManager / data getter + setter (B016)
Clean-room пара accessor'ов `nsZenSidebarObject` (`src/zen/sessionstore/ZenSessionManager.sys.mjs:68-70` геттер и `:76-81` сеттер, Q1443/Q1445) — файл `src/zen/sessionstore/zen_session_manager.rs` (семейство Q1444/Q1460). Геттер: `return Cu.cloneInto(this.#sidebar, {});` — `Cu` — bare chrome global (единственные импорты файла — `JSONFile`/`XPCOMUtils`; grep evidence); clone — host-шва, инжектируется `FnOnce(ZenSidebarState) -> ZenSidebarState` таргетом; литерал `{}` (второй аргумент `cloneInto` — свежая пустая цель) сворачивается в шву (recorded). Контраст clone-vs-as-is пинится против `dataWithoutCloning` (Q1444). Сеттер: guard `typeof data !== "object"` → `throw new Error("Sidebar data must be an object")` → запись слота. Домен входа — enum `SidebarDataValue` (`Object`/`NotObject`, owned — без generics/lifetimes); throw смоделирован как `Result::Err` с типизированной ошибкой `SidebarDataTypeError` (const-сообщение пинится); порядок observable: guard до записи — slot не тронут на fail-стороне. `null` проходит guard в оригинале (`typeof null === "object"`) но не достигает сеттера через наблюдаемые producer-ы (единственный caller `:476`; fed из `:293` (`|| {}` — falsy fold), `:439`, `:502`, `:757` — все object-shaped; inference, recorded). Fail-сторона достижима в принципе через file-домен (`:254` — `JSONFile.data` host-read). Имя юнита — отклонение от canonical name: обе позиции делят canonical `data`; геттер его взял, сеттер — `set_data` (Q1445 покрыт canonical-name-match на `data`; тело сеттера — `set_data`, recorded). `:626` (`this.#file.data = sidebar`) — другой класс (`#file` = `JSONFile`, `:108`) — не эта позиция. File: `src/zen/sessionstore/zen_session_manager.rs:126` и `:197`.

## Модуль: ZenFolder / icon (B016)
Clean-room геттер `icon` (`src/zen/folders/ZenFolder.mjs:94-96`, Q0890) — файл `src/zen/folders/zen_folder.rs` (семейство nsZenFolder). Оригинал: `return this.querySelector(".tab-group-folder-icon");` — `querySelector` host-шва (метод элемента): инжектируется `FnOnce(&FolderElement, &str) -> Option<FolderIcon>` таргетом с явным receiver'ом (receiver-selection пинится — folder, не произвольный элемент); селектор — наблюдаемый литерал-константа, пинится в юните. `null` на miss → `None`; null-сторона наблюдается потребителями (`ZenFolders.mjs:649`/`:1290` — `?.`-гарды). Карриер `FolderIcon` — opaque identity-тег (shape host-side: потребители используют DOM-методы — `:649`/`:1188`/`:1202`/`:1290`, `ZenFolder.mjs:77`/`:221`; recorded). Queue-флаги `no_op_risk=medium` — observable-контент: receiver-selection + селектор. File: `src/zen/folders/zen_folder.rs:259`.

## Модуль: ZenFolder / childActiveGroups (B016)
Clean-room геттер `childActiveGroups` (`src/zen/folders/ZenFolder.mjs:129-136`, Q0894) — файл `src/zen/folders/zen_folder.rs`. Оригинал: ветка `this.tagName === "zen-workspace-collapsible-pins"` → `Array.from(this.parentElement.querySelectorAll("zen-folder[has-active]"))`, иначе → `Array.from(this.querySelectorAll("zen-folder[has-active]"))`. Карриер `FolderElement` расширен наблюдаемым членом `tag_name` (`tagName`; тот же член и литерал наблюдаются в patch-стороне — `tabgroup-mjs.patch:108`, `ZenWindowSync.sys.mjs:1682`, `Tabbrowser-sys-mjs.patch:1038`). Селектор `"zen-folder[has-active]"` — наблюдаемый литерал, пинится в обеих ветках. Единая query-шва `FnOnce(Option<&FolderElement>, &str) -> Vec<FolderElement>` принимает receiver-expression value (`Option<&FolderElement>`) — fold-прецедент юнита `group`; `Array.from` (NodeList→Array) сворачивается в шву (host отвечает массивом — recorded). Detached-parent: оригинальный прямой `.parentElement` dereference throw-ится на `null` под branch-тегом; наблюдаемый producer не detached-ит collapsible-pins (`ZenSpace.mjs:302-304` — `createXULElement` + `prepend` — parented при создании); юнит тотален, fold виден таргету (recorded, not dropped). Потребители: `ZenFolders.mjs:1850`, `:1967` (spread). File: `src/zen/folders/zen_folder.rs:297`.

## Модуль: ZenCompactMode / toggleSidebar (B018)
Clean-room `toggleSidebar` (`src/zen/compact-mode/ZenCompactMode.mjs:602-604`, Q0833) — файл `src/zen/compact_mode/sidebar.rs` (семейство compact-mode singleton; Q0813/Q0814/Q0832 siblings). Оригинал: `this.sidebar.toggleAttribute("zen-user-show");` — receiver-член `sidebar` есть геттер `get sidebar()` (`:202-204`, Q0814 — identity forwarder bare-глобала `gNavToolbox`), т.е. receiver юнита — инжектированный carrier `NavToolbox` (тот же carrier, что и позиции vertical-tabs manager; его doc фиксирует общий глобал). `toggleAttribute` без force-аргумента — истинный toggle присутствия атрибута; DOM-метод — host state, инжектируется `FnOnce(NavToolbox, &str)` таргетом (rebuildURLBarMenus Q0725 precedent). Литерал атрибута закреплён константой `ZEN_USER_SHOW_ATTR = "zen-user-show"` (наблюдается также `:188` — removeAttribute, `:1021` — hasAttribute; другие позиции; CSS — `sidebar.inc.css:160`). Потребитель: `zen-sets.js:42` (`cmd_zenCompactModeShowSidebar`). File: `src/zen/compact_mode/sidebar.rs:155`.

## Модуль: ZenDragAndDrop / _splitDropReady (B018)
Clean-room геттер `_splitDropReady` (`src/zen/drag-and-drop/ZenDragAndDrop.js:909-911`, Q0873) — новый файл `src/zen/drag_and_drop/zen_drag_and_drop.rs` (семейство класса ZenDragAndDrop; `window.ZenDragAndDrop = class extends window.TabDragAndDrop` — `:63`; базовый класс не вендорен под `src/` — host tabbrowser, unknown, recorded). Оригинал: `return !!this.#dragOverSplit.canDrop;` — приватное поле `#dragOverSplit = {}` (`:74`); наблюдаемые члены: `canDrop` (read `:910`, присвоение `true` на `:1023` и `null` на `:1040`), `data`/`timer`/`fakeTab` (`:979-1011` — другие позиции). Карриер `DragOverSplit` держит единственный член `can_drop: bool` — проекция `!!` (`undefined`/`null`→false, `true`→true; B014 fold precedent; остальные члены не фабриковались). Потребители: `ZenLibraryDragAndDrop.mjs:262` (truthiness guard) и in-file прямые чтения члена (`:1033`/`:1162`/`:1289`/`:1353` — не геттер, recorded). File: `src/zen/drag_and_drop/zen_drag_and_drop.rs:52`.

## Модуль: ZenDragAndDrop / _placeOf (B018)
Clean-room `_placeOf` (`src/zen/drag-and-drop/ZenDragAndDrop.js:1192-1194`, Q0879) — файл `src/zen/drag_and_drop/zen_drag_and_drop.rs`. Оригинал: `` return `${element.screenX},${element.screenY}`; `` — шаблон интерполирует два члена через запятую. Потребители: `:1163-1167` строит `Map<Element, string>` мест из `this.#draggedElements(event)`, `:1232` сравнивает place-строку с записью map (string equality — без парсинга/арифметики). Карриер `DraggedElement` — наблюдаемые члены `screen_x`/`screen_y: i32` (DOM `long` — inference from DOM type; recorded); остальные члены элемента не фабриковались. Rust i32 Display совпадает с JS stringification целого в наблюдаемом домене (знак, без разделителей/экспоненты — пинится типом). File: `src/zen/drag_and_drop/zen_drag_and_drop.rs:91`.

## Модуль: ZenDragAndDrop / _moveTogetherSelectedTabs (B018)
Clean-room `_moveTogetherSelectedTabs` (`src/zen/drag-and-drop/ZenDragAndDrop.js:1597-1599`, Q0887) — файл `src/zen/drag_and_drop/zen_drag_and_drop.rs`. Оригинал: override с пустым телом внутри `class extends window.TabDragAndDrop` (`:63`) с комментарием "Override the default behavior of only moving together selected tabs." — дефолтное поведение базы (move together selected tabs) намеренно подавлено. Определение базы не вендорено под `src/` (host tabbrowser — unknown, recorded; patch-сторона показывает смежный item-член `_moveTogetherSelectedTabsData` — `drag-and-drop-js.patch:261-280`). Disposition-enum `ZenDragAndDropMoveTogetherDisposition::Suppressed` (прецеденты `changeItemID`/`trackRemainingChanges` — `SyncStoreOpDisposition::Ignored`/`SyncTrackerOpDisposition::NoBehavior`); queue-флаг `no_op_risk`: пустое тело И есть поведение — подавление пинится disposition'ом, не вызовом. File: `src/zen/drag_and_drop/zen_drag_and_drop.rs:122`.

## Модуль: ZenFolder / unloadAllTabs (B018)
Clean-room `unloadAllTabs` (`src/zen/folders/ZenFolder.mjs:261-263`, Q0906) — файл `src/zen/folders/zen_folder.rs` (семейство nsZenFolder). Оригинал: `this.#unloadAllActiveTabs(event, /* noClose */ true);` — делегация приватному методу (`:265` — `async`, своя позиция Q0907; un-awaited fire-and-forget shape — recorded, onStateChange Q0785 precedent). Второй аргумент — параметр `noClose` метода; inline-комментарий call site `/* noClose */ true` пинит смысл аргумента (дефолт метода `noClose = false` — территория Q0907). Делегация инжектируется `FnOnce(ZenFolderHandle, FolderEvent, bool)` таргетом с явным receiver'ом (прецеденты icon/childActiveGroups). Карриер `FolderEvent` — opaque-маркер с identity-тегом (member set не наблюдается на этой позиции — не фабриковался; CommandsModeEvent + NavToolbox/ZenFolderHandle precedent). Потребители: `:282` (on_click — reset-button branch) и `ZenFolders.mjs:176` (context-menu case `context_zenFolderUnloadAll`). File: `src/zen/folders/zen_folder.rs:345`.

## Модуль: ZenFolders / collapsedMarginOffset (B019)
Clean-room геттер `collapsedMarginOffset` (`src/zen/folders/ZenFolders.mjs:1820-1822`, Q0955) — файл `src/zen/folders/zen_folder.rs` (семейство nsZenFolders — конвенция файла: сюда же Q0952/Q0953/Q0966-семья). Оригинал: `get collapsedMarginOffset() { return 4; }` — константный геттер: член receiver не читает, аргументов нет, host state нет; literal `4` — точный малый integer, пинится `i32` (наблюдаемый домен потребителей — integer px-арифметика: `:566`/`:1847`/`:1986`/`:2049` `-(height + offset)` px-шаблоны, `:1798` `offset * (selectedTabs.length === 0 ? 1 : 0)`, `:1839`/`:1998` margin-арифметика — типы членов host-side, recorded). Швы и карриера нет. File: `src/zen/folders/zen_folder.rs:367`.

## Модуль: ZenFolders / collapseAllFolders (B019)
Clean-room `collapseAllFolders` (`src/zen/folders/ZenFolders.mjs:2396-2398`, Q0967) — файл `src/zen/folders/zen_folder.rs`. Оригинал: `async collapseAllFolders() { await this.#setAllFoldersCollapsed(true); }` (doc-comment `:2394-2395` "Collapses every folder of the active space.") — делегация приватному `#setAllFoldersCollapsed` (`:2407` — `async`, своя позиция Q0969; цель читает `this.activeSpaceFolders` — Q0966 — и awaits per-folder `#animationFinished`; тело цели host state на этой шве). Вызов awaited — юнит моделирует синхронную delegation-шву, async-завершение host-side (recorded, unloadAllTabs Q0906 precedent). Аргумент закреплён `true` (collapse); pair-sibling `expandAllFolders` (Q0968) закрепляет `false`. Делегация инжектируется `FnOnce(&ZenFoldersManager, bool)` с явным receiver'ом (прецеденты unloadAllTabs/icon; юнит членов manager не читает). Потребители: `ZenUBGlobalActions.sys.mjs:80` (urlbar global action), `tests/folders/browser_folder_collapse_all.js:59`. File: `src/zen/folders/zen_folder.rs:395`.

## Модуль: ZenFolders / expandAllFolders (B019)
Clean-room `expandAllFolders` (`src/zen/folders/ZenFolders.mjs:2403-2405`, Q0968) — файл `src/zen/folders/zen_folder.rs`. Оригинал: `async expandAllFolders() { await this.#setAllFoldersCollapsed(false); }` (doc-comment `:2401-2402` "Expands every folder of the active space.") — та же делегация `#setAllFoldersCollapsed` (Q0969) с закреплённым `false` (expand). Та же шва `FnOnce(&ZenFoldersManager, bool)`; awaited-завершение host-side (recorded). Потребители: `ZenUBGlobalActions.sys.mjs:90`, `tests/folders/browser_folder_collapse_all.js:80`. File: `src/zen/folders/zen_folder.rs:420`.

## Модуль: ZenGlanceManager / getFocusedTab (B019)
Clean-room `getFocusedTab` (`src/zen/glance/ZenGlanceManager.mjs:2010-2012`, Q1006) — файл `src/zen/glance/manager_accessors.rs` (семейство Q0972/Q0975-Q0978). Оригинал: `getFocusedTab(aDir) { return aDir < 0 ? this.#currentParentTab : this.#currentTab; }` — тернарный выбор между ответами двух приватных `#`-геттеров (Q0977/Q0978 — один и тот же map-lookup `#glances`, проекция в `parentTab` vs `tab`). Оба геттера — чистые проекции инжектиченного entry-карриера (host state, преcomputed при инжекции — семейная модель), юнит моделирует только выбор: без recomputation lookup; применяется только проекция выбранной ветки (геттеры side-effect-free reads — lazy-vs-eager fold observationally exact, recorded). `aDir` — JS number (JSDoc `:2007`: "-1 for parent, 1 for current"; call site `tabbox-js.patch:73` форвардит направление `advanceSelectedTab`) — `f64` точный fold JS number, `a_dir < 0.0` совпадает с оригинальным `<` на всём домене (`±0.0` → false → current; `NaN` → false → current — точны, без fold). Члены entry — distinct node-хандлы; другие члены не читаются. Потребитель: `tabbox-js.patch:73` (`startTab = gZenGlanceManager.getFocusedTab(aDir) || this.selectedItem;` — `||`-fallback consumer-side). File: `src/zen/glance/manager_accessors.rs:206`.

## Модуль: ZenGlanceManager / getTabOrGlanceChild (B019)
Clean-room `getTabOrGlanceChild` (`src/zen/glance/ZenGlanceManager.mjs:2084-2086`, Q1009) — файл `src/zen/glance/manager_accessors.rs`. Оригинал: `getTabOrGlanceChild(tab) { return tab?.glanceTab || tab; }` — `?.`-гард short-circuit'ит на nullish `tab` (чтения члена нет, ответ остаётся nullish), иначе читается член `glanceTab`, и `||` откатывается к `tab` при falsy-ответе члена. Член — patched `Tab`-геттер (`tab-mjs.patch:173-175`: `get glanceTab() { return this.querySelector("tab[zen-glance-tab]"); }` — домен ответа `querySelector`: `Element | null`), поэтому `None` сворачивает ровно falsy-сторону (`null`/`undefined`); элемент всегда truthy — fold точен, без over-folding (recorded). Чтение члена — host-вычисление над tab-receiver: инжектируется `FnOnce`-таргетом с явным receiver'ом (прецедент icon Q0890); firing только при non-nullish `tab` (short-circuit наблюдаем). JSDoc `:2081`: "@returns {Tab} The tab or its child". Потребитель: `tabbox-js.patch:51` (`val = window.gZenGlanceManager?.getTabOrGlanceChild(val) || val;` — второй `||` consumer-side). File: `src/zen/glance/manager_accessors.rs:234`.

## Модуль: ZenKeyboardShortcuts / bindingFromAttributes (B020)
Clean-room `bindingFromAttributes` (`src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:220-222`, Q1015) — новый файл `src/zen/kbs/shortcuts.rs` (семейство nsZenKeyboardShortcuts; legacy-scaffolds `lib.rs`/`add_keys.rs` не тронуты). Оригинал: `function bindingFromAttributes(modifiers, key, keycode) { return bindingFrom(modifiers ? modifiers.split(",") : [], key, keycode); }` — модульная функция: truthiness-фолд атрибута `modifiers` (потребитель `defaultBindingOf:260` — `keyEl.getAttribute("modifiers")`, `string | null`) в список имён (`null`/`""` → `[]`; ветка `"".split(",")` = `[""]` недостижима), затем форвард трёх аргументов цели `bindingFrom` (Q1013 — своя позиция, не реализована; falsy-фолд `key`/`keycode` в форму биндинга — цель, host side). Цель инжектируется `FnOnce`-швой; результат цели возвращается as-is. `split(",")` ≡ Rust `split(',')` (пустые поля на краях и между запятыми). Карриер `CustomKeysBinding` — наблюдаемая форма биндинга (`{modifiers, key, keycode}`, поле присутствует только когда задано — `:199-212`). File: `src/zen/kbs/shortcuts.rs:53`.

## Модуль: ZenKeyboardShortcuts / legacyFilePath (B020)
Clean-room `get legacyFilePath()` (`src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:268-270`, Q1018) — файл `src/zen/kbs/shortcuts.rs`. Оригинал: `get legacyFilePath() { return PathUtils.join(PathUtils.profileDir, LEGACY_FILE); }` — геттер не читает членов `this`: `PathUtils` (XPCOM-модуль) — host state, инжектируется парой (каталог профиля — аргумент `&str`, join — шва `FnOnce`); юнит пинит порядок аргументов (каталог первым, `LEGACY_FILE = "zen-keyboard-shortcuts.json"` — `:34` — вторым) и возвращает результат join as-is. Потребитель: `#migrateLegacyShortcuts:557` (`IOUtils.readJSON(path)` — host side). Без receiver, без DOM. File: `src/zen/kbs/shortcuts.rs:79`.

## Модуль: ZenKeyboardShortcuts / getDefaultConflict (B020)
Clean-room `getDefaultConflict(id)` (`src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:361-363`, Q1024) — файл `src/zen/kbs/shortcuts.rs`. Оригинал: `getDefaultConflict(id) { return CONFLICT_DEFAULT_BY_ID.get(id) ?? CONFLICT_ASK; }` — карта `CONFLICT_DEFAULT_BY_ID` (`:48-101`: ids под `CONFLICT_ZEN`/`CONFLICT_WEBSITE`, flattened в id→value) — модульные данные — host state за швой `conflict_of` (промах `Map.get` → `None`); `??`-дефолт пинится `CONFLICT_ASK = "ask"` (`:45`, экспорт). Фильтрации по `CONFLICT_VALUES` внутри юнита нет (она в `getConflict:350-355` — host side, своя позиция). Потребители: `getConflict:354`, `setConflict:371`. JSDoc: `@param {string} id`. File: `src/zen/kbs/shortcuts.rs:97`.

## Модуль: ZenLibrary / libraryProgress (B020)
Clean-room `static get libraryProgress()` (`src/zen/library/ZenLibrary.mjs:191-193`, Q1040) — файл `src/zen/library/zen_library.rs` (семейство ZenLibrary — конвенция файла: `active_section`/`active_tab`). Оригинал: `static get libraryProgress() { return this.getInstance()?.openProgress; }` — `getInstance()` (static, `:52-55`: `this.instance ??= document.querySelector("zen-library")`) фолдится host-side в аргумент `Option<&ZenLibrary>`; `?.`-short-circuit наблюдаем (шва fires только при `Some`). Геттер `openProgress` (Q1048 — своя позиция, `:233-235`) читает `#progress` (number, инициализация `0` — `:70`); `f64` — точный fold JS number. Потребители: тесты `browser_library_*` (`Library.libraryProgress === 1`/`=== 0`). File: `src/zen/library/zen_library.rs:89`.

## Модуль: ZenLibrary / libraryOnRight (B020)
Clean-room `static get libraryOnRight()` (`src/zen/library/ZenLibrary.mjs:195-197`, Q1041) — файл `src/zen/library/zen_library.rs`. Оригинал: `static get libraryOnRight() { return this.getInstance()?.#libraryOnRight; }` — приватный геттер `#libraryOnRight` (Q1051 — своя позиция, `:304-306`) читает host state `gZenVerticalTabsManager._prefsRightSide` (lazy pref `zen.tabs.vertical.right-side`, дефолт `false` — `ZenVerticalTabsManager.mjs:264-270`) — за швой `on_right_of`. Одно каноническое имя покрывает две позиции очереди (Q1041 static-геттер — модель реализован; Q1051 приватный геттер — name-matched, equivalence unverified). `?.`-short-circuit наблюдаем. Instance-потребители `:247`/`:254`/`:273` читают приватный геттер напрямую. File: `src/zen/library/zen_library.rs:111`.

## Модуль: ZenLibrary / activeSection (B021)
Clean-room `get activeSection()` (`src/zen/library/ZenLibrary.mjs:229-231`, Q1047) — файл `src/zen/library/zen_library.rs`. Оригинал: `get activeSection() { return this.zenLibrarySections[this.activeTab]; }` — обычный lookup по ключу; промах ключа фолдится `undefined` → `None` (конструктор пинит ключ на `:117`, но геттер не предполагает этого). Ноль потребителей в `src/` (записано — engine-side или дремлющий). Де-генеризация scaffold-юнита: `active_section<'a, T>` был невидим для `RS_FUNC_RE` (generic-blindness — обход B004/B007) → canonical-name-miss (TODO.md:191 уже `[DONE]` со времён scaffold, Q1047 — `[NOT STARTED]`); новая сигнатура `active_section(&ZenLibrary) -> Option<&dyn ZenLibrarySection>` негенерична. File: `src/zen/library/zen_library.rs:104`.

## Модуль: ZenLibrary / openProgress (B021)
Clean-room `get openProgress()` (`src/zen/library/ZenLibrary.mjs:233-235`, Q1048) — файл `src/zen/library/zen_library.rs`. Оригинал: `get openProgress() { return this.#progress; }` — чтение приватного поля; `#progress` — number, инициализация `0` (`:70`) — карриер-поле `progress`. Сеттер (Q1049, `:237`, size 62, medium — логика steal window buttons) делит каноническое имя `open_progress`: name-matched, equivalence unverified (правило multi-position, прецедент Q1051). Потребители: `:188` (`> 0.001`), `:192` (`libraryProgress`), `:552`/`:600`/`:605`/`:614`/`:664`/`:749` (семейство `animateProgress`). File: `src/zen/library/zen_library.rs:170`.

## Модуль: ZenLibrary / hasAdoptedButtons (B021)
Clean-room `get #hasAdoptedButtons()` (`src/zen/library/ZenLibrary.mjs:300-302`, Q1050) — файл `src/zen/library/zen_library.rs`. Оригинал: `get #hasAdoptedButtons() { return this.#originalButtonsNextSibling !== null; }` — домен: `null` (init `:64`, reset `:450`) или объект (`:414`) — `undefined` не возникает → `!== null` ≡ `Option::is_some` точно. Карриер `AdoptedButtons {is_next, sibling, clone}` — наблюдаемая форма записи (`:414-418`), opaque node handles (seam-конвенция); члены не читаются юнитом. Потребители: `:408`/`:438` — guard'ы adopt/restore (их позиции отсутствуют в очереди — quirk blanking hash-строк, FINDINGS B021 notes). File: `src/zen/library/zen_library.rs:183`.

## Модуль: ZenLibrary / createRenderRoot (B021)
Clean-room `createRenderRoot()` (`src/zen/library/ZenLibrary.mjs:845-847`, Q1067) — файл `src/zen/library/zen_library.rs`. Оригинал: `createRenderRoot() { return this; }` — render root MozLitElement = сам хост-элемент (light DOM, без shadow root; класс наследует `MozLitElement`, `:50`). Identity — весь наблюдаемый: возвращается тот же объект, никогда копия. Потребитель: внешний render pipeline LitElement/MozLitElement (в `src/` вызовов нет — `render()` зовёт хост-side). Multi-position: Q1067 (модель реализован), Q1195 (`ZenLibrarySearchSection.mjs:47`) и Q1227 (`ZenLibrarySpacesSection.mjs:158`) — name-matched, тела наблюдаемо идентичны (`return this;`), equivalence unverified. File: `src/zen/library/zen_library.rs:197`.

## Модуль: ZenLibrary / animate (B021)
Clean-room граница вызова `gZenUIManager.motion.animate` (`src/zen/library/ZenLibrary.mjs:604-622`, Q1058 — внутри `static animateProgress`, Q1056) — файл `src/zen/library/zen_library.rs`. Оригинал: `lib.#springControls = gZenUIManager.motion.animate(lib.openProgress, target, {type: "spring", stiffness: 720, damping: 47, mass: 1.2, onUpdate, onComplete})` — три аргумента; результат as-is в `#springControls` (init `null` — `:60`; `.stop()` — `:569`/`:687`/`:935`; falsy-check `:554`/`:800`). `motion` — лениво импортированная vendored minified-библиотека (`ZenUIManager.mjs:111-114`, `chrome://browser/content/zen-vendor/motion.min.mjs`) — вне audited `src/` → сервис за швой `run`, юнит форвардит аргументы и результат as-is. Карриеры: `SpringConfig` (скалярные члены config-литерала; значения пинит будущий Q1056), `SpringControls` (opaque handle; `handle` — identity stand-in). Multi-position: Q2117 (`ZenWelcome.mjs:73-75` — вариативный форвардер к тому же сервису) — name-matched, equivalence unverified. File: `src/zen/library/zen_library.rs:214`.

## Модуль: ZenGlanceManager / lastLinkClickData (B022)
Clean-room `set lastLinkClickData(data)` / `get lastLinkClickData()` (`src/zen/glance/ZenGlanceManager.mjs:502-504`/`:511-513`, Q0984+Q0985 — одна каноническая пара) — файл `src/zen/glance/manager_accessors.rs` (семейство glance — конвенция файла: `currentBrowser`/`currentTab`). Оригинал: сеттер `this.#lastLinkClickData = data;` (чистый store), геттер `return this.#lastLinkClickData;` (чистый load). Поле init объектом `{ clientX: 0, clientY: 0, height: 0, width: 0 }` (`:34`) — единственный наблюдаемый сайт конструирования начальной формы; писатели: `ZenContentHandlerParent.sys.mjs:51` (`message.data` из IPC) и `ZenShareManager.mjs:677`; потребитель-спред `:576-581` (заполняет недостающие `height`/`width`). Модель: канонический юнит `last_link_click_data` (геттер, `:343`) + companion `set_last_link_click_data` (сеттер, `:324` — в оригинале отдельного имени нет, name-miss ожидаем). Карриер `LinkClickDataPayload`: `Initial` (пинит наблюдаемую нулевую форму) | `Injected(u64)` (opaque identity handle — injected payload; члены юнитом не читаются). Поле никогда nullish (init-объект + сеттер пишет payload). File: `src/zen/glance/manager_accessors.rs:343` (+`:324`).

## Модуль: ZenLibraryDragAndDrop / landingSupported (B022)
Clean-room `get #landingSupported()` (`src/zen/library/ZenLibraryDragAndDrop.mjs:206-208`, Q1081) — файл `src/zen/library/drag_and_drop.rs` (семейство drag-and-drop). Оригинал: `return AppConstants.platform === "macosx" && !gReduceMotion;` — приватный `#`-геттер (позиция очереди по аудиту; quirk `#`-blanking записан, FINDINGS B021 notes). Оба операнда — window-глобалы за швами-карриерами: `AppConstants.platform` (глобал-лист `zen.globals.mjs:60`; сравниваемое значение `"macosx"` — точное `===`; другие наблюдаемые значения домена включают `"win"` (`ZenKeyboardShortcuts.sys.mjs:178`)) и `gReduceMotion` (глобал-лист `zen.globals.mjs:301`; сайт определения — browser chrome, вне audited `src/`; все наблюдаемые использования в `src/` — boolean-чтения). `&&` short-circuit: не-macosx платформа не достигает motion-операнда. Потребитель: `#land` (`:215-218` — early-return guard). File: `src/zen/library/drag_and_drop.rs:124`.

## Модуль: ZenLibraryMediaPreview / isOpen (B022)
Clean-room `get isOpen()` (`src/zen/library/ZenLibraryMediaPreview.mjs:58-60`, Q1083) — файл `src/zen/library/media_preview.rs` (новый файл семейства media preview). Оригинал: `return !!this.#root?.isConnected;` — `?.`-guard short-circuit на nullish root (поле `null` init `:43`, присваивается построенным root `:155`, сбрасывается в `null` `:230`/`:246`), иначе чтение члена `isConnected` и `!!`-fold в boolean. Карриер `MediaPreviewRoot {is_connected}` — opaque DOM-node handle (node-handle precedent `GlanceNode`); член — read-only DOM boolean, `!!` точен на `{true, false}`. Потребители: `:188` (media-ready guard внутри `open`), `:223`, `:384`. File: `src/zen/library/media_preview.rs:48`.

## Модуль: ZenLibraryMediaPreview / item (B022)
Clean-room `get #item()` (`src/zen/library/ZenLibraryMediaPreview.mjs:62-64`, Q1084) — файл `src/zen/library/media_preview.rs`. Оригинал: `return this.#items[this.#index] ?? null;` — индексное чтение injected-списка по injected-индексу, промах коалесцируется в `null`. Наблюдаемый домен индекса — integer: init `-1` (`:49`), `open` guard'ит `index < 0` (`:175-177`) и присваивает (`:181-182`), step-path держит `0 <= index < length` (`:358-362`); negative/beyond-end позиции дают `undefined` → `None` (различия null-vs-undefined нет — записано). Реализация `usize::try_from(index).ok().and_then(|idx| items.get(idx))` — bounds-checked, без паники; нецелый индекс не наблюдаем. Карриер `MediaPreviewItem {identity}` — opaque identity handle; члены не читаются юнитом. Потребители: `:139`, `:363`, `:406`, `:482`/`:493`/`:499` (default args), `:520`. File: `src/zen/library/media_preview.rs:82`.

## Модуль: ZenLibraryUtils / isLibraryCopy (B023)
Clean-room `isLibraryCopy(target)` (`src/zen/library/ZenLibraryUtils.sys.mjs:74-76`, Q1097) — файл `src/zen/library/zen_library_utils.rs` (дом семейства модуля ZenLibraryUtils). Оригинал: `return !!target?.hasAttribute?.(LIBRARY_COPY_ATTRIBUTE);` — два `?.`-хопа. Константа `LIBRARY_COPY_ATTRIBUTE = "zen-library-copy"` (`:63`); наблюдаемый писатель `copy.setAttribute(lazy.LIBRARY_COPY_ATTRIBUTE, "true")` (`ZenLibrarySpacesSection.mjs:532`); потребители передают `event.target` (`ZenWindowSync.sys.mjs:401`, `ZenLibrarySpacesSection.mjs:98`). Модель: `is_library_copy(target: Option<LibraryCopyTarget>) -> bool` — карриер `LibraryCopyTarget {has_attribute: Option<fn(&str) -> bool>}` — injected method handle; `None` моделирует оба `?.`-хопа (nullish target и nullish member; различия null-vs-undefined нет — записано). `!!` точен на `{true, false}` — DOM-контракт `hasAttribute`; truthy-нечлены не наблюдаемы на этих позициях (записано). Константа запинена в модуле (`LIBRARY_COPY_ATTRIBUTE`). No DOM, no FFI. File: `src/zen/library/zen_library_utils.rs:32`.

## Модуль: ZenLibraryUtils / downloadString (B023)
Clean-room `downloadString(id, args)` (`src/zen/library/ZenLibraryUtils.sys.mjs:209-211`, Q1104) — файл `src/zen/library/zen_library_utils.rs`. Оригинал: `return lazy.l10n.formatValueSync(id, args);` — чистая делегация к lazy-привязке l10n (`new Localization(["browser/zen-library.ftl", "browser/downloads.ftl"], true)`, `:19-23`). Наблюдаемые сайты вызова: `blockedText` `:192-198` (четыре id), `joinDownloadStatus` `:223` (args `{ start, end }` — единственный args-сайт), `ZenLibraryDownloadsSection.mjs:368`/`:372`/`:378`/`:383`/`:388`, `ZenLibraryWidget.sys.mjs:613-645`, `ZenLittleWindowChrome.mjs:250`/`:252`; большинство вызовов args опускают. Модель: `download_string(format_value_sync: &dyn Fn(&str, Option<DownloadStringArgs>) -> String, id: &str, args: Option<DownloadStringArgs>) -> String` — delegation unit с injected target (l10n-привязка приходит параметром); `DownloadStringArgs(u64)` — opaque pass-through (члены юнитом не читаются; конструкция `{start, end}` — отдельная позиция очереди `joinDownloadStatus`); `None` фолдит опущенный args. Throw-поведение `formatValueSync` — host-side; ни один наблюдаемый вызов не ловит (записано). No DOM, no FFI. File: `src/zen/library/zen_library_utils.rs:57`.

## Модуль: ZenLibraryUtils / isBlocked (B023)
Clean-room `isBlocked(download)` (`src/zen/library/ZenLibraryUtils.sys.mjs:231-233`, Q1106) — файл `src/zen/library/zen_library_utils.rs`. Оригинал: `return !!download.error?.becauseBlockedByReputationCheck;` — `?.`-хоп на `error`, затем `!!`-фолд члена. Потребители: `ZenLibraryDownloadsSection.mjs:430`/`:495`/`:514`, `ZenLibraryWidget.sys.mjs:357`, внутренний guard `:243` (`!isBlocked(download)` — семья retry-проверок). Сам `download` на наблюдаемых позициях никогда nullish (все сайты передают объект — записано). Модель: `is_blocked(download: BlockedDownload) -> bool` — карриеры `BlockedDownload {error: Option<BlockedDownloadError>}` и `BlockedDownloadError {because_blocked_by_reputation_check: bool}`; undefined-член фолдится в falsy-сторону (записано). `!!` точен на `{true, false}`. No DOM, no FFI. File: `src/zen/library/zen_library_utils.rs:93`.

## Модуль: ZenLibraryDownloadStack / window (B023)
Clean-room `get #window()` (`src/zen/library/ZenLibraryWidget.sys.mjs:123-125`, Q1115) — файл `src/zen/library/widget.rs` (новый файл семейства ZenLibraryWidget). Оригинал: `return this.#button.documentGlobal;` — чистый member load; приватный `#`-геттер (позиция очереди сохраняется apesar `#`-blanking quirk — FINDINGS B021 notes). `#button` присваивается в конструкторе (`:75`); геттер никогда не nullish. Потребители: `:92`, `:95`, `:100`, `:117`, `:119`, `:132`, `:138`, `:144`, `:159-160`, `:242`. Мульти-позиция: в очереди ЧЕТЫРЕ строки `window` — Q0792 (`ZenUIComponent.sys.mjs:48` — pure load поля `#window`), Q1115 (этот юнит — реализован явно), Q1283 (`ZenLiveFoldersManager.sys.mjs:47` — `lazy.ZenWindowSync.firstSyncedWindow`), Q1521 (`ZenSettings.sys.mjs:25` — цикл по `Services.wm.getEnumerator`, первый не-closed или null); все четыре DONE через canonical-name-match — equivalенс Q0792/Q1283/Q1521 не верифицирован (записано; тела различны). Модель: `window(button: LibraryButton) -> LibraryWindow` — карриеры `LibraryButton {document_global: LibraryWindow}` и `LibraryWindow(u64)` — opaque identity handle window-глобала (XUL `documentGlobal`). No DOM, no FFI. File: `src/zen/library/widget.rs:33`.

## Модуль: ZenLibraryDownloadStack / footButtons (B023)
Clean-room `get #footButtons()` (`src/zen/library/ZenLibraryWidget.sys.mjs:127-129`, Q1116) — файл `src/zen/library/widget.rs`. Оригинал: `return this.#list.parentElement;` — чистый member load. `#list` строится при `:86` через `#buildList` (`:241-249` — вставляет list box в контейнер `#zen-sidebar-foot-buttons`); parent non-null по конструкции; потребители дереференсят напрямую (`:170`, `:177`, `:183`, `:187` — зонд `zen-library-stack-open` и итерация хостов). Detached-list null на этих позициях не наблюдаем (записано). Модель: `foot_buttons(list: LibraryList) -> FootButtons` — карриеры `LibraryList {parent_element: FootButtons}` и `FootButtons(u64)` — opaque identity handle элемента. No DOM, no FFI. File: `src/zen/library/widget.rs:59`.

## Модуль: ZenLibraryDownloadStack / onDownloadBatchStarting (B024)
Clean-room `onDownloadBatchStarting()` (`src/zen/library/ZenLibraryWidget.sys.mjs:484-486`, Q1121) — файл `src/zen/library/widget.rs` (дом семейства ZenLibraryWidget). Оригинал: `this.#inBatch = true;` — единственная запись члена `#inBatch` этим юнитом; поле инициализируется `false` (`:65`), читается gate'ом `#update` (`:526` — `if (this.#inBatch) return;`), пишется батч-хендлерами `:485`/`:489` (batch-ended — Q1122, отдельная позиция). Модель: `on_download_batch_starting(state: DownloadBatchState) -> DownloadBatchState` — out-of-place transition по карриеру `DownloadBatchState {in_batch: bool}` (единственный наблюдаемый член юнита; прочее приватное состояние стека — host-side). Секционная семья несёт вербатим-идентичное тело (Q1150, `ZenLibraryDownloadsSection.mjs:146-148`) — name-matched, equivalence там держится дословно. No DOM, no FFI. File: `src/zen/library/widget.rs:85`.

## Модуль: ZenLibraryDownloadStack / onDownloadChanged (B024)
Clean-room `onDownloadChanged()` (`src/zen/library/ZenLibraryWidget.sys.mjs:510-512`, Q1124) — файл `src/zen/library/widget.rs`. Оригинал: `this.#update();` — чистая делегация к приватному gate'у `#update` (`:522-530`: guard `#inBatch` на `:526`, затем `#updateList`/`#updateBadge`/`#updateBadgeShowing`/`#applyDownloadState`) — тело gate'а отдельная позиция; сам хендлер guard'ов не несёт. Модель: `on_download_changed(update: &dyn Fn())` — delegation unit с injected zero-arg target (precedent `download_string`); zero-arg-сигнатура зеркалирует сигнатуру `#update` (`:522`); side-gate внутри таргета (`:526`) — capture закрытия, не забота юнита. Секционная строка (Q1153, `:166-168`) делегирует в `#scheduleUpdate` — другой target, name-matched, equivalence unverified (записано). No DOM, no FFI. File: `src/zen/library/widget.rs:102`.

## Модуль: ZenLibraryWidget / onCreated (B024)
Clean-room `onCreated(node)` (`src/zen/library/ZenLibraryWidget.sys.mjs:783-785`, Q1128) — файл `src/zen/library/widget.rs`. Оригинал: `stacks.set(node.ownerDocument, new ZenLibraryDownloadStack(node));` — регистрация в модульном WeakMap `stacks` (`:776`). Другие пользователи `stacks`: `:108` (get — window-привязка), `:788-789` (`onDestroyed`, Q1129), `:793`/`:797` (dispatch'и этого батча). Модель: `on_created(set: &dyn Fn(u64, DownloadStack), node: LibraryWidgetNode)` — injected `set`-таргет реестра; `DownloadStack(pub u64)` — opaque identity handle построенного стека (члены — host state, конструктор host-side); handle несёт identity ноды — inference ( relation ноды и стека; записано); карриер `LibraryWidgetNode {owner_document: u64, identity: u64}` — наблюдаемый load `node.ownerDocument` (ключ) + identity. No DOM, no FFI. File: `src/zen/library/widget.rs:129`.

## Модуль: ZenLibraryWidget / attachLibrary (B024)
Clean-room `attachLibrary(library)` (`src/zen/library/ZenLibraryWidget.sys.mjs:792-794`, Q1130 — module-side, явная строка sorted head) — файл `src/zen/library/widget.rs`. Оригинал: `stacks.get(library.ownerDocument)?.attachLibrary(library);` — null-guarded (`?.`) registry dispatch к class-методу стека (`:542-544` — `this.#library = library; this.#applyDownloadState();`). Мульти-позиция: то же canonical-имя несут Q1126 (class-side, `:542` — тело иначе: запись поля `#library` + применение state) и Q1130 (module-side — этот юнит, реализован явно); Q1126 переведён в DONE через canonical-name-match, equivalence unverified (записано). `#library` инициализируется `null` (`:61`), reader — guard `:554` внутри `#applyDownloadState`. Модель: `attach_library(get: &dyn Fn(u64) -> Option<DownloadStack>, dispatch: &dyn Fn(DownloadStack, LibraryElement), library: LibraryElement)` — два injected-таргета; промах (`None`) не диспатчит ничего — `?.`-хоп фолдит в `if let`-miss; карриер `LibraryElement {owner_document: u64, identity: u64}` — ключ + pass-through аргумент. No DOM, no FFI. File: `src/zen/library/widget.rs:151`.

## Модуль: ZenLibraryWidget / detachLibrary (B024)
Clean-room `detachLibrary(library)` (`src/zen/library/ZenLibraryWidget.sys.mjs:796-798`, Q1131 — module-side, явная строка) — файл `src/zen/library/widget.rs`. Оригинал: `stacks.get(library.ownerDocument)?.detachLibrary(library);` — зеркало attach-диспатча на detach-метод стека (`:547-550` — `if (this.#library === library) { this.#library = null; }` — identity-guarded null-out; name-matched Q1127, equivalence unverified). Наблюдение записано: два module-тела shape-identical в оригинале, с различными именами методов — юниты сохраняют distinct injected targets. Модель: `detach_library(get, dispatch, library)` — та же форма, distinct method target; карриеры те же (`DownloadStack`, `LibraryElement`). No DOM, no FFI. File: `src/zen/library/widget.rs:170`.

## Модуль: ZapDissolve / hash1 (B025)
Clean-room `hash1(n)` (`src/zen/boosts/ZenZapDissolve.sys.mjs:47`, Q0609) — файл `src/zen/boosts/zap_dissolve.rs` (дом GLSL-хелперов шейдера dissolve; прецедент `mix1`). Оригинал: `float hash1(float n) { return fract(sin(n) * 100000.0); }` — GLSL-функция внутри template-строки `VERT` класса `ZapDissolve` (вершинный шейдер); позиция была скрыта багом `clean_text` (license-header swallow) и восстановлена фиксом. Модель: `hash1(n: f64) -> f64` — чистая f64-арифметика: `scaled = n.sin() * 100000.0; scaled - scaled.floor()`; GLSL `fract(x) = x - floor(x)` — явная floor-форма (Rust `f64::fract` иначе ведёт себя на отрицательных); GLSL float32-округление НЕ моделируется (recorded divergence risk — прецедент `mix1`); NaN/Infinity проходят через IEEE-754 (sin(inf)=NaN); константа `100000.0` пинится как написана. No DOM, no FFI, no shader compilation. File: `src/zen/boosts/zap_dissolve.rs:34`.

## Модуль: ZapDissolve / hash2 (B025)
Clean-room `hash2(p)` (`src/zen/boosts/ZenZapDissolve.sys.mjs:48`, Q0610) — файл `src/zen/boosts/zap_dissolve.rs`. Оригинал: `float hash2(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233))) * 43758.5453123); }` — GLSL в `VERT`; `dot(p, k)` разворачивается в `px * 12.9898 + py * 78.233` (тип `vec2` не представляем как вход юнита — плоские f64-аргументы). Модель: `hash2(px: f64, py: f64) -> f64` — та же форма: dot → sin → `* 43758.5453123` → `x - floor(x)`; обе константы пинятся как написаны; GLSL float32-округление НЕ моделируется (recorded — прецедент `mix1`); NaN/Infinity проходят через IEEE-754 (dot может overflow до inf → sin(inf)=NaN — записано). No DOM, no FFI, no shader compilation. File: `src/zen/boosts/zap_dissolve.rs:51`.

## Модуль: ZapDissolve / hash3 (B025)
Clean-room `hash3(p, offset)` (`src/zen/boosts/ZenZapDissolve.sys.mjs:49-51`, Q0611) — файл `src/zen/boosts/zap_dissolve.rs`. Оригинал: `float hash3(vec2 p, float offset) { return fract(sin(dot(p, vec2(12.9898 + offset, 78.233 - offset))) * 43758.5453123); }` — offset сдвигает две dot-константы в противоположные стороны (`+offset` / `-offset`). Модель: `hash3(px: f64, py: f64, offset: f64) -> f64` — `dot = px * (12.9898 + offset) + py * (78.233 - offset)` → sin → scale → `x - floor(x)`; cross-unit контракт закреплён тестом: `hash3(px, py, 0.0) == hash2(px, py)` (offset=0 редуцирует константы к hash2 — точное IEEE-равенство). GLSL float32-округление НЕ моделируется (recorded — прецедент `mix1`). No DOM, no FFI, no shader compilation. File: `src/zen/boosts/zap_dissolve.rs:72`.

## Модуль: ZenContentHandlerParent / linkData (B025)
Clean-room `linkData(link)` (`src/zen/common/actors/ZenContentHandlerParent.sys.mjs:59-61`, Q0690) — новый файл `src/zen/common/content_handler.rs` (модуль семейства ZenContentHandlerParent; другие позиции: receiveMessage Q0689 — name-matched на window_drag-юнит, tab Q0691 — в очереди). Оригинал: `#linkData({ url, triggeringPrincipal }) { return { url, triggeringPrincipal }; }` — чистый destructuring/repack: юнит не читает ни один член, возвращает новый объект с теми же двумя полями. Модель: `link_data(input: ContentHandlerLink) -> ContentHandlerLink` — карриер `ContentHandlerLink {url: u64, triggering_principal: u64}` — оба поля opaque-хэндлы (`DownloadStringArgs`-прецедент: юнит не читает члены; URL — host-side данные, principal — host-объект); идентичность-контракт: поле выхода === поле входа; свежая конструкция зеркалирует object-literal оригинала. No DOM, no FFI, no navigation. File: `src/zen/common/content_handler.rs:35`.

## Модуль: ZenEmojiPicker / clearEmojis (B025)
Clean-room `#clearEmojis()` (`src/zen/common/emojis/ZenEmojiPicker.mjs:138-140`, Q0699) — файл `src/zen/common/emoji_ops.rs` (дом юнитов ZenEmojiPicker; прецедент `get_svgurl`). Оригинал: `#clearEmojis() { delete this._emojis; }` — оператор `delete` удаляет приватное свойство `_emojis`; последующие чтения поля наблюдают отсутствие (`undefined`). Модель: out-of-place transition по карриеру `EmojiPickerState {emojis: Option<u64>}` (B024 `on_download_batch_starting`-прецедент) — `emojis` становится `None` (отсутствие); хэндл opaque (юнит не читает члены; коллекция emoji — host state); идемпотентно (очистка отсутствующего поля остаётся отсутствием). No cache mutation beyond the field, no DOM, no FFI. File: `src/zen/common/emoji_ops.rs:58`.
## Модуль: tools / верификационный тулчейн (B026-T)
Clean-room порт трёх Python-инструментов верификации в `rewritten-rust/src/tools/`: `compare_progress.py` → `compare_progress.rs` (`clean_js_text`-токенайзер, `JS_FUNC_RE`/`RS_FUNC_RE`, `JS_STANDARD`/`JS_RESERVED`, `get_functions`, `build_report`, `--json`-рендер с чистым JSON-only выводом — approved-fix), `check_duplicates.py` → `check_duplicates.rs` (один общий скан для full-scan и `--check-functions`; `CheckIndex::build`, `scan_md_into`, `md_occurrences`, `similar_functions`, `check_function`, `status_target`, `is_noop_alias_name`, `BENIGN_NAMES`/`REAL_APPLY_BASES`/`NOOP_NAME_PATTERNS` — все константы и фильтры сохранены; approved-fix: truncation с сохранением exact-canonical хита в начале), `audit_functions.py` → `audit_functions.rs` (`scan_body` brace/paren/bracket-матчер, precomputed line-starts вместо квадратичного `count("\n", 0, pos)`, `complexity`, `noop_check`, DOM/FFI/SS/CIS-флаги, секции очереди, идемпотентная регенерация `FUNCTION_QUEUE.md` — единственная запись инструмента). Plus `pipeline.rs` — единый гейт `verify-all` (compare → audit → check-duplicates, fail-fast, маркеры шагов в stderr); `main.rs` — dispatch через единственный документированный `std::process::exit`. Два канон-функции сохранены раздельно: `canonical_name` (compare/audit) и `canonical` (check_duplicates — правило капitals + backtick/paren + `split('(')[0]`); слияние изменило бы поведение. Порт-баги B026-T, исправленные с регрессионными тестами: `${1}_${2}` в replace-шаблонах (иначе `$1_` парсится как группа `1_`), usize-underflow в seq_ratio (`i + 1 - k` вместо `i - k + 1`), анкор `^` в BULLET_RE (Python `re.match` позиционно-якорный; unanchored ловил mid-line prose). Тесты: 57 штук в 8 файлах `tests/tools_*` — unit + edge + независимая поведенческая эквивалентность (difflib-референсы inline) + security (inert-пейлоды `<script>`, `javascript:`, `; rm -rf /`, `../../../etc/passwd`); `#![forbid(unsafe_code)]`, без `unwrap`/`expect`/`panic!`. Инструменты read-only над `src`/`engine`/`agent-docs`, кроме собственной регенерации очереди; `engine/` исключён по дизайну (записано, не отброшено). Standalone `compare-progress` резолвит дефолтные пути от CWD (faithful к Python argparse-дефолтам) — запускать из корня репозитория. File: `src/tools/mod.rs:1`.

## Модуль: ZenSelectorComponent / cancelSelect (B026)
Clean-room `#cancelSelect()` (`src/zen/boosts/ZenSelectorComponent.sys.mjs:243-245`, Q0577) — юнит в `src/zen/boosts/selector_ops.rs` (дом clamp/js_max/js_min): `pub const STATE_SELECTING: &str = "selecting"` (`:96`) + `pub fn cancel_select(set_state: impl FnOnce(&str))` (`:116`). Оригинал: `#cancelSelect() { this.setState(SelectorComponent.STATES.SELECTING); }` — doc-comment `:240-242` «Cancels the current selection operation»; ровно один setState-диспатч с SELECTING-константой, без return, без guard. STATES-наблюдение `:23-26`: `{ SELECTING: "selecting", SELECTED: "selected" }` — запинен только SELECTING (единственная цель обоих cancel-юнитов; sibling SELECTED записан, не смоделирован — ни один cancel-путь его не использует, был бы unused-константой). Тело `setState` (`:142-162`, SELECTING-ветка `:155-160`) — host state → внедрено как `impl FnOnce(&str)` (прецедент B009); ничего от `setState` не fabrication-ено. Binding `:94` (`cancelButton.addEventListener("click", this.#cancelSelect.bind(this))`); receiver — `this` (contrast cancelZap: диспатч через поле `#selectorComponent`). Тесты: `boosts/tests.rs` — ровно один диспатч «selecting» + значение STATE_SELECTING. No DOM, no actor, no FFI, no panic. File: `src/zen/boosts/selector_ops.rs:116`.

## Модуль: ZenZapOverlayChild / forEach (B026)
Clean-room `elements.forEach(async element => { ... })` из `#handleZap(cssPath, mode)` (`src/zen/boosts/ZenZapOverlayChild.sys.mjs:125-142`, Q0642; dissolve-ветка `:121`) — `pub fn for_each(element_count: usize, dissolve_pool_size: usize, admit: impl FnMut(usize))` (`zap_overlay_ops.rs:124`). Смоделировано ТОЛЬКО синхронное правило admit: на каждый элемент в document order — `counter >= #dissolvePoolSize → return` (пропуск ТОЛЬКО этого элемента; итерация forEach продолжается), `counter++` ПЕРЕД планированием, затем admit. Доказуемая математика admit (запинена тестами): admitted count = `min(element_count, dissolve_pool_size)`, индексы — первые min(...) document-позиции по порядку. Наблюдённый default pool `5` (`:21`). Каждый admitted-элемент планирует async-цепочку `#getNextDissolveEffect()` (`:78-92`) → `dissolve(element, done)` → addZapSelector + onZapUpdate + rAF → removeProperty("opacity"); немедленно после планирования `setProperty("opacity", "0", "important")` (`:140`) — async-перемешивание между элементами есть host scheduling, UNKNOWN, не смоделировано; тело планирования на элемент внедрено как `impl FnMut(usize)` (элементы — DOM, opaque). Оригинал forEach возвращает undefined; модель ничего не возвращает (count наблюдаем через внедрённый closure, не fabrication-ен в сигнатуру). Наблюдённый quirk СОХРАНЁН, не исправлен: dissolve-ветка зовёт `addZapSelector(cssPath)` с ОДНИМ аргументом (`:133`), тогда как non-dissolve-ветка передаёт `mode` (`:144`). Queue-caveat (прецедент clamp): canonical `forEach` покрывает 4 оригинальные позиции — Q0642 (смоделирован здесь) + Q2409 (`ZenGradientGenerator.mjs:2523`), Q2924 (`ZenSiteDataPanel.sys.mjs:261`), Q2957 (`ZenUBActionsProvider.sys.mjs:425`) — name-matching переворачивает все 4 в DONE; остальные 3 — rework-кандидаты, требующие собственных юнитов. Тесты: `boosts/tests.rs` — N<P (первые P по порядку), N>P (все N), P=0 (никто), N=0 (никто), N=P (все). No DOM, no FFI, no panic (usize; counter ограничен element_count). File: `src/zen/boosts/zap_overlay_ops.rs:124`.

## Модуль: ZenZapOverlayChild / cancelZap (B026)
Clean-room `#cancelZap()` (`src/zen/boosts/ZenZapOverlayChild.sys.mjs:156-158`, Q0643) — `pub fn cancel_zap(set_state: impl FnOnce(&str))` (`zap_overlay_ops.rs:81`). Оригинал: `#cancelZap() { this.#selectorComponent.setState(lazy.SelectorComponent.STATES.SELECTING); }` — doc-comment `:153-155` «Cancels the current zap operation»; тот же SELECTING-таргет, что и cancel_select (`selector_ops::STATE_SELECTING`, `ZenSelectorComponent :23-26`), но диспатч через поле `#selectorComponent` (`:18`, lazy-imported экземпляр SelectorComponent — host state), а не через `this`. Вызовы: `:205`, `:223`. Тело идентично `cancel_select`: оригинальные тела эквивалентны ТОЧНО до receiver-а — это наблюдение, а не алиас; две queue-позиции (Q0577, Q0643) — разные юниты с разными receiver-ами. `setState` receiver-а — host state → внедрён как `impl FnOnce(&str)`, захватывающий selector-компонент на месте вызова (прецедент внедрения B009); check-duplicates безопасен (правило canonical-name — только внутри ОДНОГО файла; юниты в разных файлах). Тест: `boosts/tests.rs` — ровно один диспатч «selecting». No DOM, no actor, no FFI, no panic. File: `src/zen/boosts/zap_overlay_ops.rs:81`.

## Модуль: ZenPGOTraining / page (B026)
Clean-room `#page(i)` (`src/zen/common/sys/ZenPGOTraining.sys.mjs:369-371`, Q0870) — `pub fn page(pages: &[String], i: i64) -> Option<&String>` (`pgo_training.rs:76`). Оригинал: `#page(i) { return this.#pages[i % this.#pages.length]; }` — modulo wrap-around индексация в поле `#pages` (объявлено `:129`, присвоено из параметра конструктора `:138`; тип объявления UNKNOWN). Наблюдённые вызовы: `:358` (`gBrowser.addTrustedTab(this.#page(i))`) и `:395` (`url: this.#page(1)`) — оба потребляют результат как URL-подобное значение; carrier `String` — inference из этих call sites, записан, не fabrication-ен. Сигнатура БЕЗ generics/lifetime-параметров после имени намеренно: RS_FUNC_RE generics-blind (`fn page<T>(` никогда не сматчится — имя стало бы невидимым для аудита; записанный pending quirk, здесь обошли). JS `%` = truncated remainder = Rust `%` на signed ints; пустые `pages` → `None` (JS `i % 0` = NaN → `pages[NaN]` undefined; guard ПЕРЕД modulo — деления на ноль нет); отрицательный индекс → `None` (у массивов нет отрицательных ключей); `i64::MIN` при чётной длине → индекс 0 в ОБЕИХ языках (JS `-2^63 % 2` = `-0`, `String(-0) === "0"`; Rust `i64::MIN % 2` = `0`) — запинено тестом; нецелые `i` вне домена (оба call sites передают целые). Тесты: `common/tests.rs` — wrap (0, 2, 3→0, 7→1), negative→None, empty→None, i64::MIN→0. No panic (guard до modulo; `len >= 1`; индекс в `0..len` до cast). No DOM, no FFI. File: `src/zen/common/pgo_training.rs:76`.

## Модуль: ZenDownloadAnimation / cleanArcAnimation (B026)
Clean-room `#cleanArcAnimation(element)` (`src/zen/downloads/ZenDownloadAnimation.mjs:356-358`, Q0984) — opaque-карриер `ArcAnimationElement` (`download_animation.rs:47`) + `pub fn clean_arc_animation(element: &ArcAnimationElement, remove: impl FnOnce(&ArcAnimationElement))` (`:65`). Оригинал: `#cleanArcAnimation(element) { element.remove(); }` — ровно один `Element.remove()`-диспатч на аргументе, без return, без guard, без doc-comment. Наблюдённые вызовы: `:270` (после resolve `gZenUIManager.motion.animate(arcAnimationElement, ...)` — success-путь try-блока) и `:276` (catch-путь того же блока) — оба передают `arcAnimationElement`; cleanup выполняется на ОБЕИХ исходах. DOM-элемент и его side-effect `remove()` — host state, не fabrication-ятся; удаление внедрено как `impl FnOnce`, получающий тот же элемент (прецедент `remove_popup_tracking_attribute` B009); identity-контракт (получен тот же элемент) запинен тестом `std::ptr::eq`. Тесты: `downloads/tests.rs` — ровно один вызов remove; тот же элемент. No DOM, no FFI, no command execution, no panic. File: `src/zen/downloads/download_animation.rs:65`.

## Модуль: gZenMarketplaceManager / _triggerBuildUpdateWithoutRebuild (B027)
Clean-room `_triggerBuildUpdateWithoutRebuild()` (`src/browser/components/preferences/zen-settings.js:162-165`, Q0007; включающий объект `var gZenMarketplaceManager` `:11`) — новый файл `src/zen/settings/mods_update.rs`: `pub fn trigger_build_update_without_rebuild(set_do_not_rebuild_mods_list: impl FnOnce(bool), trigger_mods_update: impl FnOnce())` (`:29`). Оригинал: `this._doNotRebuildModsList = true;` (`:163`) затем `gZenMods.triggerModsUpdate();` (`:164`) — ровно два host-диспатча в наблюдённом порядке, без return/guard. Флаг — host state: наблюдённый жизненный цикл `false` при инициализации (`:92`), `true` здесь (`:163`), потребление на пути сборки списка модов (`:313-314`: если true → сброс в false + пропуск перестроения); глобал `gZenMods` — host-сервис (FFI-regex аудита его не матчит; очередь ffi=no) → оба диспатча внедрены (прецедент B009/B026); литерал `true` и порядок запинены тестами. Канон-наблюдение: `canonical_name` тримит ведущий `_` (`trim_matches('_')`), канон = `trigger_build_update_without_rebuild` — Rust-имя матчит напрямую. Вызовы: `disableMod` `:176`, `enableMod` `:182`, in-place обработчики `:576`/`:668`. Тесты: `settings/tests.rs` — порядок + литерал (RefCell-паттерн: два closure на одном логе = E0499, interior mutability без unsafe), каждый диспатч ровно один раз. No DOM, no FFI, no panic. File: `src/zen/settings/mods_update.rs:29`.

## Модуль: ZenBoostShareDialog / signatureMouseUp (B027)
Clean-room `signatureMouseUp()` (`src/zen/boosts/ZenBoostShareDialog.mjs:416-419`, Q0436) — `src/zen/boosts/share_dialog.rs`: opaque-карриеры `SignaturePath`/`SignaturePoint` + pure-карриер `SignatureState { current_signature_path: Option<SignaturePath>, points: Vec<SignaturePoint> }` + `pub fn signature_mouse_up(state: &mut SignatureState)` (`:230`). Оригинал: `this.currentSignaturePath = null;` (`:417`) `this.points = [];` (`:418`) — два сброса полей, без return/guard; вызов `:371` (mouseup-listener). DOM-формы на этих позициях не наблюдаются → opaque-карриеры (прецедент B026); pure-карриер состояния — установленный стиль share_dialog.rs. Записанное расхождение (не наблюдаемо): JS `= []` заменяет ссылку массива, Rust `clear()` опустошает на месте — наблюдаемый контракт (None + пусто) идентичен. Тесты: `boosts/tests.rs` — сброс обоих полей, идемпотентность на пустом состоянии. No DOM, no FFI, no panic. File: `src/zen/boosts/share_dialog.rs:230`.

## Модуль: ZenBoostsEditor / onPickerButtonPressed (B027)
Clean-room `async onPickerButtonPressed()` (`src/zen/boosts/ZenBoostsEditor.mjs:616-619`, Q0469) — `src/zen/boosts/editor_ops.rs`: `pub const PICKER_MODE_TOGGLE_QUERY: &str = "ZenBoost:TogglePickerMode"` + `pub fn on_picker_button_pressed(send_query: impl FnOnce(&str), focus_opener_window: impl FnOnce())` (`:170`). Оригинал: `this.zenBoostsParent.sendQuery("ZenBoost:TogglePickerMode");` (`:617`) затем `this.openerWindow.focus();` (`:618`). Объявлено `async` БЕЗ `await` — наблюдаемое тело синхронно (записано, не изменено); литерал запинен как константа, порядок (query ПЕРЕД focus) — тестом; оба диспатча host state (parent-актор, opener window) → внедрены. Sibling `onZapButtonPressed` (`:608-614`, другой литерал + `{mode:"focus"}`) — отдельная позиция, здесь не моделируется. Вызов `:156` (click-listener, bound). Тесты: `boosts/tests.rs` — литерал + порядок (RefCell-паттерн). No DOM, no FFI, no panic. File: `src/zen/boosts/editor_ops.rs:170`.

## Модуль: ZenBoostsEditor / onFontButtonClick (B027)
Clean-room `onFontButtonClick(event)` (`src/zen/boosts/ZenBoostsEditor.mjs:1403-1406`, Q0502; doc-comment `:1398-1402`) — `src/zen/boosts/editor_ops.rs`: opaque-карриер `FontClickEvent` + `pub fn on_font_button_click(event: &FontClickEvent, get_font_data: impl FnOnce(&FontClickEvent) -> Option<String>, on_font_change: impl FnOnce(&str))` (`:196`). Оригинал: `const font = event?.target?.getAttribute("font-data") ?? "";` (`:1404`) → `this.onFontChange(font);` (`:1405`). Наблюдённая optional-цепочка коллапсирует по JS-семантике (`?.` short-circuit в undefined; `getAttribute` возвращает null при отсутствии атрибута; `??` мапит undefined И null одинаково) — смоделировано как `Option<String>`: `None` → `""`; `Some(s)` → `s`, ВКЛЮЧАЯ `Some("")` (пустое значение атрибута сохраняется — `??` не срабатывает на `""`); все три ветки запинены тестами. `onFontChange` — host state → внедрён. Вызов `:471` (click-listener, bound). Тесты: `boosts/tests.rs` — None→"", Some("Fira Sans")→value, Some("")→"" (граница). No DOM, no FFI, no panic. File: `src/zen/boosts/editor_ops.rs:196`.

## Модуль: ZenWelcome / skip (B027)
Clean-room `skip()` block-ads карточки (`src/zen/welcome/ZenWelcome.mjs:789-791`, Q3046) — новый файл `src/zen/welcome/welcome_ops.rs`: enum `AdBlockerState { Undefined, Null, Addon }` + `pub fn skip(ad_blocker: AdBlockerState) -> bool` (`:41`). Оригинал: `return _adBlocker === null;` (`:790`) — СТРОГОЕ равенство: true ТОЛЬКО для Null. Три-стейт `_adBlocker` непосредственно наблюдён (каждый вариант enum привязан к номерам строк — ничего не fabrication-ено): `Undefined` — `let _adBlocker;` (`:41`), сброс `:418`, guard getter-а `!== undefined` (`:44`); `Null` — ternary absent-ветка (`:52`; precedence-наблюдение: `(installed[0] || !found[0]?.sourceURI) ? null : found[0]`), catch-путь (`:55`); `Addon` — `found[0]` (`:52`). Уникальность имени проверена: единственное определение `skip()` во всём оригинальном `src` → канон-коллизий нет (contrast 4-позиционный прецедент `forEach`). Тесты: `welcome/tests.rs` — все три стейта (Null→true, Undefined→false, Addon→false). No DOM, no FFI, no panic. File: `src/zen/welcome/welcome_ops.rs:41`.

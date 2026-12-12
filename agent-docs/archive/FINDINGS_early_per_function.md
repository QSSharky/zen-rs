# Архив FINDINGS — ранние по-функциевые заметки (эпоха B001–B005)
# Перенесено из FINDINGS.md при реструктуризации (исходные строки 111–938). История сохранена полностью; поиск через ctx_search.

## Реализация ZenSpacesSyncModel в Rust
- Полностью реализованы методы проекции: `project_containers`, `project_spaces`, `project_folders`, `project_tabs`, `project_splits`, `project_layout`.
- Реализован `guid_for_context_id` с поддержкой встроенных контейнеров (`builtin-1`..`builtin-4`) и генерации UUID v4.
- Реализован `projection_context` для построения контекста (вкладки, папки, сплиты).
- Реализован `child_sequence` и `scope_child_folder` для построения упорядоченного списка дочерних ID.
- Реализован `tab_identity` с логикой приоритета `_zenPinnedInitialState` и `entries`.
- Реализован `collect_held_ids` для отслеживания отложенных (held) ID.
- Реализован `record_digest` (base64 SHA-256 канонического JSON) и `canonical_json`.
- `ContextualIdentityService` выделен в отдельный мок-объект `ContextualIdentityService` для последующей интеграции.
- `ZenSessionStore` и `ZenLiveFoldersManager` интегрируются через `get_sidebar_data` и `getSyncableFolderData`.


## Реализация split_view в Rust
- `ZenViewSplitter` и `ZenViewSplitterNodes` переписаны clean-room.
- `calculate_layout_tree` полностью соответствует логике `nsZenViewSplitter.calculateLayoutTree`.
- `create_empty_split` реализует логику выбора `vsep`/`hsep` и порядка вкладок; DOM-побочные эффекты (`activateSplitView`, `gBrowser`, `setTimeout`) не переносятся в core.
- `nsSplitNode` в оригинале наследует `nsSplitLeafNode`; в Rust представлен как `Node::Split` с вложенным `leaf`.
- Безопасность: `tabs.len().saturating_sub` / `while i + 1 < len`, проверки `is_empty`, защита от out-of-bounds; неизвестный `grid_type` возвращает `None` (как `undefined` в JS).
- Тесты вынесены в `rewritten-rust/tests/split_view_tests.rs`.


## get_split_node_from_tab
- Оригинал `getSplitNodeFromTab(tab)` возвращает `this._tabToSplitNode.get(tab)`.
- В Rust `_tabToSplitNode` не дублируется; `get_split_node_from_tab(tab)` ищет `Node::Leaf` с `tab == Some(tab)`, возвращает `Option<usize>`.
- Split-узлы (`tab: None`) не сопоставляются; пустая строка не совпадает с `None`.
- Тесты: `rewritten-rust/tests/split_view_get_split_node_from_tab_tests.rs` (unit + edge + behavioral equivalence + security, inert payloads `<script>`, `javascript:`, NUL, `\uFFFD`).


## ZenSpacesSyncApplier::apply_batch
- Оригинал `applyBatch(records)` в `src/zen/sync/ZenSpacesSyncApplier.sys.mjs` категоризирует incoming в `containers/spaces/tabs/folders/splits/layout/deleted` и `handled`.
- Наблюдение: пропуск пустого `id`, `record.deleted`, `data` отсутствует/`null`, `data.pinned===false && !syncNormalTabs`, unknown kind; `layout` tombstone не в `deleted`; `handled.add(record)`.
- Инференция: DOM/`win`, `SessionStore`, `#applySpaces`, `#applyTabs`, `#routeTombstones`, `syncLog`, `no synced window` не выдумываются в core; `apply_batch` возвращает `failed` пустым без `win`.
- `categorize_incoming` выделена для тестов.
- Тесты: `rewritten-rust/tests/sync_applier_apply_batch_tests.rs` (unit+edge+behavioral equivalence+security, inert payloads `<script>`, `javascript:`, `; rm -rf /`, NUL).


## apply_grid_layout
- Оригинал `applyGridLayout(splitNode)` (`ZenViewSplitter.mjs:1769`) рекурсивно вычисляет `positionToRoot`, `rootToNodeWidthRatio`, `rootToNodeHeightRatio`, `childRootPosition`, обновляет `leftOffset`/`topOffset`, позиционирует splitters.
- Наблюдение: `positionToRoot` default `{top:0,bottom:0,left:0,right:0}`; `widthInParent`/`heightInParent`; `direction==="column"`.
- Инференция: DOM `style.inset`, splitters, `_tabToSplitNode`, `maybeDisableOpeningTabOnSplitView` не в core; `apply_grid_layout` только `position_to_root`.
- Тесты `rewritten-rust/tests/split_view_apply_grid_layout_tests.rs`; inert `<script>`, `javascript:`.


## remove_node / remove_group / resolve_container_id
- `remove_node`: original `removeNode` `ZenViewSplitter.mjs:641-680`; DOM `_removeNodeSplitters` omitted; `_data` root update left to caller; no unsafe/no panic. Tests `split_view_remove_node_tests.rs`.
- `remove_group`: original `removeGroup` `ZenViewSplitter.mjs:1158-1175`; `_data.splice`, `currentView`, no DOM/`resetTabState`; `current_view=-1`. Tests `split_view_remove_group_tests.rs`.
- `resolve_container_id`: original `#resolveContainerId` `ZenSpacesSyncApplier.sys.mjs:L50-65`; `no guid->0`, `===null->Err`, verbatim guid; `ensureBuiltinContainer` as callback. Tests `sync_applier_resolve_container_id_tests.rs`.


## split_tabs
- Оригинал `splitTabs` `ZenViewSplitter.mjs:1461`. `canSplit`, `MAX_TABS=4`, filter `!hidden && !zen-empty-tab`, glance parent, dedupe, `tabs.length<2|| >MAX_TABS`, `gridType??="grid"`, `calculateLayoutTree`, `_data.push`, `gBrowser.selectedTab`, `activateSplitView`, `existingSplitTab`.
- Инференция: `split_tabs` core без DOM; `filter_split_tabs`; `max_tabs=4`; `existingSplitTab` не реализован; `gBrowser`/`activateSplitView`/`moveTabToExistingGroup` не в core.
- Тесты `split_view_split_tabs_tests.rs`.

## existing_split_tab
- `existingSplitTab=tabs.find(tab=>tab.splitView)`; `tab.splitView` → membership in `_data`. Tests `split_view_existing_split_tab_tests.rs`.

## remove_tab_from_group
- `removeTabFromGroup` `_data` core; `group.tabs.length<3→remove_group`; no DOM/`resetTabState`/`gBrowser`.

## ordered_space_uuids
- `applyOrdering` layout `spaces` `ZenSpacesSyncApplier.sys.mjs:940-957`; ordered + append + `changedOrder`; no `propagateWorkspacesToAllWindows`.

## context_id_for_guid
- `contextIdForGuid` `ZenSpacesSyncModel.sys.mjs:260`; `builtin-1..4`; `===null`; `getPublicIdentityFromId`; cleanup.

## apply_containers_filter
- `applyContainers` `if(!data.name)continue`; `ContextualIdentityService` side effects omitted.

## ordered_essential_tab_ids
- `applyOrdering` `essentials` `Array.isArray && length>1`.

## apply_grid_to_tabs
- `applyGridToTabs` `tab.splitView=true`; DOM `setAttribute`/`_createHeader`/`styleContainer` omitted.

## reset_tab_state
- `resetTabState` `tab.splitView=false`; DOM `removeAttribute`/`_removeHeader`/`resetContainerStyle`/`removeEventListener`/`docShellIsActive` omitted.

## apply_ordering_core
- `applyOrdering` pure; no `applyRelativeOrder`/`propagateWorkspacesToAllWindows`.

## partition_container_deletions
- `applyContainers` `deleted` `mapped===null→rest`; `ContextualIdentityService.remove`/`forgetContainerGuid` omitted.

## ordered_children
- `applyOrdering` `Array.isArray(data.children)&&length`; `applyRelativeOrder` omitted.

## apply_relative_order_moves
- `applyRelativeOrder` `prev` + `if(!el)continue` + sameParent + `DOCUMENT_POSITION_PRECEDING`; DOM `after` omitted.

## container_apply_fields
- `applyContainers` `if(!data.name)continue`; `name/icon/color`; `registerContainerGuid(guid,...)` omitted.

## container_apply_action
- `applyContainers` `mapped!==null && existing ? update : create`.

## should_propagate_space_order
- `applyOrdering` `changedOrder && ordered.length===current.length`.

## ordered_children_with_start
- `applyOrdering` `[start ?? null, ...children]`; `zen-empty-tab`; `if(!el)continue`.

## container_deletion_action
- `applyContainers` `mapped===null→rest`; `forgetContainerGuid`.

## apply_containers_fail_id
- `applyContainers` `fail(record,e)` -> `failed.add(record.id)`.

## register_container_guid_call
- `applyContainers` `registerContainerGuid(guid, identity.userContextId)`.

## space_apply_fields
- `applySpaces` `fields`, `visualChanged`, `containerChanged`; `#resolveContainerId` caller; DOM omitted.

## apply_spaces_core
- `applySpaces` list `push`/replace `{...current,...fields}`, `changed`, `repaint`, `failed`; DOM omitted.

## apply_spaces_resolve
- `applySpaces` `#resolveContainerId` + `fail(record,e)` + list mutation; `failed`.

## apply_tabs_core
- `applyTabs` `if(!data.url||about:blank)continue`, `isTab?update:create`, `failed`.

## apply_tab_update_core
- `#updateTab` promote/demote essential, `data.essential` return, `inSplit`, `wantPinned=data.pinned!==false`, `applyFolderMembership`, `moveTabToWorkspace`; DOM omitted.

## update_tab_identity_core
- `#updateTabIdentity` icon, `identityChanged`, `setPinnedInitialState`, `#retargetUnloadedTab`, `staticLabel`, `zenStaticIcon`, `iconDiffers`, `setIcon`.

## apply_folder_membership_core
- `#applyFolderMembership` `currentFolder`, `wantFolder`, `addTabs`, `ungroupTab`; DOM omitted.

## ordered_folders_by_depth
- `applyFolders` `depthOf`, `ordered` parents before children; corrupt parentId cycle; DOM `createFolder` omitted.

## apply_splits_core
- `applySplits` members filter, `hasGroup`, `wanted`, `removeTabFromGroup`, `members.length>=2`, `splitTabs`, `applyFolderMembership`, `fail`.

## delete_splits_core
- `#deleteSplits` `findIndex(groupId===splitId)`, `removeGroup(index)`, `fail`.

## delete_tabs_core
- `#deleteTabs` `isTab`, `zen-essential`, `#removeTab` `splitView`, `removeTab`, `fail`.

## delete_folders_core
- `#deleteFolders` `if(!folder?.isZenFolder)continue`, `folder.delete`, `fail`.

## delete_spaces_core
- `#deleteSpaces` `some`, `length<=1`, `#confirmRemoteSpaceDelete`, `removeWorkspace`, `fail`.

## route_tombstones_core
- `#routeTombstones` `isTab`→`isZenFolder`→`split-view-group`→`spaces.some`, `unmatched`, `syncLog`.

## folder_apply_fields
- `applyFolders` `name||Folder`, `workspaceUuid||active`, `isLiveFolder`, `collapsed`, icon, `parentFolderId`.

## apply_folders_core
- `applyFolders` `ordered_folders_by_depth` + `folder_apply_fields`.

## apply_ordering_assemble
- `applyOrdering` `ordered_children`, layout `ordered_spaces`+`essentials`, `changedOrder`, `should_propagate`.

## apply_tabs_core_with_fail
- `applyTabs` `fail(record,e)` `failed.add(record.id)`, `update/create` callbacks.

## REA
- `reverse-engineer-anything` loaded; ordinary complete source repo uses normal tools; `analyze_javascript_application` used on `src/zen/split-view` `ZenViewSplitter.mjs`, no execution. REA `applyRelativeOrder` `prev`, `sameParent`, `DOCUMENT_POSITION_PRECEDING`, `prev.after`; `applyOrdering`.

## ensure_builtin_container
- `ensureBuiltinContainer`, `contextIdForGuid`, `BUILTIN_CONTAINERS`, `registerContainerGuid`, `synthesizedContainers`, `forgetContainerGuid`. `ContextualIdentityService` mock.

## ContextualIdentityService
- `getPublicIdentityFromId`, `getPublicIdentities`, `create`, `update`, `remove`, `formatContextLabel`. Not full Firefox `ContextualIdentityService`.

## eq_op fix
- `rewritten-rust/src/zen/spaces/{workspace.rs,mod.rs}` `"macosx"=="macosx"` → `34`. `cargo clippy` exit 0.

## folder_icon_changed
- `applyFolders` icon `(iconURL||null)!==(icon||null)`, `setFolderUserIcon`. parent.

## SessionStore
- `SessionStore.promiseAllWindowsRestored`, `SessionSaver.runDelayed`. no-op. not full Firefox SessionStore.

- `applyRelativeOrder` `zenHandleTabMove(el,()=>prev.after(el))`; pair.

## reset_position_to_root
- `leftOverChild.positionToRoot=null`; `PositionToRoot::default`.

- `applyTabs` `failed`+`fail`.

## apply_ordering_failed
- `applyOrdering` `fail(record,e)`.

## folder_live_upgrade
- `applyFolders` `isLiveFolder=true`.

## ordered_apply_ordering_inputs
- `applyOrdering` `[...spaces,...folders]`.

## full gate per-step
- `cargo fmt`, `cargo fmt --check`, `cargo check`, `cargo test`, `cargo clippy` exit 0. warnings pre-existing. original `src/`+`engine/` unchanged. Not full security+license proof; sync/split_view [IN PROGRESS].

## apply_relative_order_filter
- `applyRelativeOrder` `if(!el)continue`.

## apply_relative_order_same_parent
- `prev.parentNode===el.parentNode`.

## DOCUMENT_POSITION_PRECEDING
- `win.Node.DOCUMENT_POSITION_PRECEDING`.

## apply_relative_order_preceding
- `compareDocumentPosition(el)&DOCUMENT_POSITION_PRECEDING`.

## apply_relative_order_should_move
- `applyRelativeOrder` `prev && parentNode===... && preceding`.

## apply_relative_order_can_move
- `applyRelativeOrder` `zenHandleTabMove`. no DOM.

## apply_relative_order_advance_prev
- `prev=el`.

## apply_relative_order_after_prev
- `prev.after(el)`. no DOM.

## apply_relative_order_prev_parent_present
- `prev.parentNode`.

## apply_relative_order_prev_present_and_parent
- `prev && prev.parentNode`.

## apply_relative_order_should_move_check
- `applyRelativeOrder`.

## apply_relative_order_move_call
- `zenHandleTabMove`. no DOM.

## TODO sorted missing
- `TODO.md` `sync applier` then `split_view`; removed welcome `start_zen_welcome/animate_initial_stage/center_window_on_screen/lock_window_size/unlock_window_size` from `split_view`. Appended sorted `[NOT STARTED]` `compare_progress.py` missing (`original_canon - rewritten_canon`, canonical, tests excluded), `remaining=1626` name-based not equivalence.

## apply_relative_order_moves_pairs

## apply_relative_order_moves_from_flags

## apply_relative_order_move

## apply_relative_order
- `applyRelativeOrder`. no DOM.

## apply_ordering
- `applyOrdering` pure-core; DOM `applyRelativeOrder` omitted; `failed`.

## apply_ordering_failed_with_inputs
- `applyOrdering` `fail`.

- `applyTabs` `failed`.

- `applyTabs`.


- `applyOrdering` `applyRelativeOrder` DOM omitted.

- `applyOrdering`.































- `applyTabs` `failed`+`fail`. no `apply_ordering*`.

- `applyFolders`. no DOM.

## split_view_tab_mark
- `applyGridToTabs`/`resetTabState`. no DOM.


- `_removeNodeSplitters`. no DOM.




- `applyGridLayout`. no DOM.









## ContextualIdentityService::get_public_identity_from_id_note
- note.

## SessionStore::promise_all_windows_restored_note
- no-op.














- `applyGridLayout`. actual `apply_grid_layout`. no DOM.






- `applyRelativeOrder`. no DOM. not fabricated.

- `applyRelativeOrder` DOM not fabricated.

- `applyFolders` `createFolder` DOM not fabricated.

- `applyGridToTabs`. no DOM.






- `applyRelativeOrder`. no DOM. not alias. not fabricated.

## accent
- `[DONE] accent`; `rewritten-rust/src/zen/common/pgo_training.rs`.
- Original observation: `src/zen/common/sys/ZenPGOTraining.sys.mjs:63-65`, `(((contrast >>> 0) << 24) | (b << 16) | (g << 8) | r) >>> 0`.
- `BOOST_ACCENTS` `80,120,200,200`, `200,90,60,180`, `60,180,120,220`.
- Rust `u32`, `const fn`, no `unsafe`, no overflow, no panic, no FFI/command execution, no unknown kind.
- Tests `rewritten-rust/tests/zen_pgo_training_accent_tests.rs`: unit + edge + deterministic behavioral equivalence + security inert payload; independent reference. `cargo test --test zen_pgo_training_accent_tests` exit `0`.
- Original not run; observation vs inference vs unknown: observation source; inference equivalent packing; unknown full ZenPGOTraining DOM/runtime not implemented. MPL-2.0 + changed mark.

## get_accent_color_for_ui
- `[DONE] get_accent_color_for_ui`; `rewritten-rust/src/zen/spaces/gradient_generator.rs`.
- Original observation `src/zen/spaces/ZenGradientGenerator.mjs:1949-1964`, `rgbToHsl` `697-717`, `hslToRgb` `680-695`, `hueToRgb` `719-736`.
- dark original; grayscale; `saturation=min(1,s+0.3)`; `targetLightness` original `this.isDarkMode ? 0.62 : 0.42`, separate `is_dark_mode` argument; `lightness=l*0.4+target*0.6`; output `rgb(r, g, b)`.
- no DOM/`this`, no unknown kinds, no unsafe/FFI/command/memory-safety, no panic, no overflow. Rust `u8`, `f64`, safe round.
- Tests `rewritten-rust/tests/zen_gradient_generator_get_accent_color_for_ui_tests.rs`: unit+edge+behavioral+security; independent reference; `cargo test --test zen_gradient_generator_get_accent_color_for_ui_tests` exit `0`.
- Original not run; observation vs inference vs unknown: source observed, Rust equivalent inferred; unknown full `ZenGradientGenerator` DOM runtime not implemented. MPL-2.0 + changed.

## action_button
- `[DONE] action_button`; `rewritten-rust/src/zen/mods/marketplace_child.rs`.
- Original observation `src/zen/mods/actors/ZenModsMarketplaceChild.sys.mjs:43-45`, `document.getElementById("install-theme")`, original `get actionButton`, `null` when absent.
- pure `Option<&ActionButton>`, exact `id`, `install-theme`, no DOM/`this`, no FFI/command/memory-safety/unknown, no unsafe/panic/bounds, `None` absent.
- Tests `rewritten-rust/tests/zen_mods_action_button_tests.rs`: unit+edge+behavioral+security; independent reference; inert `<script>`/`javascript:`/command-like payloads; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; `actionButtonUninstall` `install-theme-uninstall`, `addButtons`, `handleModInstallationEvent`, `handleModUninstallEvent`, `isThemeInstalled`, `sendAsyncMessage`, `sendQuery`, `Cu.exportFunction`, `JSWindowActorChild`, `handleEvent`, `DOMContentLoaded`, `ZenCheckForModUpdates`, `ModChanged`, `CheckForUpdatesFinished` **not fabricated/not implemented**. MPL-2.0 + changed.

## action_button_uninstall
- `[DONE] action_button_uninstall`; `rewritten-rust/src/zen/mods/marketplace_child.rs`.
- Original observation `src/zen/mods/actors/ZenModsMarketplaceChild.sys.mjs:47-51`, `get actionButtonUninstall`, `document.getElementById("install-theme-uninstall")`, original null when absent.
- pure `Option<&ActionButton>`, exact `id`, `install-theme-uninstall`, no DOM/`this`, no FFI/command/memory-safety/unknown, no unsafe/panic/bounds, `None` absent.
- Tests `rewritten-rust/tests/zen_mods_action_button_uninstall_tests.rs`: unit+edge+behavioral+security; independent reference; inert `<script>`/`javascript:`/command-like payloads; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; `addButtons`, `handleModUninstallEvent`, `sendAsyncMessage`, `isThemeInstalled`, `actionButton`, `actionButtonUninstall` DOM side effects **not fabricated/not implemented**. MPL-2.0 + changed.

## activate_media_controls
- `[DONE] activate_media_controls`; `rewritten-rust/src/zen/media/activate_media_controls.rs`.
- Original observation `src/zen/media/ZenMediaController.sys.mjs:577-590`, `!mediaController?.isActive`, `#cards.has(mediaController.id)`, `#cardForBrowser(browser)` `card.browser.browserId===browser.browserId`, `#addCard(mediaController.id,browser,mediaController)`.
- Original observation `#addCard` `src/zen/media/ZenMediaController.sys.mjs:675-697`, `#createCardElement`, `ZenMediaCard`, hidden, `onCardVisibilityChanged`, `#cards.set`, `element.remove`, `console.error`, `onAudioPlaybackStarted`, `activateMediaDeviceControls`, `updateMediaSharing`.
- pure `Option<MediaCardRequest>`, no DOM/`#cards` mutation/`ZenMediaCard` fabrication, no unsafe/FFI/command/memory-safety/unknown, no panic/bounds; `MediaController` `id/is_active/browser_id`, `MediaBrowser` `browser_id`, `MediaCardEntry` `key/browser_id`.
- Tests `rewritten-rust/tests/zen_media_activate_media_controls_tests.rs`: unit+edge+behavioral+security; independent reference; inert `<script>`/`javascript:`/command-like payloads; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenMediaController`, `#addCard`, `ZenMediaCard`, `BrowsingContext`, `MediaController` `isActive` async semantics, `#createCardElement`, `handleModUninstallEvent` no; **not fabricated**. MPL-2.0 + changed.

## activate_media_device_controls
- `[DONE] activate_media_device_controls`; `rewritten-rust/src/zen/media/activate_media_device_controls.rs`.
- Original observation `src/zen/media/ZenMediaController.sys.mjs:592-601`, `!browser?.browsingContext.currentWindowGlobal.hasActivePeerConnections()`, `#sharingCardForBrowser(browser)?.destroy()`, `#addCard("sharing-${browser.browserId}",browser)`.
- Original observation `#sharingCardForBrowser` `561-567`, `card.isSharing && card.browser.browserId===browser.browserId`; `#addCard` `675-697` `controller=null`, `refreshVisibility`, `#cards.set`, `onCardVisibilityChanged`, `#createCardElement`, `onCardDestroyed`.
- pure `Option<MediaDeviceActivation>`, key `sharing-N`, `destroy_sharing_key`, no DOM/`#cards` mutation/`destroy`/`refreshVisibility`/`ZenMediaCard`, no unsafe/FFI/command/memory-safety/unknown, no panic/bounds/overflow.
- Tests `rewritten-rust/tests/zen_media_activate_media_device_controls_tests.rs`: unit+edge+behavioral+security; independent reference; inert `<script>`/`javascript:`/command-like payloads; `u64::MAX`; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenMediaController`, `BrowsingContext`, `hasActivePeerConnections`, `ZenMediaCard`, `#addCard`, `activateMediaControls`, `updateMediaSharing` **not fabricated/not implemented**. MPL-2.0 + changed.

## activate_split_view
- `[DONE] activate_split_view`; `rewritten-rust/src/zen/split_view/mod.rs`.
- Original observation `src/zen/split-view/ZenViewSplitter.mjs:1630-1670`, `oldView`, `_data.indexOf(splitData)`, `oldView>=0 && oldView!==newView`, `deactivateCurrentSplitView`, `currentView=newView`, `reset`, `pending`, `applyGridToTabs`, `applyGridLayout`, `setTabsDocShellState`, `toggleWrapperDisplay`, `ZenViewSplitter:SplitViewActivated`.
- pure `old_view/new_view`, `current_view`, `apply_grid_to_tabs`, `ZenViewSplitterNodes::apply_grid_layout`, `SplitViewActivation` request `deactivate_current_split_view/remove_splitters/apply_grid_layout/set_tabs_doc_shell_state/toggle_wrapper_display/split_view_activated`.
- `SplitData` `PartialEq`; equality replacement for object identity; no `ptr`, no DOM/`gBrowser`/`SessionStore`/events/`gBrowser.insertBrowser`/`TabSplitViewActivate`, no unsafe/FFI/command/unknown, no panic/bounds/overflow; pending not fabricated. `deactivate_current_split_view` `[NOT STARTED]` remains; `remove_splitters` requested not implemented.
- Tests `rewritten-rust/tests/zen_split_view_activate_split_view_tests.rs`: unit+edge+behavioral+security; independent reference; inert `<script>`/`javascript:`/command-like payloads; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; `split_view` `[IN PROGRESS]`; no full DOM; **not fabricated**. MPL-2.0 + changed.

## active_days_old
- `[DONE] active_days_old`; `rewritten-rust/src/zen/library/sections/history.rs`.
- Original observation `src/zen/library/sections/ZenLibraryHistorySection.mjs:46`, `HISTORY_DAYS_OLD=120`; `320-322`, `get #activeDaysOld`, `this.activeWhenDays ?? HISTORY_DAYS_OLD`.
- `??` nullish not `||`; `None=120`, `Some(0)=0`, negative preserved; `Option<i64>`, no DOM/unknown, no `unwrap`, no unsafe/FFI/command/memory-safety, no panic/overflow. `activeWhenDays` assignment not present in original file; unknown inheritance not fabricated.
- Tests `rewritten-rust/tests/zen_library_active_days_old_tests.rs`: unit+edge+behavioral+security; independent reference; `i64::MIN/MAX`; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenLibraryHistorySection`, history fetching, filters `#activeSort`, `isFilterActive`, `requestUpdate`, `Services.prefs`, `CLOSED_TABS_PREF`, `HISTORY_DAYS_OLD` filter note `491`, `MS_PER_DAY`, `cutoff`, `_resetAndFetch`, `render` DOM **not fabricated/not implemented**. MPL-2.0 + changed.

## active_groups
- `[DONE] active_groups`; `rewritten-rust/src/zen/folders/zen_folder.rs`.
- Original observation `src/zen/folders/ZenFolder.mjs:103-127`, `get activeGroups`, `currentGroup=this`, `hasAttribute("has-active")`, `group`, `while currentGroup?.group`, `gBrowser.isTabGroup(parent.parent)`, `ZenFolder.group`, `isZenFolder`.
- pure `Vec<usize>`, self first then active ancestors; `has_active`, `parent`, no DOM/`gBrowser`, no `hasAttribute`, no unsafe/FFI/command/unknown, no panic; safe out-of-bounds + cycle divergence. Original no cycle protection observed; no fabrication.
- Tests `rewritten-rust/tests/zen_folder_active_groups_tests.rs`: unit+edge+behavioral+security; independent acyclic reference; `usize::MAX`; cycle safe; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; `childActiveGroups`, `group`, `isZenFolder`, `rename`, DOM **not fabricated/not implemented**. MPL-2.0 + changed.

## active_index
- `[DONE] active_index`; `rewritten-rust/src/zen/spaces/space_icons.rs`.
- Original observation `src/zen/spaces/ZenSpaceIcons.mjs:241-251`, `get activeIndex`, `selected`, `querySelectorAll("toolbarbutton")`, `i==selected`, `zen-workspace-id`, `null`, `set activeIndex` `213-239`, `on_ZenWorkspacesUIUpdate` `208-211`.
- pure `Option<usize>`, safe bounds, `Option<&str>`, `None`, no DOM/`querySelectorAll`/`getAttribute`, no `setAttribute`, no scroll/`promiseDocumentFlushed`, no unsafe/FFI/command/unknown, no panic/overflow. JS string `selected` numeric coercion inferred but safe Rust `Option<usize>` chosen; no no-op.
- Tests `rewritten-rust/tests/zen_space_icons_active_index_tests.rs`: unit+edge+behavioral+security; independent reference; empty id preserved; missing id; `usize::MAX`; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; `activeIndex` setter/getter full DOM, `ZenSpaceIcons`, `gZenWorkspaces`, `ZenSpacesUIUpdate` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_scrollbox
- `[DONE] active_scrollbox`; `rewritten-rust/src/zen/spaces/scrollbox.rs`.
- Original observation `src/zen/spaces/ZenSpaceManager.mjs:313-318`, `get activeScrollbox`, `this.activeWorkspaceElement?.scrollbox ?? gBrowser.tabContainer.arrowScrollbox`, `gBrowser.tabContainer.arrowScrollbox=this.activeScrollbox`, `activeWorkspaceStrip`, `pinnedTabsContainer`, `activeWorkspaceIndicator`.
- `??` nullish; `Option`, fallback `arrowScrollbox`, pure `&Scrollbox`, no DOM/`gBrowser`, no unsafe/FFI/command/unknown, no panic/overflow; no no-op.
- Tests `rewritten-rust/tests/zen_space_manager_active_scrollbox_tests.rs`: unit+edge+behavioral+security; independent reference; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenSpaceManager`, `gBrowser`, `tabContainer`, `arrowScrollbox`, `activeWorkspaceElement`, `activeWorkspaceStrip`, `pinnedTabsContainer` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_section — scaffold era, superseded by B021
- `[DONE] active_section`; `rewritten-rust/src/zen/library/zen_library.rs`. Superseded: the B021 section below records the de-genericized carrier-based unit (`active_section(&ZenLibrary) -> Option<&dyn ZenLibrarySection>`); this entry describes the scaffold-era generic `active_section<'a, T>` shape.
- Original observation `src/zen/library/ZenLibrary.mjs:229-231`, `get activeSection`, `this.zenLibrarySections[this.activeTab]`, `activeTab`, `_activeTab`, `set activeTab`, `LAST_TAB_PREF`, `Services.prefs`, `_mounted`, `requestUpdate`.
- pure `Option<&T>`, `BTreeMap`, no DOM, no `Services.prefs`, no `requestUpdate`, no unsafe/FFI/command/unknown, no panic; missing -> `None`, empty key preserved. no no-op.
- Tests `rewritten-rust/tests/zen_library_active_section_tests.rs`: unit+edge+behavioral+security; independent reference; inert `<script>`/`javascript:`/command-like keys; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenLibrary`, `activeTab`, `zenLibrarySections`, `Services.prefs`, `_mounted` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_sort
- `[DONE] active_sort`; `rewritten-rust/src/zen/library/sections/history.rs`.
- Original observation `src/zen/library/sections/ZenLibraryHistorySection.mjs:324-326`, `get #activeSort`, `SORT_OPTIONS`, `this.isFilterActive("sort",id)`, `?? "date"`; `SORT_OPTIONS` `47` `["date","site","mostvisited","lastvisited"]`.
- pure `SORT_OPTIONS.find`, first active wins, default `date`, unknown not passed through, no DOM/filter mutation, no unsafe/FFI/command/unknown, no panic. no no-op. `activeFilters`, `isFilterActive`, `onFiltersChanged`, `sort:mostvisited` handling, `#closedTabs`, `#activeDaysOld` not full.
- Tests `rewritten-rust/tests/zen_library_active_sort_tests.rs`: unit+edge+behavioral+security; independent reference; no `unwrap`/`expect`/`panic!`.
- Original not run; observation vs inference vs unknown; full `ZenLibraryHistorySection`, `Services.prefs`, `SessionStore`, `_resetAndFetch`, `requestUpdate` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_space_folders
- `[DONE] active_space_folders`; `rewritten-rust/src/zen/folders/zen_folder.rs`.
- Original observation `src/zen/folders/ZenFolders.mjs:2378-2391`, `get activeSpaceFolders`, `#foldersEnabled`, `root=activeWorkspaceElement ?? gBrowser.tabContainer`, `Array.from(root.querySelectorAll("zen-folder"))`, DOM order, empty when disabled/unavailable, `collapseAllFolders`, `expandAllFolders`, `#setAllFoldersCollapsed`.
- pure `&[T]`, no DOM/`querySelectorAll`, no `gZenWorkspaces`, no `gBrowser.tabContainer`, no unsafe/FFI/command/unknown, no panic/bounds/overflow. no no-op.
- Tests `rewritten-rust/tests/zen_folders_active_space_folders_tests.rs`: unit+edge+behavioral+security; independent reference; order; `usize::MAX`; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenFolders`, `activeWorkspaceElement`, `gBrowser.tabContainer`, `collapseAllFolders`, `expandAllFolders`, `#setAllFoldersCollapsed`, `#animationFinished`, `isConnected`, `collapsed`, `labelElement`, `gZenUIManager`, `ZenUBGlobalActions` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_tab
- `[DONE] active_tab`; `rewritten-rust/src/zen/library/zen_library.rs`.
- Original observation `src/zen/library/ZenLibrary.mjs:215-227`, `set activeTab`, `_activeTab`, `#mounted`, `Services.prefs`, `LAST_TAB_PREF`, `get activeTab`, `activeSection`.
- pure getter `&str`, `ZenLibrary.active_tab`, no DOM/`Services.prefs`, no `_mounted`, no unsafe/FFI/command/unknown, no panic; empty/unknown preserved. no no-op. `set activeTab`, `LAST_TAB_PREF`, `_mounted`, `activeSection` interactions **not fabricated**; `active_section` separate `[DONE]`.
- Tests `rewritten-rust/tests/zen_library_active_tab_tests.rs`: unit+edge+behavioral+security; independent reference; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenLibrary`, `Services.prefs`, `activeTab` setter, `_mounted`, `requestUpdate` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_tabs
- `[DONE] active_tabs`; `rewritten-rust/src/zen/folders/zen_folder.rs`.
- Original observation `src/zen/folders/ZenFolder.mjs:250-252`, `get activeTabs`, `_activeTabs`, `connectedCallback` `_activeTabs=[]`, `set activeTabs`, `folder-active`, `group`, `activeGroups`, `unloadAllTabs`, `#unloadAllActiveTabs`.
- pure `&[String]`, order + empty preserved, no DOM/`folder-active`, no `set activeTabs`, no `group`/`activeGroups`, no unsafe/FFI/command/unknown, no panic/bounds/overflow. no no-op. `active_groups` separate `[DONE]`.
- Tests `rewritten-rust/tests/zen_folder_active_tabs_tests.rs`: unit+edge+behavioral+security; independent reference; empty/order/duplicate; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenFolder`, `set activeTabs`, `folder-active`, `group`, `activeGroups`, `unloadAllTabs`, `#unloadAllActiveTabs`, `gZenPinnedTabManager` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_when_days
- `[DONE] active_when_days`; `rewritten-rust/src/zen/library/sections/search.rs`.
- Original observation `src/zen/library/sections/ZenLibrarySearchSection.mjs:85-96`, `get activeWhenDays`, `WHEN_DAYS`, `isFilterActive("when",id)`, `null`, `activeFilters.has`, `onSearchChanged`, `onFiltersChanged`, `onListScrolledToEnd`, `disconnectedCallback`, `#searchDebounce`, `#sentinelObserver`.
- `WHEN_DAYS` `today=1`, `week=7`, `month=30`, insertion order; first active wins; `None`, unknown not passed; no DOM/`activeFilters`, no unsafe/FFI/command/unknown, no panic. no no-op. `active_days_old` separate `[DONE]` `?? HISTORY_DAYS_OLD`.
- Tests `rewritten-rust/tests/zen_library_active_when_days_tests.rs`: unit+edge+behavioral+security; independent reference; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenLibrarySearchSection`, `activeFilters`, `onFiltersChanged`, `onSearchChanged`, `onListScrolledToEnd`, `Services`, `SessionStore` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_workspace
- `[DONE] active_workspace`; `rewritten-rust/src/zen/spaces/mod.rs`.
- Original observation `src/zen/spaces/ZenSpaceManager.mjs:736-753`, `get activeWorkspace`, `#activeWorkspace`, `set activeWorkspace`, `getWorkspaces`, `privateWindowOrDisabled`, `Services.prefs`, `zen.workspaces.active`, `activeWorkspaceElement`.
- pure `Option<&str>`, `ZenSpaceManager.active_workspace`, no DOM, no `set activeWorkspace`, no `getWorkspaces`, no `Services.prefs`, no `privateWindowOrDisabled`, no unsafe/FFI/command/unknown, no panic. empty/unknown preserved. no no-op.
- Tests `rewritten-rust/tests/zen_space_manager_active_workspace_tests.rs`: unit+edge+behavioral+security; independent reference; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenSpaceManager`, activeWorkspace setter, `Services.prefs`, `getWorkspaces`, `activeWorkspaceElement` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_workspace_element
- `[DONE] active_workspace_element`; `rewritten-rust/src/zen/spaces/mod.rs`.
- Original observation `src/zen/spaces/ZenSpaceManager.mjs:334-343`, `get activeWorkspaceElement`, `workspaceElement`, `document.getElementById`, `typeof workspaceId!=="string"`, `workspaceId?.uuid`, `activeWorkspace`, `activeWorkspaceStrip`, `pinnedTabsContainer`, `activeWorkspaceIndicator`, `activeScrollbox`.
- pure `Option<&WorkspaceElement>`, exact id, `None`, no DOM/`document.getElementById`, no unsafe/FFI/command/unknown, no panic/bounds. no no-op. `active_workspace` separate `[DONE]`. `ActiveWorkspaceElement` in `scrollbox.rs` separate `activeScrollbox` type not collision.
- Tests `rewritten-rust/tests/zen_space_manager_active_workspace_element_tests.rs`: unit+edge+behavioral+security; independent reference; empty id; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenSpaceManager`, `document`, `workspaceElement`, `activeWorkspaceElement` DOM, `activeWorkspaceStrip`, `pinnedTabsContainer`, `activeWorkspaceIndicator`, `activeScrollbox` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_workspace_indicator
- `[DONE] active_workspace_indicator`; `rewritten-rust/src/zen/spaces/mod.rs`.
- Original observation `src/zen/spaces/ZenSpaceManager.mjs:309-311`, `get activeWorkspaceIndicator`, `this.activeWorkspaceElement?.indicator`, `activeWorkspaceElement`, `querySelector`, `setAttribute`, `removeAttribute`, `ZenPinnedTabManager`, `zen-sets`.
- pure `Option<&WorkspaceIndicator>`, `WorkspaceElement.indicator`, no DOM/`querySelector`/`setAttribute`/`removeAttribute`, no unsafe/FFI/command/unknown, no panic. no no-op. `active_workspace_element` separate `[DONE]`.
- Tests `rewritten-rust/tests/zen_space_manager_active_workspace_indicator_tests.rs`: unit+edge+behavioral+security; independent reference; empty id; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenSpaceManager`, `activeWorkspaceElement`, `activeWorkspaceIndicator`, `querySelector`, `setAttribute`, `removeAttribute`, `ZenPinnedTabManager`, `zen-sets` **not fabricated/not implemented**. MPL-2.0 + changed.

## active_workspace_strip
- `[DONE] active_workspace_strip`; `rewritten-rust/src/zen/spaces/mod.rs`.
- Original observation `src/zen/spaces/ZenSpaceManager.mjs:295-300`, `get activeWorkspaceStrip`, `_hasInitializedTabsStrip`, `gBrowser.tabContainer.arrowScrollbox`, `activeWorkspaceElement?.tabsContainer`, `tabboxChildren`, `pinnedTabsContainer`, `activeWorkspaceIndicator`, `activeScrollbox`, `prepend`, `children`.
- pure `Option<&Scrollbox>`, not initialized `Some(fallback)`, initialized `None`, no `??` fallback, no DOM/`gBrowser`, no unsafe/FFI/command/unknown, no panic. no no-op. `active_workspace_element`, `active_workspace_indicator`, `active_scrollbox` separate `[DONE]`.
- Tests `rewritten-rust/tests/zen_space_manager_active_workspace_strip_tests.rs`: unit+edge+behavioral+security; independent reference; not initialized; missing; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenSpaceManager`, `_hasInitializedTabsStrip`, `gBrowser.tabContainer`, `arrowScrollbox`, `tabsContainer`, `tabboxChildren`, `pinnedTabsContainer`, `prepend`, `ZenFolders` **not fabricated/not implemented**. MPL-2.0 + changed.

## actual_window_buttons
- `[DONE] actual_window_buttons`; `rewritten-rust/src/zen/common/actual_window_buttons.rs`.
- Original observation `src/zen/common/modules/ZenVerticalTabsManager.mjs:226-235`, `get actualWindowButtons`, `__actualWindowButtons`, `isWindowsStyledButtons`, `document.querySelector`, `.titlebar-buttonbox-container`, `#nav-bar .titlebar-buttonbox-container`, `setAttribute("overflows","false")`, cached return, `ZenUIManager`, `ZenLibrary`, `ZenCompactMode`, `removeAttribute`, `_preCustomize`, `_multiWindowFeature`, `rebuildAreas`.
- pure `Option<&WindowButtons>`, cached first, titlebar vs nav-bar, `None`, no DOM/querySelector/cache mutation/attributes, no unsafe/FFI/command/unknown, no panic. no no-op. `overflows=false` data + const; attribute setting not performed.
- Tests `rewritten-rust/tests/zen_vertical_tabs_manager_actual_window_buttons_tests.rs`: unit+edge+behavioral+security; independent reference; cached; missing; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenVerticalTabsManager`, `document`, `__actualWindowButtons`, `setAttribute`, `removeAttribute`, `ZenCompactMode`, `ZenLibrary`, `ZenUIManager`, `_preCustomize`, `rebuildAreas` **not fabricated/not implemented**. MPL-2.0 + changed.

## add_buttons
- `[DONE] add_buttons`; `rewritten-rust/src/zen/mods/marketplace_child.rs`.
- Original observation `src/zen/mods/actors/ZenModsMarketplaceChild.sys.mjs:106-133`, `async addButtons`, `actionButton`, `actionButtonUninstall`, `install-theme-error`, `classList.add("hidden")`, `classList.remove("hidden")`, `zen-theme-id`, `isThemeInstalled`, `addEventListener("click",...)`, `handleModInstallationEvent`, `handleModUninstallEvent`, `initiateModsMarketplace`, `addButtons`, `injectMarketplaceAPI`, `setTimeout`.
- pure `Option<AddButtonsOutcome>`, no action/uninstall `None`, `error_message_hidden`, `action_button_shown=!is_theme_installed`, `action_button_uninstall_shown=is_theme_installed`, listeners requested; no `actionButton.classList.add`, no `uninstall.classList.add`, no DOM/events/`addEventListener`, no `gBrowser`, no `SessionStore`, no async `isThemeInstalled`, no unknown kind, no unsafe/FFI/command. no no-op. `action_button`, `action_button_uninstall`, `handleModInstallationEvent`, `handleModUninstallEvent`, `isThemeInstalled`, `injectMarketplaceAPI` separate; `handleMod*` `[NOT STARTED]`.
- Tests `rewritten-rust/tests/zen_mods_add_buttons_tests.rs`: unit+edge+behavioral+security; independent reference; missing; installed/not; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenModsMarketplaceChild`, `document`, `classList`, `addEventListener`, `isThemeInstalled`, `sendAsyncMessage`, `sendQuery`, `Cu.exportFunction`, `JSWindowActorChild`, `initiateModsMarketplace`, `setTimeout` **not fabricated/not implemented**. MPL-2.0 + changed.

## add_change_listeners
- `[DONE] add_change_listeners`; `rewritten-rust/src/zen/spaces/change_listeners.rs`.
- Original observation `src/zen/spaces/ZenSpaceManager.mjs:1932-1942`, `addChangeListeners`, `func`, `opts={once:false}`, `_changeListeners`, `_changeListeners=[]`, `push({func,opts})`, `removeChangeListeners`, `ZenSpaceCreation`, `handleZenWorkspacesChangeBind`.
- pure `Vec<ChangeListener<T>>`, append order + duplicates, `ChangeListenerOptions.once`, default `once=false`, no event dispatch/callback invocation, no DOM/`ZenSpaceCreation`, no unsafe/FFI/command/unknown, no panic. no no-op. `add_buttons` listener request separate `[DONE]`; `remove_change_listeners` `[NOT STARTED]`.
- Tests `rewritten-rust/tests/zen_space_manager_add_change_listeners_tests.rs`: unit+edge+behavioral+security; independent reference; default; once; duplicate; inert `<script>`/`javascript:`/command-like `func`; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenSpaceManager`, `ZenSpaceCreation`, event `func`, `removeChangeListeners`, `changeWorkspaceWithID`, `Services`, `gBrowser` **not fabricated/not implemented**. MPL-2.0 + changed.

## add_color_to_custom_list
- `[DONE] add_color_to_custom_list`; `rewritten-rust/src/zen/spaces/gradient_generator.rs`.
- Original observation `src/zen/spaces/ZenGradientGenerator.mjs:877-899`, `addColorToCustomList`, `MozXULElement.parseXULToFragment`, `hbox.zen-theme-picker-custom-list-item`, `html:div.zen-theme-picker-dot.custom`, `label`, `toolbarbutton`, `querySelector`, `setAttribute("data-color",color)`, `--zen-theme-picker-dot-color`, `textContent`, `command`, `removeCustomColor`, `customColorList.appendChild`, `gZenThemePicker`, `addColorToCustomList(dot.c)`, `updateCurrentWorkspace`.
- pure `Vec<CustomColorListItem>`, append order + duplicates, `color`, `remove_command_requested`, no XUL/DOM, no `querySelector`, no `setAttribute`, no style, no `addEventListener`, no `removeCustomColor`, no `gZenThemePicker`, no unknown kind, no unsafe/FFI/command, no panic. no no-op. `remove_custom_color`, `reset_custom_color_list`, `update_current_workspace` separate `[NOT STARTED]`.
- Tests `rewritten-rust/tests/zen_gradient_generator_add_color_to_custom_list_tests.rs`: unit+edge+behavioral+security; independent reference; empty; duplicate; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenGradientGenerator`, `window.MozXULElement`, `customColorList`, `removeCustomColor`, `gZenThemePicker`, `updateCurrentWorkspace`, `dots`, `DOM`, `CSS` **not fabricated/not implemented**. MPL-2.0 + changed.

## add_custom_color
- `[DONE] add_custom_color`; `rewritten-rust/src/zen/spaces/gradient_generator.rs`.
- Original observation `src/zen/spaces/ZenGradientGenerator.mjs:901-945`, `async addCustomColor`, `customColorInput`, `PanelUI-zen-gradient-generator-custom-opacity`, `value`, `??1`, `<1`, `Math.round(opacity*255).toString(16).padStart(2,"0").toUpperCase()`, `#`, len7, `[0-9A-Fa-f]{3,6}`, `document.createElement`, `classList`, `style`, `prepend`, `PanelUI-zen-gradient-generator-custom-list`, `customColorInput.value`, `opacity.value`, `updateCurrentWorkspace`, `handlePanelCommand`, `addColorToCustomList` separate.
- pure `Option<AddCustomColor>`, empty `None`, `color_opacity=None=1`, `color_opacity<1`, rounded hex uppercase `02X`, `#` prefix, `opacity_appended`, `custom_color_input_cleared`, `opacity_reset`, `update_current_workspace`, `dot_prepend`; no DOM/XUL/async, no `document`, no `createElement`, no `prepend`, no `updateCurrentWorkspace`, no `addColorToCustomList`, no unknown kind, no `unsafe`, no panic/overflow. no no-op. `add_color_to_custom_list` separate `[DONE]`.
- Tests `rewritten-rust/tests/zen_gradient_generator_add_custom_color_tests.rs`: unit+edge+behavioral+security; independent reference; opacity; half; `NaN`/infinity no panic; inert `<script>`/`javascript:`/command-like; no `unwrap(`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenGradientGenerator`, `document`, `MozXULElement`, `customColorInput`, `updateCurrentWorkspace`, `handlePanelCommand`, `PanelUI`, `CSS`, `addColorToCustomList`, `dots` **not fabricated/not implemented**. MPL-2.0 + changed.

## add_event_listener
- `[DONE] add_event_listener`; `rewritten-rust/src/zen/common/event_listeners.rs`.
- Original observation DOM `EventTarget.addEventListener(type,listener,options)`, source `src/zen`, `src/zen/media/ZenMediaController.sys.mjs`, `src/zen/welcome`, `src/zen/kbs`, `src/zen/about`, `src/zen/space-routing`, `src/zen/window-drag`, `src/zen/split-view`, `src/zen/downloads`, `src/zen/compact-mode`, `src/zen/library`, `src/zen/mods`; `capture`, `once`, `passive`, `command`, `unload`, `TabClose`, `TabSelect`, `TabBrowserDiscarded`, `TabAttrModified`, `ZenShortcutBlocked`, `ZenCheckForModUpdates`, `ZenModsMarketplace:ModChanged`, `mousedown`, `command`, `input`, `change`, `click`, `keydown`, `TabSplitViewActivate`, `ZenViewSplitter:SplitViewActivated`, `CustomEvent`.
- pure append `EventListener`, `EventListenerOptions`, no DOM `EventTarget`, no callback invocation, no `removeEventListener`, no `AbortSignal`, no event dispatch, no unknown kind, no unsafe/FFI/command, no panic. no no-op. `add_change_listeners` separate `[DONE]`, `ChangeListenerOptions.once`, `add_buttons`, `add_custom_color` separate.
- Tests `rewritten-rust/tests/zen_event_listener_add_event_listener_tests.rs`: unit+edge+behavioral+security; independent reference; defaults; options; duplicate; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full DOM `EventTarget`, `Event`, `CustomEvent`, `EventListener` callback, `removeEventListener`, `AbortSignal`, `signal`, event bubbling/capture semantics **not fabricated/not implemented**. MPL-2.0 + changed.

## add_has_polyfill_observer
- `[DONE] add_has_polyfill_observer`; `rewritten-rust/src/zen/compact_mode/has_polyfill_observer.rs`.
- Original observation `src/zen/compact-mode/ZenCompactMode.mjs:206-239`, `addHasPolyfillObserver`, `attributes`, `panelopen`, `open`, `breakout-extend`, `zen-floating-urlbar`, `ZenHasPolyfill.observeSelectorExistence`, `zen-compact-mode-active`, `sidebarObserverId`, `toolbarObserverId`, `this.sidebar`, `gNavToolbox`, `document.getElementById("zen-appcontent-navbar-wrapper")`, sidebar/toolbar selectors, `connectObserver`, `ZenHasPolyfill`, `flashSidebarIfNecessary`, `addContextMenu`.
- pure `HasPolyfillObservers`, two `SelectorExistenceObserver`, `connect_toolbar_observer=true`, no observer id mutation/creation, no `gNavToolbox`, no `document`, no `ZenHasPolyfill`, no DOM event, no unknown kind, no unsafe/FFI/command, no panic. no no-op. `add_event_listener` separate `[DONE]`.
- Tests `rewritten-rust/tests/zen_compact_mode_add_has_polyfill_observer_tests.rs`: unit+edge+behavioral+security; attributes; targets; selectors; connect; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenCompactMode`, `ZenHasPolyfill`, `gNavToolbox`, `document`, `observeSelectorExistence`, `connectObserver`, `flashSidebarIfNecessary`, `addContextMenu`, `sidebarIsOnRight`, `Services.prefs`, `gZenVerticalTabsManager`, `gZenGlanceManager`, `MozXULElement` **not fabricated/not implemented**. MPL-2.0 + changed.

## add_keys
- `[DONE] add_keys`; `rewritten-rust/src/zen/kbs/add_keys.rs`.
- Original observation `src/zen/kbs/ZenKeyboardShortcuts.sys.mjs:399-440`, `async addKeys`, `JSWindowActorParent`, `browsingContext.topChromeWindow.document`, `ZEN_KEY_CATEGORIES`, `l10n.formatValues`, `Object.fromEntries`, `menuId`, `menu.label`, `actor.getKeyData`, `data.title`, `entries`, `keys`, `delete`, `{...zenKeys,...keys}`, `{...keys[label],...entries}`, `getShortcuts`, `#customKeysFor`, `CustomKeysParent`, `sendAsyncMessage`, `customKeysL10n`, `CUSTOM_KEYS_L10N_PREFIX`.
- pure `AddKeysResult`, `zen_keys`, original `keys`, merged output, per-label merge + remove original, no data filtering caller, no DOM/actor/l10n async/`getKeys`, no `ZEN_KEY_CATEGORIES` fabricated, no `sendAsyncMessage`, no `CustomKeysParent`, no unknown kind, no unsafe/FFI/command, no panic. no no-op. `add_event_listener`, `add_keys` separate.
- Tests `rewritten-rust/tests/zen_keyboard_shortcuts_add_keys_tests.rs`: unit+edge+behavioral+security; independent reference; merge; duplicate; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenKeyboardShortcuts`, `ZEN_KEY_CATEGORIES`, `l10n`, `CustomKeysParent`, `JSWindowActorParent`, `getKeys`, `getKeyData`, `getShortcuts`, `customKeysL10n`, `document`, `menu`, `Services` **not fabricated/not implemented**. MPL-2.0 + changed.

## add_listener
- `[DONE] add_listener`; `rewritten-rust/src/zen/common/event_listeners.rs`.
- Original observation `addListener`, `CustomizableUI.addListener`, `MousePosTracker.addListener`, `gURLBar.controller.addListener`, `PlacesObservers.addListener`, `nsIObserver`, `EventListener`, `src/zen`, `src/zen/@types`, source `src/zen/about`, `src/zen/common`, `src/zen/little-window`, `src/zen/tests`.
- pure append inert listener, no callback/DOM invocation, no `CustomizableUI`, no `MousePosTracker`, no `gURLBar`, no `PlacesObservers`, no `nsIObserver`, no event dispatch, no unknown kind, no unsafe/FFI/command, no panic. no no-op. `add_event_listener` event-type/options `[DONE]`, `add_change_listeners` `[DONE]`, `add_keys` `[DONE]`.
- Tests `rewritten-rust/tests/zen_event_listener_add_listener_tests.rs`: unit+edge+behavioral+security; independent reference; order duplicate; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `CustomizableUI`, `MousePosTracker`, `gURLBar`, `PlacesObservers`, `nsIObserver`, DOM callbacks **not fabricated/not implemented**. MPL-2.0 + changed.

## add_mouse_actions
- `[DONE] add_mouse_actions`; `rewritten-rust/src/zen/compact_mode/mouse_actions.rs`.
- Original observation `src/zen/compact-mode/ZenCompactMode.mjs:729-928`, `addMouseActions`, `gURLBar`, `hoverableElements`, `mouseenter`, `mouseover`, `dragover`, `mouseleave`, `dragleave`, `mousemove`, `once`, `setTimeout`, `requestAnimationFrame`, `clearTimeout`, `_setElementExpandAttribute`, `flashElement`, `_trackMouseOutsideWindow`, `_getCrossedEdge`, `_positionInBounds`, `actualWindowButtons`, `_hasHoveredUrlbar`, `_ignoreNextHover`, `_isTabBeingDragged`, `HOVER_HACK_DELAY`, `_removeHoverFrames`, `supress-primary-adjustment`, `hideAfterHoverDuration`, `AppConstants`, `window.windowUtils`, `gZenVerticalTabsManager`, `document.documentElement`, `document`.
- pure `MouseActions`, registrations `urlbar` + per-hoverable + `documentElement` + `document`, `mousemove once=true`, no DOM, no event callbacks, no `addEventListener`, no `setTimeout`, no `requestAnimationFrame`, no `clearTimeout`, no unknown kind, no unsafe/FFI/command, no panic. no no-op. `add_event_listener`, `add_listener`, `add_has_polyfill_observer` separate `[DONE]`.
- Tests `rewritten-rust/tests/zen_compact_mode_add_mouse_actions_tests.rs`: unit+edge+behavioral+security; independent reference; once; empty; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenCompactMode`, `gURLBar`, `document`, `EventTarget`, `setTimeout`, `requestAnimationFrame`, `_setElementExpandAttribute`, `flashElement`, `_trackMouseOutsideWindow`, `_getCrossedEdge`, `_positionInBounds`, `actualWindowButtons`, `AppConstants`, `window.windowUtils`, `gZenVerticalTabsManager`, `_removeHoverFrames` **not fabricated/not implemented**. MPL-2.0 + changed.

## add_pinned_tab_listener
- `[DONE] add_pinned_tab_listener`; `rewritten-rust/src/zen/tabs/pinned_tab_listener.rs`.
- Original observation `src/zen/tabs/ZenPinnedTabManager.mjs:61-63`, `addPinnedTabListener`, `#listeners`, `#listeners.push`, `ZenPinnedTabsObserver.ALL_EVENTS` `["TabPinned","TabUnpinned"]`, `#listenPinnedTabEvents`, `window.addEventListener`, `unload`, `#eventListener`, `event.type`, `nsZenPinnedTabManager.init`, `addPinnedTabListener(this._onPinnedTabEvent.bind(this))`, `_onPinnedTabEvent`.
- pure append inert `PinnedTabListener`, insertion order + duplicates kept, empty/unknown handler not filtered, no DOM `EventTarget`/window, no callback invocation, no event dispatch, no `removeEventListener`, no `TabPinned`/`TabUnpinned` forwarding, no `_onPinnedTabEvent`, no unknown kind, no unsafe/FFI/command, no panic. no no-op. `add_listener`, `add_event_listener`, `add_change_listeners` separate `[DONE]`; early scaffold `ZenPinnedTabsObserver::add_pinned_tab_listener` (`rewritten-rust/src/zen/tabs/pinned_tab_manager.rs:16`, closure `Box<dyn Fn>` + `emit` dispatch, generic method not name-counted, early-phase scaffold) different mechanism, kept, no position lost; `reference_add_pinned_tab_listener` test-only independent reference.
- Tests `rewritten-rust/tests/zen_tabs_add_pinned_tab_listener_tests.rs`: unit+edge+behavioral+security; independent reference; order duplicate; empty/unicode/unknown handler; separate lists; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenPinnedTabManager`, `_onPinnedTabEvent`, `window.addEventListener`/`removeEventListener`, `Services.prefs`, `SessionStore`, `gBrowser`, `gZenWorkspaces` **not fabricated/not implemented**. MPL-2.0 + changed.

## add_popup_listeners
- `[DONE] add_popup_listeners`; `rewritten-rust/src/zen/spaces/popup_listeners.rs`.
- Original observation `src/zen/spaces/ZenSpaceManager.mjs:1322-1347`, `addPopupListeners`, `document.getElementById("zenWorkspaceMoreActions")`, `popupshowing`, `updateWorkspaceActionsMenu`, `popuphidden`, nested `setTimeout` `#contextMenuData=null`, `document.getElementById("context_zenWorkspacesOpenInContainerTab")`, `updateWorkspaceActionsMenuContainer`, `command`, `contextChangeContainerTab`, startup call line 174.
- pure `PopupListeners`, registrations `workspaceActions` popupshowing/popuphidden + `containerTabMenu` popupshowing/command, `deferred_clear=true` only popuphidden, no DOM `document`/`getElementById`, no `addEventListener`, no event dispatch, no callback invocation, no `setTimeout`, no `#contextMenuData` mutation, no unknown kind, no unsafe/FFI/command, no panic. no no-op. `add_mouse_actions`, `add_event_listener`, `add_listener`, `add_change_listeners` separate `[DONE]`; `updateWorkspaceActionsMenu`, `updateWorkspaceActionsMenuContainer`, `contextChangeContainerTab` separate `[NOT STARTED]`.
- Tests `rewritten-rust/tests/zen_space_manager_add_popup_listeners_tests.rs`: unit+edge+behavioral+security; independent reference; targets separate; empty; inert `<script>`/`javascript:`/command-like; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenSpaceManager`, `document`, `addEventListener`, `setTimeout`, `#contextMenuData`, `updateWorkspaceActionsMenu`, `updateWorkspaceActionsMenuContainer`, `contextChangeContainerTab`, XUL menus **not fabricated/not implemented**. MPL-2.0 + changed.

## function_queue_audit
- `AUDITED-mechanical` checkpoint `FQ-audit-2026-12-07`; script `rewritten-rust/scripts/audit_functions.py` (read-only `src`+`engine`; writes only `FUNCTION_QUEUE.md`; idempotent); full inventory + sorted queue saved there; no positions lost; no fabricated statuses.
- Observation: 2175 original `src` function occurrences / 1809 unique names (asserted equal `compare_progress.py` `original`); 536 rewritten-rust occurrences / 426 unique names (superset of cp `Rust=419` asserted); DONE=325 occurrences, NOT_STARTED=1850; unique-name remaining cp=1600 vs corrected=1597; `engine/`=554987 files (excluded from name-based queue by cp design + TODO source-of-truth; requirement UNKNOWN, recorded not dropped); 380 ambient `.d.ts` occurrences (no body) kept with positions, sorted last, no batch, scope decision pending.
- Observation (cp bug): `compare_progress.py` `re.sub(r'#[^\n]*\n','')` eats doc-comment lines containing `#` and joins+deletes the next line; 7 real Rust names invisible: `activate_media_controls`, `apply_batch`, `apply_spaces_resolve`, `apply_tabs_core_with_fail`, `delete_splits_core`, `remove_tab_from_group`, `sharing_card_key_for_browser`. cp tool NOT modified (metric baseline cited across docs); audit uses corrected line-preserving extraction.
- Audit correction: `TODO.md` name-queue `apply_batch` `[NOT STARTED]`→`[DONE]` (stale false negative of the cp bug): implementation `rewritten-rust/src/zen/sync/applier.rs:24` (real categorization body, no-op check clean), tests `rewritten-rust/tests/sync_applier_apply_batch_tests.rs`, suite 630 passed 0 failed; method-level `[DONE]` already at `TODO.md:80`; no status-duplicate after change (`check_duplicates.py` verified).
- Observation (no-op scan): 52 DONE rows truly flagged (`noop:empty-body`/`noop:println-only`, mostly early-phase scaffolding `lib.rs`), 37 rows `clean (mixed impls; others flagged)`; statuses NOT rewritten here; listed in `FUNCTION_QUEUE.md` inventory `notes`; rework decision separate.
- Tools: `cargo deny` NOT installed (`which cargo-deny` empty; Stop gate `cargo deny check` unmeetable without forbidden download; user decision needed); `cargo-audit` installed; `rea` CLI installed, REA MCP not in session toolset; ordinary complete-source analysis via normal read-only tools (skill rule), REA reserved for shipped-binary evidence (none needed).
- Original not run; observation vs inference vs unknown as labeled; `Total duplicates=0` verified after write; original `src/`+`engine/` unchanged (`git status` empty). MPL-2.0 + changed.

## mix1
- `[DONE] mix1`; `rewritten-rust/src/zen/boosts/zap_dissolve.rs`.
- Original observation `src/zen/boosts/ZenZapDissolve.sys.mjs:61`, `float mix1(float a, float b, float t) { return a + (b - a) * t; }` — GLSL source embedded in JS for the zap-dissolve shader; call sites `:96-97` (`rotated1.x`, `rotated1.x + translateX`, `t`).
- pure f64 `mix1(a, b, t) = a + (b - a) * t`; GLSL f32 rounding NOT modeled (recorded divergence risk); NaN/Infinity propagate through IEEE-754 arithmetic; no panic, no trap; no DOM, no FFI, no shader compilation, no `Services`; no unknown kind, no unsafe/FFI/command. no no-op (real arithmetic body). `to_css_value` separate `[DONE]`.
- Tests `rewritten-rust/tests/zen_boosts_mix1_tests.rs`: unit+edge+behavioral+security; independent `reference_mix1` + NaN-tolerant `same_f64`; endpoints/midpoint; NaN/inf/overflow extremes; inert payloads not representable (f64-only domain); no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full shader, `translateX`/`translateY`, `rotated1`, uniform wiring, shader compilation, `ZenBoosts` render path **not fabricated/not implemented**. MPL-2.0 + changed.

## pinned
- `[DONE] pinned`; `rewritten-rust/src/zen/folders/zen_folder_pinned.rs` (getter + setter, one queue name covers both occurrences).
- Original observation `src/zen/folders/ZenFolder.mjs:207-209` `get pinned() { return this.isZenFolder; }`; `:218` `set pinned(value) {}` with doc comment `:211-217`: intentionally ignores attempts to change pinned state; ZenFolder determines pinned status from its type (`isZenFolder`); no-op setter keeps interface compatibility.
- `ZenFolderPinned { is_zen_folder }`; `pinned()` returns the type-derived flag; `set_pinned(&self, value)` takes `&self` (mutation impossible at type level) and returns observed `PinnedSetterDisposition::Ignored` — the intentional no-op is modeled as an explicit contract, not a silent alias; no DOM, no events, no attribute mutation, no `querySelector`; no unknown kind, no unsafe/FFI/command, no panic. no no-op alias (disposition enum, separate getter/setter units). `pinned_tab_count`, `add_pinned_tab_listener` separate entries.
- Tests `rewritten-rust/tests/zen_folders_pinned_tests.rs`: unit+edge+behavioral+security; independent `reference_pinned_invariant`; getter both states; setter always Ignored, state unchanged; bool-only domain — inert `<script>`/`javascript:`/command-like payloads not representable; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `ZenFolder`, `iconURL`, folder pinning UI, `Services`, DOM attributes **not fabricated/not implemented**. MPL-2.0 + changed.

## to_css_value
- `[DONE] to_css_value`; `rewritten-rust/src/zen/folders/css_value.rs`.
- Original observation `src/zen/folders/ZenFolders.mjs:1587-1590`, `const toCssValue = (prop, value) => typeof value === "number" && prop !== "opacity" ? `${value}px` : String(value)`; call sites `:1606` (`toCssValue(prop, start)`), `:1620` (`end = toCssValue(prop, end)`).
- `CssPropertyValue::{Number(f64), Text(String)}` models the observed input domain (booleans/objects/null outside domain, recorded not fabricated); `to_css_value(prop, value)`: numbers get `px` suffix except `opacity` (unitless), text passes through verbatim; `prop` never embedded in output; Rust `Display` approximates JS shortest round-trip formatting for finite values; recorded divergences: `Infinity`→`infpx` vs JS `Infinitypx`, `-0.0`→`-0px` vs JS `0px`; `PartialEq` only (f64 NaN semantics, no `Eq`); no DOM, no `window.getComputedStyle`, no animation, no `requestAnimationFrame`; no unknown kind, no unsafe/FFI/command, no panic. no no-op (real branch logic).
- Tests `rewritten-rust/tests/zen_folders_to_css_value_tests.rs`: unit+edge+behavioral+security; independent `reference_to_css_value`; px vs unitless opacity; text verbatim incl. empty; NaN/Infinity/-0.0/f64::MAX; inert `<script>alert(1)</script>`, `javascript:alert(1)`, `; rm -rf /` pass through as data only (labeled), prop-name injection guarded; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; full `#animateItem`, keyframe generation, `animate()`, `KeyframeEffect`, JS number-formatting edge cases beyond recorded divergences **not fabricated/not implemented**. MPL-2.0 + changed.

## on_search_changed
- `[DONE] on_search_changed`; `rewritten-rust/src/zen/library/sections/search.rs`.
- Original observation `src/zen/library/sections/ZenLibrarySearchSection.mjs:77` `onSearchChanged() {}` — empty base-class hook (override point; no base behavior); internal call site `:156` (`this.onSearchChanged()`).
- `on_search_changed() -> SectionHookDisposition::NoBaseBehavior` — observed empty-body contract modeled explicitly as a disposition enum (non-fabricated, distinct from silent no-op); no arguments, no state, no return string; no DOM, no events; no unknown kind, no unsafe/FFI/command, no panic. no no-op alias. `on_filters_changed` separate original position (`:78`), separate `[DONE]`.
- Tests `rewritten-rust/tests/zen_library_on_search_changed_tests.rs`: unit+edge+behavioral+security; independent `reference_on_search_changed`; repeated calls stable; no-parameter type-level guarantee — inert `<script>`/`javascript:`/command-like payloads not representable; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; subclass overrides of the hook, search input wiring at `:156`, filter state, DOM updates **not fabricated/not implemented**. MPL-2.0 + changed.

## on_filters_changed
- `[DONE] on_filters_changed`; `rewritten-rust/src/zen/library/sections/search.rs`.
- Original observation `src/zen/library/sections/ZenLibrarySearchSection.mjs:78` `onFiltersChanged() {}` — empty base-class hook; internal call site `:175` (`this.onFiltersChanged()`).
- `on_filters_changed() -> SectionHookDisposition::NoBaseBehavior` — same observed contract as `on_search_changed` but a separate original position with its own unit and tests; no arguments, no state; no DOM, no events; no unknown kind, no unsafe/FFI/command, no panic. no no-op alias.
- Tests `rewritten-rust/tests/zen_library_on_filters_changed_tests.rs`: unit+edge+behavioral+security; independent `reference_on_filters_changed`; repeated calls stable; independence probe vs sibling hook; no-parameter type-level guarantee — inert payloads not representable; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; subclass overrides of the hook, filter chips/state at `:175`, DOM updates **not fabricated/not implemented**. MPL-2.0 + changed.

## cargo_deny_gate
- Resolution of the previously recorded blocked gate (`## function_queue_audit`: "`cargo deny` NOT installed ... user decision needed"). User decision 2026-12-07: install approved explicitly ("устанавливай") — the single sanctioned download exception to the no-downloads rule.
- Install: `cargo install cargo-deny --locked` → `cargo-deny 0.22.3` (built 1m15s, `~/.cargo/bin`).
- Config created `rewritten-rust/deny.toml` (MPL-2.0 header): advisories `ignore=[]`; licenses fail-closed allowlist `Apache-2.0/MIT/MPL-2.0/Unicode-3.0` (only licenses actually encountered; new IDs added consciously); bans `multiple-versions=warn`, `wildcards=deny`; sources crates.io only (`unknown-registry/unknown-git=deny`).
- Schema iteration observed: 0.22.3 renamed `[bans] wildcard` → `wildcards` (unexpected-keys error), fixed.
- First `cargo deny check`: `advisories FAILED, bans ok, licenses FAILED, sources ok`.
  - Advisory RUSTSEC-2026-0650: serde_json 1.0.154 stack-overflow DoS via `"$serde_json::private::RawValue"` nesting bypassing the depth-128 limit; solution `>=1.0.157`. Fixed via `cargo update -p serde_json` (1.0.154 → 1.0.157, targeted; Cargo.lock only).
  - Licenses: own crate `rewritten-rust = 0.1.0` unlicensed → `license = "MPL-2.0"` added to `rewritten-rust/Cargo.toml`; `unicode-ident 1.0.27` `(MIT OR Apache-2.0) AND Unicode-3.0` → `Unicode-3.0` added to allowlist.
- Observation: `cargo audit --no-fetch` (cached advisory-db, 1568 entries) did NOT report RUSTSEC-2026-0650 while cargo-deny (fresh db) did — the two gates are not redundant; keep both.
- Final: `cargo deny check` exit=0 — `advisories ok, bans ok, licenses ok, sources ok`. Regression after serde_json bump: `cargo check` clean; `cargo test` 651 passed 0 failed; `cargo audit --no-fetch` exit=0.
- Original `src/`+`engine/` unchanged (`git status` empty). Remaining pending user decisions (unchanged): ambient `.d.ts` scope; `compare_progress.py` bug baseline (419→426).

## on_list_scrolled_to_end
- `[DONE] on_list_scrolled_to_end` (queue Q1202 `onListScrolledToEnd`; TODO.md:1161); three units: base `rewritten-rust/src/zen/library/sections/search.rs`, overrides `downloads.rs`/`history.rs`, constant `PAGE_SIZE`.
- Original observation: base empty hook `src/zen/library/sections/ZenLibrarySearchSection.mjs:79` `onListScrolledToEnd() {}` (call site `:117`); `PAGE_SIZE = 100` at `:10`; Downloads override `ZenLibraryDownloadsSection.mjs:136-142` (`#visible.length < #limit` guard → `#limit += PAGE_SIZE` + `requestUpdate()`); History override `ZenLibraryHistorySection.mjs:351-357` (`#exhausted || !#placesQuery` guard → `#limit += PAGE_SIZE` + `#fetch()`).
- Base: `SectionHookDisposition::NoBaseBehavior` (same enum as sibling hooks). Downloads: `(new_limit, request_update)` tuple, strict `<` guard (visible == limit grows). History: `(new_limit, fetch_requested)`, blocked when exhausted or no query. `saturating_add` keeps panic-free at `usize::MAX` (recorded defensive divergence from JS unbounded number growth). No DOM, no lit-html, no `requestUpdate`, no `#fetch`, no Places DB, no state mutation (state stays with caller). no no-op (real branch logic + explicit dispositions).
- Tests `rewritten-rust/tests/zen_library_sections_on_list_scrolled_to_end_tests.rs`: 6 tests; independent `reference_downloads_scrolled`/`reference_history_scrolled`; boundary visible==limit; page_size=0; usize::MAX saturation; grid equivalence; inert `<script>`/`javascript:`/command-like not representable (usize/bool domain); no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; lit rendering, `requestUpdate`, `#fetch`, `#exhausted`/`#placesQuery` state, `#limit`/`#visible` ownership **not fabricated/not implemented**. MPL-2.0 + changed.

## connected_move_callback
- `[DONE] connected_move_callback` (queue Q1748 `connectedMoveCallback`; TODO.md:417); `rewritten-rust/src/zen/spaces/workspace_creation.rs`.
- Original observation `src/zen/spaces/ZenSpaceCreation.mjs:154` `connectedMoveCallback() {}` — empty method of `nsZenWorkspaceCreation extends MozXULElement` (`:17`, registered `:470` as `zen-workspace-creation`); custom-element move lifecycle reaction; sibling state `#hasConnected` (`:151`), `#isConfirmed` (`:152`), `connectedCallback` (`:156`). Observation: hook defined but not invoked anywhere in `src/`.
- `connected_move_callback() -> ElementMoveDisposition::NoBaseBehavior` — observed empty contract modeled explicitly; no arguments, no state; no DOM, no custom-element registration, no `MozXULElement`, no events; no unknown kind, no unsafe/FFI/command, no panic. no no-op alias (single-variant disposition enum).
- Tests `rewritten-rust/tests/zen_spaces_connected_move_callback_tests.rs`: 4 tests; independent `reference_connected_move_callback`; repeated calls stable; no-parameter type-level guarantee — inert payloads not representable; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; `connectedCallback`/`delayConnectedCallback` bodies, `#hasConnected`/`#isConfirmed` state machine, element upgrade path **not fabricated/not implemented**. MPL-2.0 + changed.

## change_item_id
- `[DONE] change_item_id` (queue Q1979 `changeItemID`; TODO.md:343); `rewritten-rust/src/zen/sync/store_ops.rs`.
- Original observation `src/zen/sync/ZenSpacesSync.sys.mjs:74` `async changeItemID() {}` — empty override in `class ZenSpacesSyncStore extends Store` (`:42`); sibling `wipe()` (`:70-72`, comment "Never delete user data on an engine wipe.") shows the intentional-suppression pattern; base API shape `changeItemID(id, newID)` from call sites `src/zen/tests/mochitests/sync/test_forms_store.js:97`, `test_addons_store.js:591`.
- `change_item_id(id, new_id) -> SyncStoreOpDisposition::Ignored` — arguments accepted and discarded (explicit contract, `&self`-free pure unit); no store mutation, no model access, no DOM, no FFI; `async` imposes no observable contract beyond ordering (recorded). no no-op alias (disposition enum + explicit ignored arguments).
- Tests `rewritten-rust/tests/zen_sync_store_change_item_id_tests.rs`: 4 tests; independent `reference_change_item_id`; empty/identical ids; hostile inert strings (`<script>alert(1)</script>`, `javascript:alert(1)`, `; rm -rf /`) as data, never reaching a sink; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; base `Store.changeItemID` implementation (engine-side), record id-renaming semantics, telemetry **not fabricated/not implemented**. MPL-2.0 + changed.

## track_remaining_changes
- `[DONE] track_remaining_changes` (queue Q1993 `trackRemainingChanges`; TODO.md:1678); `rewritten-rust/src/zen/sync/tracker_ops.rs`.
- Original observation `src/zen/sync/ZenSpacesSync.sys.mjs:176` `async trackRemainingChanges() {}` — empty override in `class ZenSpacesSyncTracker extends Tracker` (`:82`; tracker diffs projections vs last-uploaded snapshot, score bump only on real diff); base contract call sites `src/zen/tests/mochitests/sync/test_syncengine_sync.js:1381,1393`.
- `track_remaining_changes() -> SyncTrackerOpDisposition::NoBehavior` — observed empty override; no arguments, no state, no snapshot access, no DOM, no FFI; `async` imposes no observable contract beyond ordering (recorded). no no-op alias (disposition enum).
- Tests `rewritten-rust/tests/zen_sync_tracker_track_remaining_changes_tests.rs`: 4 tests; independent `reference_track_remaining_changes`; repeated calls stable; no-parameter type-level guarantee — inert payloads not representable; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; base `Tracker` implementation, snapshot diffing, score bumping, `_onRecordsWritten` interaction **not fabricated/not implemented**. MPL-2.0 + changed.

## observe
- `[DONE] observe` (queue Q0004 `observe` zen-settings.js:144; TODO.md:1093); `rewritten-rust/src/zen/mods/marketplace.rs`.
- Original observation `src/browser/components/preferences/zen-settings.js:144-146` `async observe() { await this._buildModsList(); }` — method of `gZenMarketplaceManager` (`:11`); preference-observer hook registered against `gZenMods.updatePref` (removal `:41`); `_buildModsList` defined `:308` with its own guards (`!this.modsList`, `_doNotRebuildModsList`) — separate position, not modeled here.
- `observe(build_mods_list: impl FnOnce())` — closure-injection precedent (`active_when_days`): one observe performs exactly one build; recorded inferences: JS `await` ordering and `Services.prefs` registration outside modeled domain (no FFI, no event loop); synchronous call-once contract asserted. No DOM, no `modsList`, no `gZenMods`.
- Queue caveat (recorded, not dropped): canonical name `observe` covers 12 original positions (Q0004 + Q0411/Q0417/Q0447/Q0613/Q0660/Q0980/Q1264/Q1286/Q1479/Q1984, sizes 5-27, distinct bodies); name-based matching marks all DONE with `equivalence unverified` notes; ONLY the zen-settings.js:144 contract is modeled here — the other 11 bodies are rework candidates needing their own units.
- Tests `rewritten-rust/tests/zen_mods_observe_tests.rs`: 4 tests; independent `reference_observe` (counted single build); exactly-once; repeated observes accumulate per call (no hidden batching/dedup); builder-injected no-string-surface; inert payloads not representable as `observe` inputs; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; `Services.prefs.addObserver` registration, `_buildModsList` guards/body, `gZenMods.getMods()`, DOM `modsList` **not fabricated/not implemented**. MPL-2.0 + changed.

## mpl_header_remediation (B002 gate finding)
- During B002's forbidden-pattern/MPL gate a tree-wide scan found 150 of 296 `.rs` files in `rewritten-rust/src` + `rewritten-rust/tests` missing the MPL-2.0 header (early scaffold batches predate the strict per-file gate; entire `rewritten-rust` is untracked — not in git HEAD).
- Remediation: prepend-only script added the standard MPL-2.0 block + "Changed: clean-room Rust rewrite/tests; no original code copied." to all 150 files; byte-count verified per file (out_len == before_len + header_len), 0 failures; post-scan `remaining_missing=0` of 296.
- Scan also surfaced two pre-existing non-issues recorded here: `src/zen/sync/mod.rs` `.lock().unwrap()` lines belong to the pre-existing legacy scaffold (flagged noop/rework candidate, NOT touched by B002 — B002 added only `pub mod`/`pub use` lines); `src/zen/spaces/mod.rs:175` "unsafe" hit is doc-comment prose ("no unsafe/FFI/command"), not code.
- Full gate re-run after remediation: `cargo fmt --check` OK, `cargo check` finished, `cargo test` TOTAL 673 passed 0 failed, `cargo clippy` 0 errors, `cargo audit --no-fetch` exit 0, `cargo deny check` all ok, `git status --porcelain -- src engine` empty.

## is_rolling_version
- `[DONE] is_rolling_version` (queue Q0395 `isRollingVersion`; TODO.md:957); `rewritten-rust/src/zen/about/update_ops.rs`.
- Original observation `src/zen/about/zen-about.js:65`: `return version.includes("t");` — static of `nsZenAboutDialog`; doc comment `:58-63`: Twilight versions carry "t" and change daily. Call sites `:84` (`Services.appinfo.version`), `:215`.
- `is_rolling_version(&str) -> bool` = `contains('t')` — case-sensitive substring scan, identical JS contract. No DOM, no FFI, no panic.
- Tests `rewritten-rust/tests/zen_about_is_rolling_version_tests.rs`: 4 tests; independent `reference_is_rolling` via `find` (different mechanism); empty/case/position edges; inert payloads are pure data (`<script>` contains 't' → true, never executed); no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown. MPL-2.0 + changed.

## build_date
- `[DONE] build_date` (queue Q0396 `buildDate`; TODO.md:299); `rewritten-rust/src/zen/about/update_ops.rs`.
- Original observation `src/zen/about/zen-about.js:73`: `` `${buildID.slice(0,4)}-${buildID.slice(4,6)}-${buildID.slice(6,8)}` `` — ISO format from build id like "20261029120000" (doc `:71`).
- `build_date(&str) -> String` slices UTF-16 code units (`encode_utf16`), reproducing JS `slice` clamping exactly (short inputs → empty parts: "2026" → "2026--"). Recorded divergence (out-of-domain): lone surrogates — JS keeps verbatim, `from_utf16_lossy` → U+FFFD. No panic; no `Services.appinfo` access.
- Tests `rewritten-rust/tests/zen_about_build_date_tests.rs`: 4 tests; independent byte-based `reference_build_date` (different mechanism, ASCII vectors); clamping edges ("" → "--", 5/6/7-char inputs); astral-char UTF-16 arithmetic ("😀😀-ab-cd"); hostile inputs sliced as plain data ("; rm -rf /" → "; rm- --rf" formatted, never a command); output ≤ 10 chars.
- Original not run; observation vs inference vs unknown. Test-defect found & fixed during gate: first expectations mixed input prefix with formatted output ("java" vs "java-sc-ri", "; rm" vs "; rm- --rf") — implementation was correct, expectations corrected. MPL-2.0 + changed.

## check_for_updates
- `[DONE] check_for_updates` (queue Q0406 `checkForUpdates`; TODO.md:356); `rewritten-rust/src/zen/about/update_ops.rs`.
- Original observation `src/zen/about/zen-about.js:221-223`: `this.#updater?.check();` — `#updater = null` (`:27`), assigned `new lazy.AppUpdater()` in `#initUpdater()` (`:189`); `?.` is the observed null-guard.
- `check_for_updates(Option<&dyn Fn()>)` — dispatch exactly one `check()` when present, nothing when null; AppUpdater (AUS/network/FFI) outside modeled domain (closure-injection precedent `observe`/`active_when_days`). No DOM, no FFI, no panic.
- Tests `rewritten-rust/tests/zen_about_check_for_updates_tests.rs`: 4 tests; independent `reference_check_for_updates` (counted dispatch); null inert + repeated calls independent (no state/dedup); no string surface (Option<&dyn Fn>); no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; `AppUpdater.check()` internals **not fabricated/not implemented**. MPL-2.0 + changed.

## start_download
- `[DONE] start_download` (queue Q0407 `startDownload`; TODO.md:1601); `rewritten-rust/src/zen/about/update_ops.rs`.
- Original observation `src/zen/about/zen-about.js:225-227`: `this.#updater?.allowUpdateDownload();` — sibling method, same null-guard dispatch contract (`#updater` lifecycle `:27`, `:189`).
- `start_download(Option<&dyn Fn()>)` — one `allowUpdateDownload()` dispatch when present; actual download start (FFI/network) outside modeled domain. Separate original position from `check_for_updates`. No DOM, no FFI, no panic.
- Tests `rewritten-rust/tests/zen_about_start_download_tests.rs`: 4 tests; same rigor as `check_for_updates` (independent counted reference, edges, no string surface); no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; `allowUpdateDownload()` internals **not fabricated/not implemented**. MPL-2.0 + changed.

## promise
- `[DONE] promise` (queue Q0012 `Promise`; TODO.md:1314); `rewritten-rust/src/zen/mods/marketplace.rs`.
- Original observation `src/browser/components/preferences/zen-settings.js:206-221`: `new Promise(resolve => {...})` inside `gZenMarketplaceManager._importThemes()` (`:185`) — canonical name `Promise` covers the JS host built-in constructor call; the unit models ONLY the observed Zen contract: resolve exactly once per event — `change` → `resolve(file)` after `if (timeout) clearTimeout(timeout)` (`:209-211`); 60000 ms timeout (`:219`) → `resolve(null)` + warn "Import timeout reached, aborting."; `cancel` (`:223-226`) → `clearTimeout` ONLY, promise stays pending (recorded observation quirk, not "fixed").
- `promise(FileImportEvent) -> FileImportOutcome { resolution, timeout_cleared }`; `IMPORT_TIMEOUT_MS = 60000`. No JS runtime semantics fabricated: no then/await machinery, no event loop, no timer thread — pure decision per observed event. `event.target.files[0]`, `file.text()`, `JSON.parse`, `window.ZenInstallMod` (`:235-243`) separate positions, not modeled.
- Tests `rewritten-rust/tests/zen_mods_promise_tests.rs`: 5 tests; independent if/else `reference_promise`; timeout constant; enum-only domain — inert payloads not representable; purity/repeatability; no `unwrap`/`expect`.
- Queue caveat (recorded, not dropped): canonical name `Promise` covers 5 original positions — Q0012 zen-settings.js:206 (modeled here), Q0544 `ZenBoostsManager.sys.mjs:990`, Q0546 `ZenBoostsManager.sys.mjs:1026`, Q0931 `ZenFolders.mjs:590`, Q1487 `ZenWindowSync.sys.mjs:1031` (distinct bodies, `new Promise` uses); name-based matching marks all DONE with `equivalence unverified`; the other 4 are rework candidates needing their own units.
- Original not run; observation vs inference vs unknown; the pending-after-cancel quirk recorded as observed, not inferred-away. MPL-2.0 + changed.

## tool_generic_blindness (B004 gate finding — NEW bug class, same category as the cp `#`-eating bug)
- Discovered while wiring B004: `compare_progress.py` `RS_FUNC_RE` (line 22) requires `fn NAME(` immediately after the name — generic functions `fn NAME<T>(` do NOT match. Consequences observed: the pre-existing generic `add_event_listener<T>` (`rewritten-rust/src/zen/common/event_listeners.rs:38`, TODO.md:206 DONE) is invisible to both `compare_progress.py` and `audit_functions.py`, so all 27 `addEventListener` queue rows stayed NOT_STARTED despite the function existing.
- Impact on B004: the first `boost_data<T>` draft would have been invisible too. Workaround chosen WITHOUT touching the tools (user decision on the cp-bug fix remains pending): B004 units are non-generic with type-guaranteed carriers (see `boost_data`, `is_dark_mode`). The pre-existing generic functions (including `common/event_listeners.rs`) remain uncounted — recorded, not dropped; they stay as-is pending the user's tool-fix decision.
- Note: my B004 `add_event_listener` (non-generic, `boosts/share_dialog.rs`) is now visible and name-matches ALL 54 `addEventListener` rows — see its caveat below.

## boost_data
- `[DONE] boost_data` (queue Q0415 `boostData`; TODO.md:290); `rewritten-rust/src/zen/boosts/share_dialog.rs`.
- Original observation `src/zen/boosts/ZenBoostShareDialog.mjs:62-64`: `get boostData() { return this.boost.boostEntry.boostData; }`; argument shape observed in the doc comment `:32` ("The boost: { id, domain, boostEntry }"); leaf member `boostName` observed at `:101`, `:317`, `:323` (spread + override); assignments of `boostEntry.boostData` at `ZenBoostReceiveDialog.mjs:130`, `ZenBoostsEditor.mjs:1479`.
- Carriers `ShareDialogBoost`/`ShareBoostEntry`/`ShareBoostData` hold ONLY observed members (names observed; types recorded as inference); remaining member sets UNKNOWN, not fabricated. Distinct from pre-existing `lib::Boost` ({id,name,data,style}) — different observed shape. `boost_data(&ShareDialogBoost) -> &ShareBoostData`: chain presence type-guaranteed (original has no `?.` guards — JS throws TypeError on absent levels; recorded: absence not representable, no fabricated absence semantics). No DOM, no FFI, no panic.
- Tests `rewritten-rust/tests/zen_boosts_boost_data_tests.rs`: 4 tests; independent `reference_boost_data` (direct chained read); carrier-value edges incl. empty/unicode names; purity; hostile inert `boostName` payloads passthrough as data; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; remaining `boostData` members UNKNOWN, not fabricated/not implemented. MPL-2.0 + changed.

## add_event_listener — pan-block guards (B004, Q0423/Q0424)
- `[DONE] add_event_listener` (queue Q0423 `addEventListener` ZenBoostShareDialog.mjs:264 + Q0424 `:272`; TODO.md:206 was already DONE from an earlier batch — but that earlier unit is the INVISIBLE generic `common/event_listeners.rs` one, see `tool_generic_blindness`); `rewritten-rust/src/zen/boosts/share_dialog.rs`.
- Original observation: `canvas.addEventListener("mousedown", ...)` `:264` with guard `if (event.button !== 0) return;` `:265-267` then `preventDefault()` + drag anchor + `dragging` attribute `:268-270`; `this.doc.addEventListener("mousemove", ...)` `:272` with guard `if (!drag) return;` `:273-275` then view pan + `drawScreenshot()` `:276-279`. Registration shape observed: target + event-type string + handler, no options object, no capture flag. Inference recorded: `MouseEvent.button === 0` = primary button (documented DOM semantics; original only compares to `0`).
- `add_event_listener(DragPointerEvent) -> DragDispatchDisposition`: models the handler guards anchored at the two registration positions (the anonymous arrow bodies are the only behavior tied to them); Proceed side effects (DOM attributes, canvas redraw) not modeled. No DOM, no listener registry, no event loop, no FFI, no panic (enum-only domain).
- Queue caveat (recorded, not dropped — LARGE): canonical name `addEventListener` covers 27 original positions (verified table-row count; `mouseup` registrations `:280`, `:371`, etc.; incl. ambient `.d.ts` declarations Q0390/Q0391 — scope decision pending; the first count of 54 was a grep double-count of table + summary sections); name-based matching marks all 27 rows DONE with `equivalence unverified` after this batch; ONLY the two pan-block guards are modeled here — the other positions are rework candidates needing their own units.
- Tests `rewritten-rust/tests/zen_boosts_add_event_listener_tests.rs`: 4 tests; independent if/else reference; full u16 button domain (0 vs 1 vs MAX); drag presence edges; purity; inert payloads not representable; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; DOM attributes, `preventDefault`, canvas redraw, listener registry not fabricated/not implemented. MPL-2.0 + changed.

## distance
- `[DONE] distance` (queue Q0435 `distance`; TODO.md:527); `rewritten-rust/src/zen/boosts/share_dialog.rs`.
- Original observation `src/zen/boosts/ZenBoostShareDialog.mjs:479-481`: `distance(a, b) { return Math.hypot(a.x - b.x, a.y - b.y); }` — Euclidean distance of signature-drawing points (`.x`/`.y` fields; point type UNKNOWN, modeled as `(f64, f64)`).
- `distance((f64,f64),(f64,f64)) -> f64` = `(a.0-b.0).hypot(a.1-b.1)`. Local probe (no original run): Rust `f64::hypot` — infinity dominates NaN, then NaN propagates, max-magnitude differences yield `inf` (IEEE, no panic). JS `Math.hypot` spec prescribes the same special cases — recorded as inference from language semantics. No DOM, no FFI.
- Tests `rewritten-rust/tests/zen_boosts_distance_tests.rs`: 4 tests; independent sqrt-of-squares reference over moderate vectors; 3-4-5/5-12-13/axis/fractional/negative; symmetry; self-distance 0; extremes panic-free with probed Inf/NaN behavior asserted; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; signature-drawing pipeline not fabricated/not implemented. MPL-2.0 + changed.

## is_dark_mode
- `[DONE] is_dark_mode` (queue Q0441 `isDarkMode` ZenBoostsEditor.mjs:66; TODO.md:931); `rewritten-rust/src/zen/boosts/editor_ops.rs`.
- Original observation `src/zen/boosts/ZenBoostsEditor.mjs:66-68`: `get isDarkMode() { return this.openerWindow.gZenThemePicker.isDarkMode; }` — the editor mirrors the opener window's theme-picker dark state; getter adds no transformation; no `?.` guards (JS would throw on absent chain; recorded: carrier type guarantees the level, no fabricated absence semantics).
- Carrier `OpenerThemePicker { is_dark_mode: bool }` — leaf name observed; bool type recorded as inference (naming convention + sibling position Q1637 returns true/false). `is_dark_mode(&OpenerThemePicker) -> bool`: direct leaf read. No opener-window access, no `gZenThemePicker` global, no DOM, no FFI, no panic.
- Queue caveat (recorded, not dropped): canonical name `isDarkMode` covers 2 original positions — Q0441 (modeled here) + Q1637 `src/zen/spaces/ZenGradientGenerator.mjs:346` (size 13, distinct body with `isPrivateWindow`/`windowSchemeType` switch); name-based matching marks both DONE — Q1637 is a rework candidate needing its own unit.
- Tests `rewritten-rust/tests/zen_boosts_is_dark_mode_tests.rs`: 4 tests; independent direct-read reference; both leaf values; purity/copy-reuse; bool-only domain — inert payloads not representable; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; opener-window/theme-picker access not fabricated/not implemented. MPL-2.0 + changed.

## on_inspector_button_pressed
- `[DONE] on_inspector_button_pressed` (queue Q0466 `onInspectorButtonPressed` ZenBoostsEditor.mjs:641; TODO.md:1155); `rewritten-rust/src/zen/boosts/editor_ops.rs`.
- Original observation `src/zen/boosts/ZenBoostsEditor.mjs:641-643`: `onInspectorButtonPressed() { this.zenBoostsParent.sendQuery("ZenBoost:OpenInspector"); }` — the boosts editor's inspector-button handler; one press performs exactly one query dispatch through `zenBoostsParent` (Boost JSActor parent, doc `:71-75`).
- `on_inspector_button_pressed(send_query: impl FnOnce())`: the actor transport (FFI boundary) and the button element (DOM) are outside the modeled domain — the query dispatch is injected as `impl FnOnce()` (closure-injection precedent: `observe`, `active_when_days`). Exactly-once contract; no dedup, no hidden state. No DOM, no FFI, no command execution, no panic.
- Tests `rewritten-rust/tests/zen_boosts_on_inspector_button_pressed_tests.rs`: 4 tests; independent exactly-once reference; repeated presses independent; behavioral match; `impl FnOnce()` param — inert string payloads (`<script>`, `javascript:`, `; rm -rf /`) not representable as inputs; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; JSActor/query transport not fabricated/not implemented. MPL-2.0 + changed.

## on_close_pressed
- `[DONE] on_close_pressed` (queue Q0502 `onClosePressed` ZenBoostsEditor.mjs:1573; TODO.md:1116); `rewritten-rust/src/zen/boosts/editor_ops.rs`.
- Original observation `src/zen/boosts/ZenBoostsEditor.mjs:1573-1575`: `onClosePressed() { this.editorWindow.close(); }` — doc comment `:1570-1572`: "Handles the close button press by closing the editor window." One close-button press performs exactly one window-close dispatch.
- `on_close_pressed(close_window: impl FnOnce())`: the window object (host boundary) is outside the modeled domain — the close dispatch is injected as `impl FnOnce()` (same precedent as `on_inspector_button_pressed`). Separate original position (different dispatch target and message). No DOM, no FFI, no command execution, no panic.
- Tests `rewritten-rust/tests/zen_boosts_on_close_pressed_tests.rs`: 4 tests; independent exactly-once reference; repeated presses independent; behavioral match; closure param — inert payloads not representable; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; editor-window close not fabricated/not implemented. MPL-2.0 + changed.

## url
- `[DONE] url` (queue Q0537 `URL` ZenBoostsManager.sys.mjs:821; TODO.md:1766); `rewritten-rust/src/zen/boosts/manager_ops.rs`.
- Original observation `src/zen/boosts/ZenBoostsManager.sys.mjs:821-824`: `` return new URL(`https://${domain}/`).host === domain.toLowerCase(); `` inside `try { ... } catch (e) { return false; }` — the WHATWG URL parse result decides the shared-domain validity check.
- `url(domain: &str, parsed_url_host: Option<&str>) -> bool`: owns the observed comparison contract (parsed host == lowercased domain; `None` = the parse threw → `catch` path → `false`). WHATWG URL parsing semantics (IDNA, host normalization, trailing-dot rules) are host-runtime behavior and are NOT reimplemented (no fabricated runtime): the parse result is injected as `Option<&str>`. Recorded inference: in the real flow `domain` arrives constrained by the regex pre-check `/^[a-z0-9.-]{1,253}$/i` (`:817`, separate position, not modeled here), so `to_lowercase` Unicode edge cases are out of domain; Rust `to_lowercase` vs JS `toLowerCase` on ASCII is identical. Queue note: canonical name `URL` covers 1 original position (Q0537). No DOM, no FFI, no panic.
- Tests `rewritten-rust/tests/zen_boosts_url_tests.rs`: 4 tests; independent boolean reference; host equality/lowercasing; `None` = catch path; behavioral match over 8 cases; inert payloads (`<script>`, `javascript:`, `; rm -rf /`) are plain data — no URL construction inside, no fetch/navigation; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; WHATWG URL parser not fabricated/not reimplemented. MPL-2.0 + changed.

## clamp
- `[DONE] clamp` (queue Q0558 `clamp` ZenSelectorComponent.sys.mjs:566; TODO.md:363); `rewritten-rust/src/zen/boosts/selector_ops.rs`.
- Original observation `src/zen/boosts/ZenSelectorComponent.sys.mjs:566-568`: `clamp(x, min, max) { return Math.min(Math.max(x, min), max); }` — doc comment `:560-565`: "A value which always lies between min and max". Parameters are JS `number`s (f64 in Rust).
- `clamp(x, min, max) -> f64` replicates the ES `Math.min`/`Math.max` spec cascades exactly in private `js_max`/`js_min` (NaN propagation and signed-zero pair rules — recorded divergences from Rust's NaN-ignoring `f64::min`/`f64::max`, which is why they are not used directly). Local probe (host-language behavior, NOT an original run): Node v24 `Math.max`/`Math.min` over 17 signed-zero/NaN cases (`max(-0,-5)=-0`, `max(-0,-0)=-0`, `min(+0,+0)=+0`, `min(-0,+0)=-0`, NaN propagation, …) — all match the implemented cascade. No bounds panics (pure f64 comparisons), no overflow (f64), no DOM, no FFI.
- Queue caveat (recorded, not dropped): canonical name `clamp` covers 4 original positions — Q0558 here (the modeled body) + Q1245 `ZenLittleWindow.sys.mjs:27`, Q1268 `ZenLittleWindowChrome.mjs:597`, Q1374 `ZenMigrationUtils.sys.mjs:231` (size=-1, distinct definitions); name-based matching marks all DONE — the other 3 are rework candidates needing their own units.
- Tests `rewritten-rust/tests/zen_boosts_clamp_tests.rs`: 6 tests; independent branch-cascade reference (different code shape); numeric clamping; NaN propagation; signed-zero pairs (probe-pinned); infinities panic-free; 729-case exhaustive equivalence with zero-sign agreement; f64-only domain — string payloads not representable; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; Node probe labeled host-language; selector pipeline not fabricated/not implemented. MPL-2.0 + changed.

## mode
- `[DONE] mode` (queue Q0580 `mode` ZenZapOverlayChild.sys.mjs:51; TODO.md:1049); `rewritten-rust/src/zen/boosts/zap_overlay_ops.rs`.
- Original observation `src/zen/boosts/ZenZapOverlayChild.sys.mjs:51-53`: `get mode() { return this.#mode; }` — the getter mirrors the private field verbatim (no transformation, no guards observed). Field `#mode` declared `:19` (`= "zap"`), assigned `:35`, read `:52`/`:100`; doc `:27-30`: `@param {string} [mode]` — "zap" hides what is picked, "focus" hides everything but what is picked; constructor default `"zap"` (`:31`).
- Carrier `ZapOverlay { mode: String }` — only the observed `#mode` member is carried; the other private members (`#initialized` `:16`, `#selectorComponent` `:18`, `#dissolvePoolSize` `:22`, …) are separate positions, UNKNOWN here, not fabricated. `mode(&ZapOverlay) -> &str`: direct field read; carrier type guarantees the field exists (JS private field always initialized) — no fabricated absence semantics. Queue note: canonical name `mode` covers 1 original position (Q0580). No DOM, no actor, no FFI, no panic.
- Tests `rewritten-rust/tests/zen_boosts_mode_tests.rs`: 4 tests; independent clone-based reference; observed modes ("zap"/"focus"); purity/repeated reads; behavioral match; mode strings are plain data — inert payloads (`<script>`, `javascript:`, `; rm -rf /`) flow out as data only; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; zap-overlay DOM/actor not fabricated/not implemented. MPL-2.0 + changed.

## get_svgurl
- `[DONE] get_svgurl` (queue Q0630 `getSVGURL` ZenEmojiPicker.mjs:301; TODO.md:778); `rewritten-rust/src/zen/common/emoji_ops.rs`.
- Original observation `src/zen/common/emojis/ZenEmojiPicker.mjs:301-303`: `` getSVGURL(icon) { return `chrome://browser/skin/zen-icons/selectable/${icon}`; } `` — a pure template-string builder. Observed call sites (separate positions, not modeled): `:79` `#selectEmoji(this.getSVGURL(...))`, `:199` `` item.style.listStyleImage = `url(${this.getSVGURL(icon)})` ``.
- `get_svgurl(icon: &str) -> String` = `format!("{SELECTABLE_ICON_PREFIX}{icon}")` with const prefix `"chrome://browser/skin/zen-icons/selectable/"`. Verbatim interpolation — NO sanitization added (the original has none; no fabricated validation). Naming note: unit named `get_svgurl`, NOT `get_svg_url` — the project canonical_name convention (TODO.md:778 already lists `get_svgurl`; `canonical_name("getSVGURL") = "get_svgurl"` because the normalizer does not split consecutive capitals `SVGURL`; precedent `to_css_value` ← `toCssValue`). The normalizer quirk is recorded here; fixing `compare_progress.py`/`audit_functions.py` remains the pending user decision (same class as `tool_generic_blindness`). No DOM, no fetch, no navigation, no FFI, no panic.
- Tests `rewritten-rust/tests/zen_common_get_svgurl_tests.rs`: 4 tests; independent push_str-concatenation reference; prefix+interpolation; empty icon + purity; 8-case behavioral match incl. unicode/200-char; inert payloads (`<script>`, `javascript:`, `; rm -rf /`) are plain data — the `chrome://` scheme is a fixed literal, not input-derived; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; emoji-picker panel not fabricated/not implemented. MPL-2.0 + changed.

## send_notify
- `[DONE] send_notify` (queue Q0611 `sendNotify` ZenBoostsChild.sys.mjs:436; TODO.md:1483); `rewritten-rust/src/zen/boosts/child_ops.rs`.
- Original observation `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:436-438`: `sendNotify(topic, msg = null) { this.sendAsyncMessage("ZenBoost:Notify", { topic, msg }); }` — the actor's notify dispatch: wraps `topic`+`msg` (JS default `null`) into `{ topic, msg }` under the fixed message name `"ZenBoost:Notify"`. Observed call sites: `:230`/`:231` one-arg (→ `msg = null`), `:315` two-arg (`"onenable"`).
- `send_notify(topic, msg: Option<&str>, send_async_message: impl FnOnce(&str, NotifyPayload))`: the transport `sendAsyncMessage` is an actor-base-class method (FFI boundary, NOT defined in this file) — outside the modeled domain, injected as `impl FnOnce` (closure-injection precedent: `observe`, `on_inspector_button_pressed`). `NotifyPayload<'a> { topic: &'a str, msg: Option<&'a str> }` carries ONLY the two observed fields. JS default `msg = null` ≙ `None`. Exactly-one-dispatch contract; no dedup, no hidden state. No DOM, no FFI, no command execution, no panic. Queue note: canonical name `sendNotify` covers 1 original position (Q0611).
- Tests `rewritten-rust/tests/zen_boosts_send_notify_tests.rs`: 4 tests; independent returned-tuple reference; fixed name + payload + `None` default; repeated dispatches independent; 6-case behavioral match; owned captures (injected transport's argument lifetimes are universally quantified — borrowed args cannot be stored outside the closure; recorded as a language constraint, not a model limit); inert payloads are plain data; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; actor message transport not fabricated/not implemented. MPL-2.0 + changed.

## on_picker_selection
- `[DONE] on_picker_selection` (queue Q0602 `onPickerSelection` ZenBoostsChild.sys.mjs:318; TODO.md:1174); `rewritten-rust/src/zen/boosts/child_ops.rs`.
- Original observation `src/zen/boosts/actors/ZenBoostsChild.sys.mjs:318-320`: `onPickerSelection(cssSelector) { this.sendNotify("selector-picker-picked", cssSelector); }` — the picker-selection handler: one selection performs exactly one `sendNotify` with fixed topic `"selector-picker-picked"` and the selected selector as `msg`. Bound as callback at `:309` (`this.onPickerSelection.bind(this)`).
- `on_picker_selection(css_selector: &str, send_notify_dispatch: impl FnOnce(&str, Option<&str>))`: the `sendNotify` dependency is injected (it is itself a modeled unit — `send_notify` — but the actor method call site is a dependency injection, closure-injection precedent). No selector validation added (the original has none). No DOM, no FFI, no command execution, no panic. Queue note: canonical name `onPickerSelection` covers 1 original position (Q0602).
- Tests `rewritten-rust/tests/zen_boosts_on_picker_selection_tests.rs`: 4 tests; independent returned-tuple reference (owned msg); fixed topic + `Some(selector)`; empty selector passthrough + repeated selections independent; 7-case behavioral match incl. unicode; inert payloads are plain data — no querySelector inside; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; picker DOM not fabricated/not implemented. MPL-2.0 + changed.

## handle_select_component_select
- `[DONE] handle_select_component_select` (queue Q0583 `handleSelectComponentSelect` ZenZapOverlayChild.sys.mjs:99; TODO.md:823); `rewritten-rust/src/zen/boosts/zap_overlay_ops.rs`.
- Original observation `src/zen/boosts/ZenZapOverlayChild.sys.mjs:99-101`: `handleSelectComponentSelect(cssSelector) { this.#handleZap(cssSelector, this.#mode); }` — doc `:95-98`: "Handles the onSelect callback from the SelectComponent". One select callback → exactly one `#handleZap` dispatch forwarding the selector and the overlay's CURRENT mode (`this.#mode` — the same private field the `mode` getter mirrors). Bound at `:41`.
- Private `#handleZap` (`:116+`, dissolve/prefs/Services body) is NOT a separate queue position (private `#`-methods are not captured by the audit — B006 decision) and is a complex separate concern: injected as `impl FnOnce(&str, &str)`; no part of its body fabricated here. Current mode read from the `ZapOverlay` carrier (faithful to `this.#mode`). No DOM, no actor, no FFI, no command execution, no panic. Queue note: canonical name `handleSelectComponentSelect` covers 1 original position (Q0583).
- Tests `rewritten-rust/tests/zen_boosts_handle_select_component_select_tests.rs`: 4 tests; independent clone-based reference; (selector, mode) forwarded in order; both observed modes + empty selector + repeats; 20-case behavioral match; carrier untouched; inert payloads are plain data; no `unwrap`/`expect`.
- Original not run; observation vs inference vs unknown; dissolve pipeline/prefs not fabricated/not implemented. MPL-2.0 + changed.


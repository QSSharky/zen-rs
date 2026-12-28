// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.
use crate::zen::library::ZenLibrary;
use crate::zen::library::ZenLibrarySection;
use std::collections::HashMap;

pub struct ZenLibraryDragAndDrop {
    pub section: Box<dyn ZenLibrarySection>,
    pub target: Option<DropTarget>,
    pub highlighted_label: Option<String>,
    pub drag_image_space: Option<String>,
}

pub struct DropTarget {
    pub element: String,
    pub drop_before: bool,
    pub into_folder: bool,
}

impl ZenLibraryDragAndDrop {
    pub fn new(section: Box<dyn ZenLibrarySection>) -> Self {
        Self {
            section,
            target: None,
            highlighted_label: None,
            drag_image_space: None,
        }
    }

    pub fn target_for_drop(&self, element: &str) -> String {
        // Mocked
        element.to_string()
    }

    pub fn dragged_item(&self, _event: &str) -> Option<String> {
        // Mocked
        None
    }

    pub fn start_tab_drag(&mut self, _event: &str, _copy: &str) {
        // Mocked
    }

    pub fn style_drag_image(&self, _strip: &str, _uuid: Option<String>) {
        // Mocked
    }

    pub fn update_drag_image_space(&mut self, _event: &str) {
        // Mocked
    }

    pub fn handle_drop(&mut self, _event: &str) {
        // Mocked
    }

    pub fn clear_drag_over_visuals(&mut self, _options: Option<&str>) {
        // Mocked
    }

    pub fn pinned_at(&self, _event: &str) -> bool {
        false
    }

    pub fn update_drop_target(&mut self, _event: &str, _item: &str) {
        // Mocked
    }

    pub fn _handle_drop_create_split(&self, _event: &str, _options: &str) -> bool {
        false
    }

    pub fn _handle_tab_drag_over_to_split(&self, _event: &str) {
        // Mocked
    }

    pub fn _place_drop_indicator(&self, _strip: &str, _offset: f32) {
        // Mocked
    }
}

/// Clean-room port: Landing support (`get landingSupported()`, `src/zen/library/ZenLibraryDragAndDrop.mjs:206-208`, Q1405)
/// details: archive/FUNCTIONS_modules_early_B005-B027.md.
#[must_use]
pub fn landing_supported(platform: &str, reduce_motion: bool) -> bool {
    platform == "macosx" && !reduce_motion
}

// === B265: ZenLibraryDragAndDrop six-pack (Q1396/Q1397/Q1400/Q1402/Q1406/Q1410) ===
// Структурные mock-заглушки is_split_view_label/moving_elements/handle_dragover/
// handle_dragleave/land ЗАМЕНЕНЫ реальными портами (паттерн B264: аудит считал их
// R3-stub «counterparts are mocked/no-op/trivial stubs»); остальные mock-методы
// struct-каркаса (dragged_item/update_drag_image_space/update_drop_target/
// handle_drop/pinned_at/clear_drag_over_visuals/...) ОСТАЮТСЯ — их строки
// dom=yes либо вне срез B265.

/// Clean-room port: `#isSplitViewLabel` (`src/zen/library/ZenLibraryDragAndDrop.mjs:39-44`, Q1396).
/// Зеркало: `gBrowser.isTabGroupLabel(item) && !!item.group?.hasAttribute("split-view-group")`.
/// Швы: host-предикат метки + host-аксессор атрибута split-view-group (`?.` — отсутствие
/// group даёт false на стороне шва). Квирк: `!!` в JS — приведение к boolean; швы уже
/// возвращают bool. Короткое замыкание `&&` сохранено (порядок: метка, затем attr).
#[must_use]
pub fn is_split_view_label(
    item: &str,
    is_tab_group_label: impl FnOnce(&str) -> bool,
    split_view_group_attr: impl FnOnce(&str) -> bool,
) -> bool {
    is_tab_group_label(item) && split_view_group_attr(item)
}

/// Clean-room port: `#movingElements` (`src/zen/library/ZenLibraryDragAndDrop.mjs:53-58`, Q1397).
/// Зеркало: `item._dragData?.movingTabs ?? [item]` затем map `isTabGroupLabel(element) ?
/// element.group : element`. Нога None -> `[item]` (`??` — только nullish; пустой массив
/// ИСТИННО и не nullish — проходит как есть, широта falsy 0/""/false записана — SQ7-класс
/// B263). Квирк: в JS `element.group` теоретически undefined; host-шов предполагает
/// наличие (isTabGroupLabel => group). Порядок map сохранён.
#[must_use]
pub fn moving_elements(
    item: &str,
    moving_tabs: Option<Vec<String>>,
    is_tab_group_label: impl Fn(&str) -> bool,
    element_group: impl Fn(&str) -> String,
) -> Vec<String> {
    let moving = moving_tabs.unwrap_or_else(|| vec![item.to_string()]);
    moving
        .into_iter()
        .map(|element| {
            if is_tab_group_label(&element) {
                element_group(&element)
            } else {
                element
            }
        })
        .collect()
}

/// Clean-room port: `handle_dragover` (`src/zen/library/ZenLibraryDragAndDrop.mjs:98-109`, Q1400).
/// Зеркало: `#draggedItem` early-return, затем DOM-эффекты и три помощника.
/// DOM-эффекты :103-105 ЗАПИСАНЫ НЕ фабрикованы: `event.preventDefault()`,
/// `event.stopPropagation()`, `event.dataTransfer.dropEffect = "move"` — хост-объект
/// события. `dragged_item` — host pre-read `#draggedItem` (Q1395 — dom=yes, mock остаётся).
/// Коллизия канон-имени: Q1040 (ZenDragAndDrop.js:704 — override родителя, NS) vs Q1400
/// (этот порт) — атрибуция через цитату файла-строки + import-path affinity (прецедент B263 R4a).
pub fn handle_dragover(
    dragged_item: Option<String>,
    update_drag_image_space: impl FnOnce(),
    handle_tab_drag_over_to_split: impl FnOnce(),
    update_drop_target: impl FnOnce(&str),
) {
    let item = match dragged_item {
        Some(item) => item,
        None => return,
    };
    update_drag_image_space();
    handle_tab_drag_over_to_split();
    update_drop_target(&item);
}

/// Clean-room port: `handle_dragleave` (`src/zen/library/ZenLibraryDragAndDrop.mjs:128-132`, Q1402).
/// Зеркало: `if (!event.currentTarget.contains(event.relatedTarget)) { this.clearDragOverVisuals(); }`.
/// Шов: DOM-контейнер-проверка `currentTarget.contains(relatedTarget)` на стороне хоста;
/// отрицание сохранено.
pub fn handle_dragleave(
    current_target_contains_related: impl FnOnce() -> bool,
    clear_drag_over_visuals: impl FnOnce(),
) {
    if !current_target_contains_related() {
        clear_drag_over_visuals();
    }
}

/// Clean-room port: `#land` (`src/zen/library/ZenLibraryDragAndDrop.mjs:215-226`, Q1406).
/// Зеркало: врата `#landingSupported` (:216-218 — in-module компиляция `landing_supported`
/// Q1405, `platform === "macosx" && !gReduceMotion`), затем `beginTabLanding(tab)`;
/// при копии — `_landDragImageOnElements([copy], new Map([[copy, placeBefore]]))`
/// (:221-224): массив из одной копии + пара (копия, placeBefore). `place_before` —
/// строка|null (:212): нога None сохраняется в паре. Шов `_landDragImageOnElements`
/// принимает Rust-форму (Vec + Vec пар); обёртка в JS-массив/Map — на стороне хоста.
pub fn land(
    platform: &str,
    reduce_motion: bool,
    tab: &str,
    place_before: Option<String>,
    begin_tab_landing: impl FnOnce(&str) -> Option<String>,
    land_drag_image_on_elements: impl FnOnce(Vec<String>, Vec<(String, Option<String>)>),
) {
    if !landing_supported(platform, reduce_motion) {
        return;
    }
    if let Some(copy) = begin_tab_landing(tab) {
        land_drag_image_on_elements(vec![copy.clone()], vec![(copy, place_before)]);
    }
}

/// VERBATIM inset (`src/zen/library/ZenLibraryDragAndDrop.mjs:357` — `const inset = 14`).
const PLACE_INDICATOR_INSET: f64 = 14.0;

/// Carrier payload `_placeDropIndicator` (`src/zen/library/ZenLibraryDragAndDrop.mjs:358-363`).
#[derive(Clone)]
pub struct DropIndicatorPlacement {
    pub parent: String,
    pub left: f64,
    pub width: f64,
    pub top: f64,
}

/// Clean-room port: `#placeIndicatorIn` (`src/zen/library/ZenLibraryDragAndDrop.mjs:356-364`, Q1410).
/// Зеркало: `inset = 14` (VERBATIM); `_placeDropIndicator({ parent: strip, left: inset,
/// width: strip.getBoundingClientRect().width - 2 * inset, top: offset + strip.scrollTop })`.
/// Квирки: отрицательная ширина проходит как есть (rect < 2*inset — вне реалистичного
/// домена, записано); f64 — JS-числа (getBoundingClientRect/scrollTop). Шов
/// `_placeDropIndicator` — метод родителя (mock struct-каркаса остаётся).
pub fn place_indicator_in(
    strip: &str,
    offset: f64,
    strip_width: f64,
    strip_scroll_top: f64,
    place_drop_indicator: impl FnOnce(DropIndicatorPlacement),
) {
    let inset = PLACE_INDICATOR_INSET;
    place_drop_indicator(DropIndicatorPlacement {
        parent: strip.to_string(),
        left: inset,
        width: strip_width - 2.0 * inset,
        top: offset + strip_scroll_top,
    });
}

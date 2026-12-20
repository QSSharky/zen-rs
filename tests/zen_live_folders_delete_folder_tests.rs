// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
//! B401 tests — `delete_folder` (Q1853, ZenLiveFoldersManager-триаж).
//! JS ground truth: probe b401_probe.js 43/43 (DF1–DF9).
//! Flat-путь (имя уникально repo-wide).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use rewritten_rust::zen::live_folders::{
    delete_folder, LiveFolder, LiveFolderState, ZenLiveFoldersManager,
};

fn folder(id: &str, type_: &str) -> LiveFolder {
    LiveFolder {
        id: id.to_string(),
        type_: type_.to_string(),
        state: LiveFolderState {
            interval: 0,
            last_fetched: 0,
            options: HashMap::new(),
            last_error_id: None,
        },
        tabs_state: Vec::new(),
        manager: Arc::new(ZenLiveFoldersManager::new()),
    }
}

fn map_with(ids: &[&str]) -> HashMap<String, LiveFolder> {
    ids.iter()
        .map(|id| ((*id).to_string(), folder(id, "github")))
        .collect()
}

#[test]
fn df1_missing_id_returns_false_and_every_seam_stays_silent() {
    // JS :403-405 — absent folder → false; ВСЕ швы ×0 (DF1).
    let mut map = map_with(&["a"]);
    let mut dismissed = HashSet::from(["a:x".to_string()]);
    let stop = Cell::new(0usize);
    let get_folder = Cell::new(0usize);
    let folder_delete = Cell::new(0usize);
    let save = Cell::new(0usize);
    let r = delete_folder(
        &mut map,
        &mut dismissed,
        "missing",
        true,
        |_| stop.set(stop.get() + 1),
        |_| {
            get_folder.set(get_folder.get() + 1);
            Some(1)
        },
        |_| folder_delete.set(folder_delete.get() + 1),
        || save.set(save.get() + 1),
    );
    assert!(!r, "отсутствующий id → false");
    assert_eq!(
        (
            stop.get(),
            get_folder.get(),
            folder_delete.get(),
            save.get()
        ),
        (0, 0, 0, 0)
    );
    assert!(dismissed.contains("a:x"), "dismissed не тронут");
    assert!(map.contains_key("a"), "карта не тронута");
}

#[test]
fn df2_happy_path_removes_stops_deletes_and_saves() {
    // JS :407-427 — полный путь: true + stop ×1 + folder_delete ×1
    // + save ×1 + карта пуста (DF2).
    let mut map = map_with(&["a"]);
    let mut dismissed = HashSet::new();
    let stop = Cell::new(0usize);
    let folder_delete = Cell::new(0usize);
    let save = Cell::new(0usize);
    let r = delete_folder(
        &mut map,
        &mut dismissed,
        "a",
        true,
        |_| stop.set(stop.get() + 1),
        |_| Some(7),
        |_| folder_delete.set(folder_delete.get() + 1),
        || save.set(save.get() + 1),
    );
    assert!(r);
    assert!(!map.contains_key("a"), "карта пуста после delete");
    assert_eq!((stop.get(), folder_delete.get(), save.get()), (1, 1, 1));
}

#[test]
fn df3_delete_folder_false_skips_both_folder_legs() {
    // JS :419-424 — deleteFolder=false: folder-ноги ×0, остальные
    // ×1, true (DF3).
    let mut map = map_with(&["a"]);
    let mut dismissed = HashSet::new();
    let stop = Cell::new(0usize);
    let get_folder = Cell::new(0usize);
    let folder_delete = Cell::new(0usize);
    let save = Cell::new(0usize);
    let r = delete_folder(
        &mut map,
        &mut dismissed,
        "a",
        false,
        |_| stop.set(stop.get() + 1),
        |_| {
            get_folder.set(get_folder.get() + 1);
            Some(7)
        },
        |_| folder_delete.set(folder_delete.get() + 1),
        || save.set(save.get() + 1),
    );
    assert!(r);
    assert_eq!(
        (
            stop.get(),
            get_folder.get(),
            folder_delete.get(),
            save.get()
        ),
        (1, 0, 0, 1)
    );
}

#[test]
fn df4_folder_none_skips_folder_delete_but_still_saves() {
    // JS :421 — folder null → folder_delete ×0; save ×1; true (DF4).
    let mut map = map_with(&["a"]);
    let mut dismissed = HashSet::new();
    let folder_delete = Cell::new(0usize);
    let save = Cell::new(0usize);
    let r = delete_folder(
        &mut map,
        &mut dismissed,
        "a",
        true,
        |_| {},
        |_| None,
        |_| folder_delete.set(folder_delete.get() + 1),
        || save.set(save.get() + 1),
    );
    assert!(r);
    assert_eq!(folder_delete.get(), 0);
    assert_eq!(save.get(), 1);
}

#[test]
fn df5_prefix_filter_removes_only_matching_items() {
    // JS :410-417 — префикс `${id}:` фильтрует dismissedItems (DF5).
    let mut map = map_with(&["a"]);
    let mut dismissed = HashSet::from([
        "a:x".to_string(),
        "a:y".to_string(),
        "b:z".to_string(),
        "plain".to_string(),
    ]);
    delete_folder(
        &mut map,
        &mut dismissed,
        "a",
        false,
        |_| {},
        |_| None,
        |_| {},
        || {},
    );
    assert!(!dismissed.contains("a:x"));
    assert!(!dismissed.contains("a:y"));
    assert!(dismissed.contains("b:z"));
    assert!(dismissed.contains("plain"));
    assert_eq!(dismissed.len(), 2);
}

#[test]
fn df6_prefix_is_exact_a_does_not_touch_ab() {
    // DF6 — префикс ТОЧЕН: id="a" (префикс "a:") НЕ трогает "ab:x".
    let mut map = map_with(&["a", "ab"]);
    let mut dismissed = HashSet::from(["ab:x".to_string(), "a:y".to_string()]);
    delete_folder(
        &mut map,
        &mut dismissed,
        "a",
        false,
        |_| {},
        |_| None,
        |_| {},
        || {},
    );
    assert!(dismissed.contains("ab:x"), "«ab:x» цел — префикс точен");
    assert!(!dismissed.contains("a:y"), "«a:y» удалён");
}

#[test]
fn df7_order_stop_then_map_delete_then_folder_then_save() {
    // JS :407→:408→:419-424→:426 — порядок швов (DF7/PF7): stop ПРИ
    // карте (объект ещё в мапе), folder-ноги ПОСЛЕ map-delete.
    let mut map = map_with(&["a"]);
    let mut dismissed = HashSet::new();
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let l1 = Rc::clone(&log);
    let l2 = Rc::clone(&log);
    let l3 = Rc::clone(&log);
    let l4 = Rc::clone(&log);
    let r = delete_folder(
        &mut map,
        &mut dismissed,
        "a",
        true,
        move |_| l1.borrow_mut().push("stop".to_string()),
        move |_| {
            l2.borrow_mut().push("get_folder".to_string());
            Some(7)
        },
        move |_| l3.borrow_mut().push("folder_delete".to_string()),
        move || l4.borrow_mut().push("save_state".to_string()),
    );
    assert!(r);
    assert_eq!(
        log.borrow().as_slice(),
        ["stop", "get_folder", "folder_delete", "save_state"]
    );
}

#[test]
fn df8_save_state_fires_exactly_once_on_the_happy_path() {
    // JS :426 — saveState РОВНО один вызов (DF8).
    let mut map = map_with(&["a"]);
    let mut dismissed = HashSet::new();
    let save = Cell::new(0usize);
    delete_folder(
        &mut map,
        &mut dismissed,
        "a",
        true,
        |_| {},
        |_| Some(7),
        |_| {},
        || save.set(save.get() + 1),
    );
    assert_eq!(save.get(), 1);
}

#[test]
fn df9_empty_map_returns_false_and_keeps_dismissed() {
    // DF9 — пустая карта: false, dismissed цел.
    let mut map: HashMap<String, LiveFolder> = HashMap::new();
    let mut dismissed = HashSet::from(["x".to_string()]);
    let r = delete_folder(
        &mut map,
        &mut dismissed,
        "any",
        true,
        |_| {},
        |_| Some(1),
        |_| {},
        || {},
    );
    assert!(!r);
    assert!(dismissed.contains("x"));
}

#[test]
fn df10_stop_sees_the_folder_object_with_the_matching_id() {
    // JS :407 — stop вызывается НА объекте liveFolder (DF10): шов
    // видит объект с верным id.
    let mut map = map_with(&["a"]);
    let mut dismissed = HashSet::new();
    let seen = RefCell::new(Vec::<String>::new());
    delete_folder(
        &mut map,
        &mut dismissed,
        "a",
        false,
        |lf| seen.borrow_mut().push(lf.id.clone()),
        |_| None,
        |_| {},
        || {},
    );
    assert_eq!(seen.borrow().as_slice(), ["a"]);
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
//! B401 tests — `save_state` (Q1864, ZenLiveFoldersManager-триаж).
//! JS ground truth: probe b401_probe.js 43/43 (SS1–SS15).
//! Flat-путь (имя уникально repo-wide; стаб-METHOD `save_state` в
//! lib.rs не коллидирует — методы не в glob-пространстве).
//!
//! Квирк-оговорка: JS Map итерируется в insertion-order, Rust
//! HashMap — НЕДЕТЕРМИНИРОВАН. Тесты с двумя+ folder'ами
//! утверждаются БЕЗ учёта порядка записи (поиск по id); partial
//! side-effect пина SS4 (JS) порядко-зависим — здесь пинится
//! инвариант (одиночный folder + None-шов).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use rewritten_rust::zen::live_folders::{
    save_state, LiveFolder, LiveFolderState, SaveStateRecord, TabsState, ZenLiveFoldersManager,
};

const ITEM_ID: &str = "zen-live-folder-item-id";
const SUBLABEL: &str = "zen-show-sublabel";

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

fn map_with(pairs: &[(&str, &str)]) -> HashMap<String, LiveFolder> {
    pairs
        .iter()
        .map(|(id, t)| ((*id).to_string(), folder(id, t)))
        .collect()
}

/// Шов `get_attribute` из specs-таблицы: `(tab, attr, значение)`;
/// нет записи — getAttribute null (None).
fn attr_seam(
    specs: Vec<(u64, &'static str, Option<&'static str>)>,
) -> impl Fn(u64, &str) -> Option<String> {
    move |tab, attr| {
        specs
            .iter()
            .find(|(t, a, _)| *t == tab && *a == attr)
            .and_then(|(_, _, v)| v.map(str::to_string))
    }
}

type Wrote = RefCell<Vec<(Vec<SaveStateRecord>, bool)>>;

#[test]
fn ss1_not_initialized_early_return() {
    // JS :636-638 — !isInitialized → ранний возврат: write ×0,
    // tabsState НЕ записан (SS1).
    let mut map = map_with(&[("a", "github")]);
    let dismissed = HashSet::new();
    let wrote: Wrote = RefCell::new(Vec::new());
    let gf = |id: &str| -> Option<u64> {
        if id == "a" {
            Some(1)
        } else {
            None
        }
    };
    let gt = |_h: u64| vec![10u64];
    let ga = attr_seam(vec![(10, ITEM_ID, Some("i1"))]);
    let ser = |_lf: &LiveFolder| 42u64;
    let w = &wrote;
    save_state(
        false,
        true,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga,
        &ser,
        move |recs, soon| w.borrow_mut().push((recs, soon)),
    );
    assert!(wrote.borrow().is_empty(), "write ×0 при !isInitialized");
    assert!(
        map.get("a").expect("folder a").tabs_state.is_empty(),
        "tabsState не записан"
    );
}

#[test]
fn ss2_empty_map_writes_empty_records_with_soon_true() {
    // JS :640-678 — пустая карта → write([], soon) (SS2).
    let mut map: HashMap<String, LiveFolder> = HashMap::new();
    let dismissed = HashSet::new();
    let wrote: Wrote = RefCell::new(Vec::new());
    let gf = |_id: &str| None;
    let gt = |_h: u64| Vec::new();
    let ga = |_t: u64, _a: &str| None;
    let ser = |_lf: &LiveFolder| 0u64;
    let w = &wrote;
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga,
        &ser,
        move |recs, soon| w.borrow_mut().push((recs, soon)),
    );
    let writes = wrote.borrow();
    assert_eq!(writes.len(), 1);
    assert!(writes[0].0.is_empty(), "data пуст");
    assert!(writes[0].1, "soon=true (default host-resolved)");
}

#[test]
fn ss3_happy_path_record_fields_and_skip() {
    // JS :641-675 — полный record + skip таба без item-id (SS3).
    let mut map = map_with(&[("a", "github")]);
    let dismissed = HashSet::from(["a:x".to_string(), "b:y".to_string()]);
    let wrote: Wrote = RefCell::new(Vec::new());
    let gf = |id: &str| -> Option<u64> {
        if id == "a" {
            Some(1)
        } else {
            None
        }
    };
    let gt = |_h: u64| vec![10u64, 11u64];
    let ga = attr_seam(vec![
        (10, ITEM_ID, Some("item-1")),
        (10, SUBLABEL, Some("label-1")),
        (11, ITEM_ID, None), // нет item-id → skip
    ]);
    let ser = |_lf: &LiveFolder| 42u64;
    let w = &wrote;
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga,
        &ser,
        move |recs, soon| w.borrow_mut().push((recs, soon)),
    );
    let writes = wrote.borrow();
    assert_eq!(writes.len(), 1);
    assert_eq!(writes[0].0.len(), 1);
    let rec = &writes[0].0[0];
    assert_eq!(rec.id, "a");
    assert_eq!(rec.type_, "github");
    assert_eq!(rec.data, 42);
    assert_eq!(rec.dismissed_items, ["a:x"], "prefix-фильтр per-id");
    assert_eq!(
        rec.tabs_state,
        [TabsState {
            item_id: "item-1".to_string(),
            label: Some("label-1".to_string()),
        }],
        "таб без item-id пропущен"
    );
    assert!(writes[0].1);
}

#[test]
fn ss4_folder_none_aborts_the_entire_save_before_tabs() {
    // JS :648-651 — folder null → ВЕСЬ save отменён: write ×0,
    // get_tabs ×0 (аборт ДО tabs-извлечения). Partial side-effect
    // пина SS4 (JS) порядко-зависим — здесь одиночный folder.
    let mut map = map_with(&[("a", "github")]);
    let dismissed = HashSet::new();
    let wrote: Wrote = RefCell::new(Vec::new());
    let tabs_calls = Cell::new(0usize);
    let gf = |_id: &str| None;
    let gt = |_h: u64| {
        tabs_calls.set(tabs_calls.get() + 1);
        vec![10u64]
    };
    let ga = attr_seam(vec![(10, ITEM_ID, Some("i1"))]);
    let ser = |_lf: &LiveFolder| 42u64;
    let w = &wrote;
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga,
        &ser,
        move |recs, soon| w.borrow_mut().push((recs, soon)),
    );
    assert!(wrote.borrow().is_empty(), "write ×0 — data отброшена");
    assert_eq!(tabs_calls.get(), 0, "аборт ДО tabs-loop");
    assert!(
        map.get("a").expect("folder a").tabs_state.is_empty(),
        "tabsState не записан"
    );
}

#[test]
fn ss5_empty_item_id_is_falsy_skip_and_sublabel_not_read() {
    // JS :656-658 — itemId "" (falsy) → skip; sublabel для
    // пропущенного таба НЕ читается (порядок наблюдаем) (SS6).
    let mut map = map_with(&[("a", "github")]);
    let dismissed = HashSet::new();
    let wrote: Wrote = RefCell::new(Vec::new());
    let gf = |id: &str| -> Option<u64> {
        if id == "a" {
            Some(1)
        } else {
            None
        }
    };
    let gt = |_h: u64| vec![10u64, 11u64];
    let sublabel_reads = Cell::new(0usize);
    let ga_specs = vec![
        (10, ITEM_ID, Some("")), // пустая строка = falsy
        (10, SUBLABEL, Some("never")),
        (11, ITEM_ID, Some("item-2")),
    ];
    let ga = attr_seam(ga_specs);
    // Обёртка: считываем sublabel-обращения по табу 10.
    let ga_counting = |tab: u64, attr: &str| -> Option<String> {
        if tab == 10 && attr == SUBLABEL {
            sublabel_reads.set(sublabel_reads.get() + 1);
        }
        ga(tab, attr)
    };
    let ser = |_lf: &LiveFolder| 7u64;
    let w = &wrote;
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga_counting,
        &ser,
        move |recs, soon| w.borrow_mut().push((recs, soon)),
    );
    assert_eq!(
        sublabel_reads.get(),
        0,
        "sublabel пропущенного таба не читался"
    );
    let rec = &wrote.borrow()[0].0[0];
    assert_eq!(
        rec.tabs_state,
        [TabsState {
            item_id: "item-2".to_string(),
            label: None,
        }],
        "таб с пустым item-id пропущен"
    );
}

#[test]
fn ss6_label_null_preserved_as_none() {
    // JS :662 — getAttribute null → None (НЕ пустая строка) (SS7).
    let mut map = map_with(&[("a", "github")]);
    let dismissed = HashSet::new();
    let wrote: Wrote = RefCell::new(Vec::new());
    let gf = |id: &str| -> Option<u64> {
        if id == "a" {
            Some(1)
        } else {
            None
        }
    };
    let gt = |_h: u64| vec![10u64];
    // Таб с item-id, БЕЗ sublabel-атрибута.
    let ga = attr_seam(vec![(10, ITEM_ID, Some("i1"))]);
    let ser = |_lf: &LiveFolder| 7u64;
    let w = &wrote;
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga,
        &ser,
        move |recs, soon| w.borrow_mut().push((recs, soon)),
    );
    let rec = &wrote.borrow()[0].0[0];
    assert_eq!(
        rec.tabs_state,
        [TabsState {
            item_id: "i1".to_string(),
            label: None,
        }],
        "label — None, не Some(\"\")"
    );
}

#[test]
fn ss7_tabs_state_writeback_value_equals_record() {
    // JS :667 — liveFolder.tabsState = tabsState ДО record push.
    // Value-эквивалентность (identity-дивергенция — клон, квирк SS8).
    let mut map = map_with(&[("a", "github")]);
    let dismissed = HashSet::new();
    let wrote: Wrote = RefCell::new(Vec::new());
    let gf = |id: &str| -> Option<u64> {
        if id == "a" {
            Some(1)
        } else {
            None
        }
    };
    let gt = |_h: u64| vec![10u64];
    let ga = attr_seam(vec![(10, ITEM_ID, Some("i1"))]);
    let ser = |_lf: &LiveFolder| 7u64;
    let w = &wrote;
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga,
        &ser,
        move |recs, soon| w.borrow_mut().push((recs, soon)),
    );
    let rec = wrote.borrow()[0].0[0].clone();
    let written_back = &map.get("a").expect("folder a").tabs_state;
    assert_eq!(
        *written_back, rec.tabs_state,
        "write-back == record (value)"
    );
    assert!(!written_back.is_empty());
}

#[test]
fn ss8_dismissed_prefix_filter_per_id() {
    // JS :643-645 — фильтр per-id; порядок записей НЕ детерминирован
    // (HashMap) — поиск по id (SS9).
    let mut map = map_with(&[("a", "github"), ("b", "rss")]);
    let dismissed = HashSet::from(["a:1".to_string(), "b:2".to_string(), "c:3".to_string()]);
    let wrote: Wrote = RefCell::new(Vec::new());
    let gf = |id: &str| -> Option<u64> {
        if id == "a" || id == "b" {
            Some(1)
        } else {
            None
        }
    };
    let gt = |_h: u64| Vec::new();
    let ga = |_t: u64, _a: &str| None;
    let ser = |_lf: &LiveFolder| 0u64;
    let w = &wrote;
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga,
        &ser,
        move |recs, soon| w.borrow_mut().push((recs, soon)),
    );
    let recs = &wrote.borrow()[0].0;
    assert_eq!(recs.len(), 2);
    let rec_a = recs.iter().find(|r| r.id == "a").expect("record a");
    let rec_b = recs.iter().find(|r| r.id == "b").expect("record b");
    assert_eq!(rec_a.dismissed_items, ["a:1"]);
    assert_eq!(rec_b.dismissed_items, ["b:2"]);
    assert_eq!(rec_a.type_, "github");
    assert_eq!(rec_b.type_, "rss", "type_ — per-instance поле (квирк SS12)");
}

#[test]
fn ss9_soon_flag_rides_to_the_write_seam() {
    // JS :678 — soon host-resolved: false → write(data, false);
    // true → write(data, true) (SS10/SS10b).
    for soon in [false, true] {
        let mut map: HashMap<String, LiveFolder> = HashMap::new();
        let dismissed = HashSet::new();
        let wrote: Wrote = RefCell::new(Vec::new());
        let gf = |_id: &str| None;
        let gt = |_h: u64| Vec::new();
        let ga = |_t: u64, _a: &str| None;
        let ser = |_lf: &LiveFolder| 0u64;
        let w = &wrote;
        save_state(
            true,
            soon,
            &mut map,
            &dismissed,
            &gf,
            &gt,
            &ga,
            &ser,
            move |recs, s| w.borrow_mut().push((recs, s)),
        );
        assert_eq!(wrote.borrow()[0].1, soon, "soon проехал в шов");
    }
}

#[test]
fn ss10_serialize_once_per_folder() {
    // JS :672 — serialize РОВНО по разу на folder (SS13).
    let mut map = map_with(&[("a", "github"), ("b", "rss")]);
    let dismissed = HashSet::new();
    let wrote: Wrote = RefCell::new(Vec::new());
    let gf = |id: &str| -> Option<u64> {
        if id == "a" || id == "b" {
            Some(1)
        } else {
            None
        }
    };
    let gt = |_h: u64| Vec::new();
    let ga = |_t: u64, _a: &str| None;
    let ser_calls = Cell::new(0usize);
    let ser = |_lf: &LiveFolder| {
        ser_calls.set(ser_calls.get() + 1);
        0u64
    };
    let w = &wrote;
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga,
        &ser,
        move |recs, soon| w.borrow_mut().push((recs, soon)),
    );
    assert_eq!(ser_calls.get(), 2, "serialize ×2 (по разу на folder)");
}

#[test]
fn ss11_get_folder_seam_receives_object_ids() {
    // JS :647 — getFolderForLiveFolder(liveFolder): тело читает
    // liveFolder.id (:598) — шов несёт id ОБЪЕКАТА.
    let mut map = map_with(&[("a", "github")]);
    let dismissed = HashSet::new();
    let wrote: Wrote = RefCell::new(Vec::new());
    let seen = RefCell::new(Vec::<String>::new());
    let gf = |id: &str| -> Option<u64> {
        seen.borrow_mut().push(id.to_string());
        Some(1)
    };
    let gt = |_h: u64| Vec::new();
    let ga = |_t: u64, _a: &str| None;
    let ser = |_lf: &LiveFolder| 0u64;
    let w = &wrote;
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga,
        &ser,
        move |recs, soon| w.borrow_mut().push((recs, soon)),
    );
    assert_eq!(seen.borrow().as_slice(), ["a"], "шов получил id объекта");
}

#[test]
fn ss12_purity_x1000() {
    // SS15 — 1000 вызовов: write ×1000, serialize ×1000,
    // dismissed цел.
    let mut map = map_with(&[("a", "github")]);
    let dismissed = HashSet::from(["a:x".to_string()]);
    let wrote: Wrote = RefCell::new(Vec::new());
    let gf = |id: &str| -> Option<u64> {
        if id == "a" {
            Some(1)
        } else {
            None
        }
    };
    let gt = |_h: u64| vec![10u64];
    let ga = attr_seam(vec![(10, ITEM_ID, Some("i1"))]);
    let ser_calls = Cell::new(0usize);
    let ser = |_lf: &LiveFolder| {
        ser_calls.set(ser_calls.get() + 1);
        42u64
    };
    for _ in 0..1000 {
        let w = &wrote;
        save_state(
            true,
            true,
            &mut map,
            &dismissed,
            &gf,
            &gt,
            &ga,
            &ser,
            move |recs, soon| w.borrow_mut().push((recs, soon)),
        );
    }
    assert_eq!(wrote.borrow().len(), 1000);
    assert_eq!(ser_calls.get(), 1000);
    assert!(dismissed.contains("a:x"), "dismissed не мутирован");
}

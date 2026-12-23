// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

// --- B163: the ZenLiveFoldersManager slice-1 wiring family
// --- (INTEGRATION-163 slice 1 — FIFTEEN ports: observe Q1842 +
// --- handleEvent Q1843 + onCommand Q1844 + onActionButtonClick
// --- Q1846 + onTabGroupRemoved Q1847 + getFolder Q1848 +
// --- getSyncableFolderData Q1849 + adoptSyncedFolder Q1850 +
// --- deleteFolder Q1853 + applyDefaultStateValues Q1857 +
// --- makeCompositeId Q1860 + storePath Q1861 + readStateFromDisk
// --- Q1862 + writeStateToDisk Q1863 + saveState Q1864). NEW family
// --- file (the module had NO wiring before). NO witness bins (the
// --- b156/b157/b160/b161/b162 pattern): the oracle is the python
// --- REPLICA (the generator) + the PROBE CONTRACTS (the B331
// --- state-trio probe 30/30, the B401 manager-trio probes, the
// --- df1-df10/oc1-oc10/he1-he10/ss1-ss12/ac/ob/sy/ad-series) —
// --- transcribed from the port doc-comments; the generator pins the
// --- replica against the contract table (113 checks) and the emitted
// --- cells cross-check it (54). The wires call the REAL ports with
// --- the seam closures recording the leg sequences in the PORT's
// --- call order (the B223+ pattern); the state ports carry the
// --- field_final observable (the spaces.rs field_final_delta
// --- precedent — the three-key state, the file-data handle, the
// --- map/dismissed projections, the ctor state).
// --- The MAP-RIDING ports carry the folder table in the call
// --- free-JSON (the b162 call-riding fact convention — facts:{}
// --- stays EMPTY). The HashMap-iteration ports project SORTED (the
// --- split_view.rs/search.rs/sync.rs precedent — «the probe sorts
// --- too»): the save_state records sort by id ALWAYS; the legs sort
// --- at map size >= 2 (the single-folder cells keep the NATURAL
// --- call order — the full phase witness); the observe legs sort by
// --- (id, kind) at size >= 2 (stop ranks before start — the
// --- per-folder adjacency survives); the dismissed/map projections
// --- sort ALWAYS (the set domains — the JS Map preserves the
// --- INSERTION order, the Rust HashMap does not).

use super::spaces::field_final_delta;
use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::live_folders::manager_ops::{handle_event, observe};
use crate::zen::live_folders::{
    adopt_synced_folder, apply_default_state_values, delete_folder, get_folder,
    get_syncable_folder_data, make_composite_id, on_action_button_click, on_command,
    on_tab_group_removed, read_state_from_disk, save_state, store_path, write_state_to_disk,
    FolderStateValues, LiveFolder, LiveFolderState, SaveStateRecord, SyncableState,
    ZenLiveFoldersManager,
};
use serde_json::Value;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON — the
// b162/child_ops precedent; the LOCAL-copy house pattern — the cp
// dedups the names, the Inventory does not grow from duplicates)
// ================================================================

fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

fn f_u64(call: &Value, key: &str) -> u64 {
    call[key]
        .as_u64()
        .unwrap_or_else(|| panic!("the trace carries the u64 fact {key}"))
}

fn f_bool(call: &Value, key: &str) -> bool {
    call[key]
        .as_bool()
        .unwrap_or_else(|| panic!("the trace carries the bool fact {key}"))
}

/// The Option<u64> read (null OR absent → None — the handle domain).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

/// The Option<String> read (null OR absent → None — the l10n/label
/// domain).
fn f_opt_str(call: &Value, key: &str) -> Option<String> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(f_str_raw(v)),
    }
}

/// The string-array fact (null/absent → the empty vec — the
/// dismissed domain).
fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    match call.get(key) {
        None | Some(Value::Null) => Vec::new(),
        Some(v) => v
            .as_array()
            .unwrap_or_else(|| panic!("the trace carries the string array {key}"))
            .iter()
            .map(f_str_raw)
            .collect(),
    }
}

fn f_str_raw(v: &Value) -> String {
    v.as_str()
        .unwrap_or_else(|| panic!("the trace carries the string entry"))
        .to_string()
}

/// The leg collector — the shared Rc<RefCell> shape (the B223+
/// seam-witness pattern).
type Legs = Rc<RefCell<Vec<String>>>;

fn new_legs() -> Legs {
    Rc::new(RefCell::new(Vec::new()))
}

// ================================================================
// the folder-map builders (the call-riding map facts → the Rust
// carriers; the serde_json object order is the BTreeMap sorted order)
// ================================================================

fn build_options(v: &Value) -> HashMap<String, String> {
    let mut options = HashMap::new();
    if let Some(obj) = v.as_object() {
        for (k, val) in obj {
            options.insert(k.clone(), f_str_raw(val));
        }
    }
    options
}

fn build_live_folder(id: &str, spec: &Value) -> LiveFolder {
    LiveFolder {
        id: id.to_string(),
        type_: spec["type"]
            .as_str()
            .unwrap_or_else(|| panic!("the trace carries the folder type"))
            .to_string(),
        state: LiveFolderState {
            interval: spec["interval"]
                .as_u64()
                .expect("the trace carries the interval"),
            last_fetched: spec["last_fetched"]
                .as_u64()
                .expect("the trace carries the lastFetched"),
            options: build_options(&spec["options"]),
            last_error_id: f_opt_str(spec, "last_error_id"),
        },
        tabs_state: Vec::new(),
        manager: Arc::new(ZenLiveFoldersManager::new()),
    }
}

fn build_live_folders(call: &Value) -> HashMap<String, LiveFolder> {
    let mut map: HashMap<String, LiveFolder> = HashMap::new();
    if let Some(obj) = call["map"].as_object() {
        for (id, spec) in obj {
            map.insert(id.clone(), build_live_folder(id, spec));
        }
    }
    map
}

/// The sorted projection of a string collection (the set domain —
/// the JS Map/Set preserves the insertion order, the Rust HashMap/
/// HashSet does not; the wire sorts, the generator mirrors).
fn sorted_strings<I: IntoIterator<Item = String>>(items: I) -> Vec<Value> {
    let mut sorted: Vec<String> = items.into_iter().collect();
    sorted.sort();
    sorted.into_iter().map(Value::String).collect()
}

/// The leg sort key for the observe family — (id, kind) with stop
/// ranking BEFORE start (the per-folder adjacency survives the
/// sort — the generator mirrors).
fn observe_leg_sort_key(leg: &str) -> (String, u8) {
    match leg.split_once(':') {
        Some((kind, id)) => (id.to_string(), u8::from(kind != "stop")),
        None => (leg.to_string(), 2),
    }
}

/// The SaveStateRecord JSON projection (the JS-shaped keys — the
/// wire data mirrors the JS literal shape; the dismissedItems sort
/// — the HashSet order is not deterministic; the label null rides
/// the JS `getAttribute` null domain — probe SS7).
fn encode_save_record(rec: &SaveStateRecord) -> Value {
    let mut dismissed_items: Vec<String> = rec.dismissed_items.clone();
    dismissed_items.sort();
    Value::Object({
        let mut map = serde_json::Map::new();
        map.insert("id".to_string(), Value::String(rec.id.clone()));
        map.insert("type".to_string(), Value::String(rec.type_.clone()));
        map.insert("data".to_string(), Value::from(rec.data));
        map.insert(
            "dismissedItems".to_string(),
            dismissed_items
                .into_iter()
                .map(Value::String)
                .collect::<Vec<Value>>()
                .into(),
        );
        map.insert(
            "tabsState".to_string(),
            rec.tabs_state
                .iter()
                .map(|t| {
                    let mut entry = serde_json::Map::new();
                    entry.insert("itemId".to_string(), Value::String(t.item_id.clone()));
                    entry.insert(
                        "label".to_string(),
                        match &t.label {
                            None => Value::Null,
                            Some(l) => Value::String(l.clone()),
                        },
                    );
                    Value::Object(entry)
                })
                .collect::<Vec<Value>>()
                .into(),
        );
        map
    })
}
// ================================================================
// the fifteen wires
// ================================================================

/// The Q1848 getFolder wiring — the map lookup: the hit projects the
/// folder observable fields {id, type} (the JS folder object's
/// fields); the miss rides null (the Map.get undefined domain).
pub(in crate::host::equivalence) fn wire_zen_live_folders_get_folder(spec: &TraceSpec) -> Verdict {
    let map = build_live_folders(&spec.call);
    let id = f_str(&spec.call, "id");
    let result = match get_folder(&map, &id) {
        None => Value::Null,
        Some(live_folder) => {
            let mut obj = serde_json::Map::new();
            obj.insert("id".to_string(), Value::String(live_folder.id.clone()));
            obj.insert("type".to_string(), Value::String(live_folder.type_.clone()));
            Value::Object(obj)
        }
    };
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1860 makeCompositeId wiring — the pure VERBATIM colon join
/// (the non-injective domain rides the traces; no seam).
pub(in crate::host::equivalence) fn wire_zen_live_folders_make_composite_id(
    spec: &TraceSpec,
) -> Verdict {
    let folder_id = f_str(&spec.call, "folder_id");
    let item_id = f_str(&spec.call, "item_id");
    let result = make_composite_id(&folder_id, &item_id);
    let legs: Vec<String> = Vec::new();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1861 storePath wiring — the PathUtils.join seam: the leg
/// records the pair VERBATIM; the result rides the seam answer
/// (the host join — the profile-dir domain).
pub(in crate::host::equivalence) fn wire_zen_live_folders_store_path(spec: &TraceSpec) -> Verdict {
    let profile_dir = f_str(&spec.call, "profile_dir");
    let save_filename = f_str(&spec.call, "save_filename");
    let join_result = f_str(&spec.call, "join_result");
    let legs = new_legs();
    let result = store_path(&profile_dir, &save_filename, {
        let l = legs.clone();
        move |a: &str, b: &str| {
            l.borrow_mut().push(format!("join:{a}|{b}"));
            join_result.clone()
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1857 applyDefaultStateValues wiring — the state port: the
/// three ||= defaults mutate the carrier IN PLACE (the &mut mirror);
/// the field_final observable records the FINAL three keys (the
/// options map serializes through the serde BTreeMap — the sorted
/// projection).
pub(in crate::host::equivalence) fn wire_zen_live_folders_apply_default_state_values(
    spec: &TraceSpec,
) -> Verdict {
    let raw = &spec.call["state"];
    let mut state = FolderStateValues {
        interval: f_opt_u64(raw, "interval"),
        last_fetched: f_opt_u64(raw, "last_fetched"),
        options: match raw.get("options") {
            None | Some(Value::Null) => None,
            Some(v) => Some(build_options(v)),
        },
    };
    apply_default_state_values(&mut state);
    let actual_final = serde_json::json!({
        "interval": state.interval,
        "last_fetched": state.last_fetched,
        "options": state.options,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &[]),
        field_final_delta(spec.expected.field_final.as_ref(), actual_final),
    ]))
}

/// The Q1863 writeStateToDisk wiring — the state port: the data
/// assignment records the leg + the handle; the branch legs are the
/// VERBATIM saveSoon/_save member names (the B171 wire-data
/// precedent); the field_final observable records the file-data
/// handle (the opaque u64 — the serialized-state carrier domain).
pub(in crate::host::equivalence) fn wire_zen_live_folders_write_state_to_disk(
    spec: &TraceSpec,
) -> Verdict {
    let data = f_u64(&spec.call, "data");
    let soon = f_bool(&spec.call, "soon");
    let legs = new_legs();
    let recorded: Rc<RefCell<Option<u64>>> = Rc::new(RefCell::new(None));
    write_state_to_disk(
        data,
        {
            let l = legs.clone();
            let r = recorded.clone();
            move |d: u64| {
                l.borrow_mut().push(format!("file.data:{d}"));
                r.replace(Some(d));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("saveSoon"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("_save"));
            }
        },
        soon,
    );
    let legs = legs.borrow().clone();
    let actual_final = serde_json::json!({ "data": recorded.borrow().clone() });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
        field_final_delta(spec.expected.field_final.as_ref(), actual_final),
    ]))
}

/// The Q1862 readStateFromDisk wiring — the JSONFile seam: the ctor
/// leg records the path + the VERBATIM «lz4» compression; the order
/// ctor → load → read; the result rides the post-load data handle
/// (the opaque u64 carrier domain — the file handle is wire-internal
/// constant 1 — the legs never carry it).
pub(in crate::host::equivalence) fn wire_zen_live_folders_read_state_from_disk(
    spec: &TraceSpec,
) -> Verdict {
    let path = f_str(&spec.call, "store_path");
    let data = f_u64(&spec.call, "data");
    let legs = new_legs();
    let result = read_state_from_disk(
        &path,
        {
            let l = legs.clone();
            move |p: &str, compression: &str| {
                l.borrow_mut().push(format!("ctor:{p}|{compression}"));
                1u64
            }
        },
        {
            let l = legs.clone();
            move |_file: u64| {
                l.borrow_mut().push(String::from("load"));
            }
        },
        {
            let l = legs.clone();
            move |_file: u64| {
                l.borrow_mut().push(String::from("read"));
                data
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1843 handleEvent wiring — the four-case dispatcher: each
/// branch records its VERBATIM seam leg (the or-pattern shares the
/// dismiss leg; the unknown type stays silent — no default branch).
pub(in crate::host::equivalence) fn wire_zen_live_folders_handle_event(
    spec: &TraceSpec,
) -> Verdict {
    let event_type = f_str(&spec.call, "event_type");
    let legs = new_legs();
    handle_event(
        &event_type,
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("onTabDismiss"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("onTabGroupRemoved"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("onCommand"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("onActionButtonClick"));
            }
        },
    );
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1844 onCommand wiring — the target gate + the l10n triple:
/// the createFolder leg carries the MAPPED type (the VERBATIM
/// «github:pull-requests»/«github:issues»/«rss» literals — the port
/// owns the mapping).
pub(in crate::host::equivalence) fn wire_zen_live_folders_on_command(spec: &TraceSpec) -> Verdict {
    let target_id = f_str(&spec.call, "target_id");
    let l10n_owned = f_opt_str(&spec.call, "l10n_id");
    let legs = new_legs();
    on_command(&target_id, l10n_owned.as_deref(), {
        let l = legs.clone();
        move |t: &str| {
            l.borrow_mut().push(format!("createFolder:{t}"));
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1853 deleteFolder wiring — the state port: the stop leg
/// precedes the map-delete (the JS order — probe DF7); the
/// getFolderForLiveFolder leg carries the OBJECT id; the folder
/// handle rides the fact (null = the miss — the folderDelete leg
/// skipped); the dismissed/map projections sort (the set domain).
pub(in crate::host::equivalence) fn wire_zen_live_folders_delete_folder(
    spec: &TraceSpec,
) -> Verdict {
    let mut map = build_live_folders(&spec.call);
    let mut dismissed: HashSet<String> = f_str_array(&spec.call, "dismissed").into_iter().collect();
    let id = f_str(&spec.call, "id");
    let delete_flag = f_bool(&spec.call, "delete_folder");
    let folder_handle = f_opt_u64(&spec.call, "folder_handle");
    let legs = new_legs();
    let result = delete_folder(
        &mut map,
        &mut dismissed,
        &id,
        delete_flag,
        {
            let l = legs.clone();
            move |live_folder: &LiveFolder| {
                l.borrow_mut().push(format!("stop:{}", live_folder.id));
            }
        },
        {
            let l = legs.clone();
            move |fid: &str| {
                l.borrow_mut().push(format!("getFolderForLiveFolder:{fid}"));
                folder_handle
            }
        },
        {
            let l = legs.clone();
            move |handle: u64| {
                l.borrow_mut().push(format!("folderDelete:{handle}"));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("saveState"));
            }
        },
    );
    let legs = legs.borrow().clone();
    let actual_final = serde_json::json!({
        "map_keys": sorted_strings(map.keys().cloned()),
        "dismissed": sorted_strings(dismissed.into_iter()),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(result)),
        compare_legs(spec.expected.legs.as_ref(), &legs),
        field_final_delta(spec.expected.field_final.as_ref(), actual_final),
    ]))
}

/// The save-state fact seams (the call-riding table decomposition —
/// the structural shape keeps the wire function inside the line
/// budget — the home style prefers structure over #[allow]).
struct SaveStateSeams {
    gf_handles: HashMap<String, Option<u64>>,
    tabs_map: HashMap<u64, Vec<u64>>,
    attr_list: Vec<(u64, String, Option<String>)>,
    ser_handles: HashMap<String, u64>,
}

fn parse_save_state_seams(call: &Value) -> SaveStateSeams {
    let gf_handles: HashMap<String, Option<u64>> = call["folder_handles"]
        .as_object()
        .map(|obj| {
            obj.iter()
                .map(|(k, v)| {
                    (
                        k.clone(),
                        match v {
                            Value::Null => None,
                            val => Some(val.as_u64().expect("the folder handles are u64 or null")),
                        },
                    )
                })
                .collect()
        })
        .unwrap_or_default();
    let tabs_map: HashMap<u64, Vec<u64>> = call["tabs"]
        .as_object()
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| {
                    k.parse::<u64>().ok().map(|handle| {
                        (
                            handle,
                            v.as_array()
                                .unwrap_or_else(|| panic!("the tabs entries are arrays"))
                                .iter()
                                .filter_map(|t| t.as_u64())
                                .collect(),
                        )
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let attr_list: Vec<(u64, String, Option<String>)> = call["attrs"]
        .as_array()
        .unwrap_or_else(|| panic!("the attrs fact is an array"))
        .iter()
        .map(|entry| {
            let arr = entry
                .as_array()
                .unwrap_or_else(|| panic!("the attrs entries are triples"));
            (
                arr[0].as_u64().expect("the attr entry carries the tab"),
                f_str_raw(&arr[1]),
                match &arr[2] {
                    Value::Null => None,
                    v => Some(f_str_raw(v)),
                },
            )
        })
        .collect();
    let ser_handles: HashMap<String, u64> = call["serialize"]
        .as_object()
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| v.as_u64().map(|handle| (k.clone(), handle)))
                .collect()
        })
        .unwrap_or_default();
    SaveStateSeams {
        gf_handles,
        tabs_map,
        attr_list,
        ser_handles,
    }
}

/// The Q1864 saveState wiring — the big state port: the per-folder
/// loop legs (getFolderForLiveFolder / tabs / getAttribute with the
/// VERBATIM attribute literals / serialize) in the PORT's call
/// order; the JS :666-667 write-back (liveFolder.tabsState =
/// tabsState) is a DIRECT field write — NO seam witnesses it (the
/// probe SS7 witnesses the VALUE via the record; the order claim
/// rides the port docs — the carrier-invisible order); the write
/// leg carries the soon flag; the records projection sorts by id
/// (the HashMap order is not deterministic); the legs sort at map
/// size >= 2 (the single-folder cells keep the NATURAL order — the
/// full phase witness); the folder-None abort rides the
/// fired-so-far legs and the null result (the «browser is quitting»
/// leg).
pub(in crate::host::equivalence) fn wire_zen_live_folders_save_state(spec: &TraceSpec) -> Verdict {
    let is_initialized = f_bool(&spec.call, "is_initialized");
    let soon = f_bool(&spec.call, "soon");
    let mut map = build_live_folders(&spec.call);
    let map_len = map.len();
    let dismissed: HashSet<String> = f_str_array(&spec.call, "dismissed").into_iter().collect();
    let seams = parse_save_state_seams(&spec.call);
    let legs = new_legs();
    let wrote: Rc<RefCell<Option<Value>>> = Rc::new(RefCell::new(None));
    let gf = {
        let h = seams.gf_handles.clone();
        let l = legs.clone();
        move |id: &str| {
            l.borrow_mut().push(format!("getFolderForLiveFolder:{id}"));
            h.get(id).cloned().flatten()
        }
    };
    let gt = {
        let t = seams.tabs_map.clone();
        let l = legs.clone();
        move |handle: u64| {
            l.borrow_mut().push(format!("tabs:{handle}"));
            t.get(&handle).cloned().unwrap_or_default()
        }
    };
    let ga = {
        let a = seams.attr_list.clone();
        let l = legs.clone();
        move |tab: u64, attr: &str| {
            l.borrow_mut().push(format!("getAttribute:{tab}:{attr}"));
            a.iter()
                .find(|(t, x, _)| *t == tab && x == attr)
                .and_then(|(_, _, v)| v.clone())
        }
    };
    let ser = {
        let s = seams.ser_handles.clone();
        let l = legs.clone();
        move |live_folder: &LiveFolder| {
            l.borrow_mut().push(format!("serialize:{}", live_folder.id));
            s.get(&live_folder.id).copied().unwrap_or(0)
        }
    };
    save_state(
        is_initialized,
        soon,
        &mut map,
        &dismissed,
        &gf,
        &gt,
        &ga,
        &ser,
        {
            let l = legs.clone();
            let w = wrote.clone();
            move |records: Vec<SaveStateRecord>, soon_flag: bool| {
                l.borrow_mut().push(format!("writeStateToDisk:{soon_flag}"));
                let mut recs: Vec<Value> = records.iter().map(encode_save_record).collect();
                recs.sort_by(|a, b| {
                    a["id"]
                        .as_str()
                        .unwrap_or("")
                        .cmp(b["id"].as_str().unwrap_or(""))
                });
                w.replace(Some(Value::Array(recs)));
            }
        },
    );
    let result = wrote.borrow().clone().unwrap_or(Value::Null);
    let mut legs = legs.borrow().clone();
    if map_len >= 2 {
        legs.sort();
    }
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, result),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1842 observe wiring — the wake re-schedule: the per-folder
/// stop/start legs in the PORT's call order; at map size >= 2 the
/// legs sort by (id, kind) — stop ranks before start (the per-folder
/// adjacency survives the sort — the generator mirrors).
pub(in crate::host::equivalence) fn wire_zen_live_folders_observe(spec: &TraceSpec) -> Verdict {
    let topic = f_str(&spec.call, "topic");
    let map = build_live_folders(&spec.call);
    let map_len = map.len();
    let legs = new_legs();
    observe(
        &topic,
        &map,
        &{
            let l = legs.clone();
            move |live_folder: &LiveFolder| {
                l.borrow_mut().push(format!("stop:{}", live_folder.id));
            }
        },
        &{
            let l = legs.clone();
            move |live_folder: &LiveFolder| {
                l.borrow_mut().push(format!("start:{}", live_folder.id));
            }
        },
    );
    let mut legs = legs.borrow().clone();
    if map_len >= 2 {
        legs.sort_by_key(|leg| observe_leg_sort_key(leg));
    }
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1846 onActionButtonClick wiring — the attribute-gated folder
/// dispatch: the ABSENT attribute short-circuits (the getFolder(null)
/// miss — no leg); the found folder dispatches with the l10n value
/// (the null rides the <null> marker — the JS getAttribute null
/// domain).
pub(in crate::host::equivalence) fn wire_zen_live_folders_on_action_button_click(
    spec: &TraceSpec,
) -> Verdict {
    let map = build_live_folders(&spec.call);
    let action_attr = f_opt_str(&spec.call, "action_attr");
    let l10n_attr = f_opt_str(&spec.call, "l10n_attr");
    let legs = new_legs();
    on_action_button_click(action_attr.as_deref(), l10n_attr.as_deref(), &map, &{
        let l = legs.clone();
        move |live_folder: &LiveFolder, l10n: Option<&str>| {
            l.borrow_mut().push(format!(
                "onActionButtonClick:{}:{}",
                live_folder.id,
                l10n.unwrap_or("<null>")
            ));
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1847 onTabGroupRemoved wiring — the strict isLiveFolder
/// gate: the true branch dispatches with the VERBATIM id (the empty
/// string included); the false branch stays silent.
pub(in crate::host::equivalence) fn wire_zen_live_folders_on_tab_group_removed(
    spec: &TraceSpec,
) -> Verdict {
    let is_live_folder = f_bool(&spec.call, "is_live_folder");
    let tab_group_id = f_str(&spec.call, "tab_group_id");
    let legs = new_legs();
    on_tab_group_removed(is_live_folder, &tab_group_id, {
        let l = legs.clone();
        move |id: &str| {
            l.borrow_mut().push(format!("deleteFolder:{id}"));
        }
    });
    let legs = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1849 getSyncableFolderData wiring — the sync-data pair: the
/// serialize leg fires before the constructorType leg (the JS
/// order); the state projection carries the STRIPPED device-local
/// keys (None — the carrier domain; the JS delete removes the keys,
/// the Rust carrier rides None — the recorded convention); the
/// absent id rides null with the seams silent.
pub(in crate::host::equivalence) fn wire_zen_live_folders_get_syncable_folder_data(
    spec: &TraceSpec,
) -> Verdict {
    let map = build_live_folders(&spec.call);
    let id = f_str(&spec.call, "id");
    let seam_state = spec.call["seam_state"].clone();
    let legs = new_legs();
    let result = get_syncable_folder_data(
        &map,
        &id,
        &{
            let s = seam_state.clone();
            let l = legs.clone();
            move |_live_folder: &LiveFolder| {
                l.borrow_mut().push(String::from("serialize"));
                SyncableState {
                    last_fetched: f_opt_u64(&s, "last_fetched"),
                    last_error_id: f_opt_str(&s, "last_error_id"),
                }
            }
        },
        &{
            let l = legs.clone();
            move |live_folder: &LiveFolder| {
                l.borrow_mut()
                    .push(format!("constructorType:{}", live_folder.type_));
                live_folder.type_.clone()
            }
        },
    );
    let legs = legs.borrow().clone();
    let actual = match result {
        None => Value::Null,
        Some(envelope) => serde_json::json!({
            "type": envelope.folder_type,
            "state": {
                "last_fetched": envelope.state.last_fetched,
                "last_error_id": envelope.state.last_error_id,
            },
        }),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, actual),
        compare_legs(spec.expected.legs.as_ref(), &legs),
    ]))
}

/// The Q1850 adoptSyncedFolder wiring — the state port: the
/// duplicate gate (nothing fires); the registry leg (the undefined
/// type rides «undefined»); the construct leg carries the provider
/// handle + the id (the ctor state captured for the field_final);
/// the start + saveState legs close the order; the field_final
/// records the map keys + the ctor state (the defaults applied —
/// the sorted options projection).
pub(in crate::host::equivalence) fn wire_zen_live_folders_adopt_synced_folder(
    spec: &TraceSpec,
) -> Verdict {
    let mut map = build_live_folders(&spec.call);
    let id = f_str(&spec.call, "id");
    let provider_type = f_opt_str(&spec.call, "provider_type");
    let state = match spec.call.get("state") {
        None | Some(Value::Null) => None,
        Some(v) => Some(FolderStateValues {
            interval: f_opt_u64(v, "interval"),
            last_fetched: f_opt_u64(v, "last_fetched"),
            options: match v.get("options") {
                None | Some(Value::Null) => None,
                Some(o) => Some(build_options(o)),
            },
        }),
    };
    let registry: HashMap<String, u64> = spec.call["registry"]
        .as_object()
        .map(|obj| {
            obj.iter()
                .filter_map(|(k, v)| v.as_u64().map(|handle| (k.clone(), handle)))
                .collect()
        })
        .unwrap_or_default();
    let legs = new_legs();
    let ctor_state: Rc<RefCell<Option<FolderStateValues>>> = Rc::new(RefCell::new(None));
    adopt_synced_folder(
        &id,
        provider_type.as_deref(),
        state,
        &mut map,
        &{
            let r = registry.clone();
            let l = legs.clone();
            move |ptype: Option<&str>| {
                let key = ptype.unwrap_or("undefined");
                l.borrow_mut().push(format!("registryGet:{key}"));
                r.get(key).copied()
            }
        },
        &{
            let ptype = provider_type.clone();
            let c = ctor_state.clone();
            let l = legs.clone();
            move |handle: u64, fid: &str, ctor: &FolderStateValues| {
                l.borrow_mut()
                    .push(format!("constructProvider:{handle}:{fid}"));
                *c.borrow_mut() = Some(ctor.clone());
                LiveFolder {
                    id: fid.to_string(),
                    type_: ptype.clone().unwrap_or_default(),
                    state: LiveFolderState {
                        interval: ctor.interval.unwrap_or(0),
                        last_fetched: ctor.last_fetched.unwrap_or(0),
                        options: ctor.options.clone().unwrap_or_default(),
                        last_error_id: None,
                    },
                    tabs_state: Vec::new(),
                    manager: Arc::new(ZenLiveFoldersManager::new()),
                }
            }
        },
        &{
            let l = legs.clone();
            move |live_folder: &LiveFolder| {
                l.borrow_mut()
                    .push(format!("startProvider:{}", live_folder.id));
            }
        },
        {
            let l = legs.clone();
            move || {
                l.borrow_mut().push(String::from("saveState"));
            }
        },
    );
    let legs = legs.borrow().clone();
    let ctor_final: Value = match ctor_state.borrow().as_ref() {
        None => Value::Null,
        Some(cs) => serde_json::json!({
            "interval": cs.interval,
            "last_fetched": cs.last_fetched,
            "options": cs.options,
        }),
    };
    let actual_final = serde_json::json!({
        "map_keys": sorted_strings(map.keys().cloned()),
        "ctor_state": ctor_final,
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &legs),
        field_final_delta(spec.expected.field_final.as_ref(), actual_final),
    ]))
}

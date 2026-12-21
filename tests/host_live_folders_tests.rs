// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Integration-phase LAYER 2 tests — adapter family 6: the LIVE
// FOLDERS seams (src/host/live_folders.rs). The adapters SERVE
// recorded oracle facts (and the ambient-mutable observables) as
// the closures the ports take; these tests witness the wiring
// END-TO-END: adapter -> DONE port -> recorded/expected observable.
// Witness pins (the probe records in the port doc-comments — the
// mission canon): S1/S2 the stop null-gate; N1-N3 the normalize
// falsy/trim legs; C1-C3 the BOM priority, C4/C7 the charset-
// before-http-equiv order, C9-C11 the 8KB boundary + header
// truthy + default; SS4 the folder-miss abort + write-back
// order, SS6 the falsy item-id skip, SS7 the null-sublabel
// survival; O1/O2 the wake_notification adjacency + the silent
// unknown topic; A3/A4/A6 the click legs; S2-S5 the syncable
// envelope + the untouched table; D2/D6/D7/D8/D10 the adopt
// gates + the insert-before-start order.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use rewritten_rust::host::live_folders::{EncodingFacts, FolderAction, FolderAmbient};
use rewritten_rust::zen::live_folders::live_folder::{
    normalize_and_validate_encoding_label, sniff_charset, stop,
};
use rewritten_rust::zen::live_folders::manager_ops::{
    adopt_synced_folder, get_syncable_folder_data, observe, on_action_button_click, save_state,
    SaveStateRecord, SyncableEnvelope, SyncableState,
};
use rewritten_rust::zen::live_folders::{
    apply_default_state_values, FolderStateValues, LiveFolder, LiveFolderState, TabsState,
    ZenLiveFoldersManager, DEFAULT_FETCH_INTERVAL,
};

fn folder(id: &str) -> LiveFolder {
    LiveFolder {
        id: id.to_owned(),
        type_: "rss".to_owned(),
        state: LiveFolderState {
            interval: 0,
            last_fetched: 0,
            options: HashMap::new(),
            last_error_id: None,
        },
        tabs_state: Vec::<TabsState>::new(),
        manager: Arc::new(ZenLiveFoldersManager::new()),
    }
}

fn map_with(ids: &[&str]) -> HashMap<String, LiveFolder> {
    ids.iter()
        .map(|id| ((*id).to_string(), folder(id)))
        .collect()
}

// --- A. THE ITEM-SIDE STOP GATE (Q1829) -----------------------------------

#[test]
fn stop_gate_pins() {
    // S2: the `:68` null gate — `None` mirrors the JS null task:
    // ZERO disarm calls (the gate fires). S1: `Some` = the armed
    // task — the disarm fires EXACTLY ONCE.
    let amb = FolderAmbient::new();
    stop(None);
    assert_eq!(amb.disarms(), 0, "S2 — the null gate: ZERO calls");
    let disarm = amb.disarm_seam();
    stop(Some(&disarm));
    assert_eq!(amb.disarms(), 1, "S1 — the armed task disarms ONCE");
}

// --- B. THE CHARSET SEAMS (Q1836/Q1837) -----------------------------------

#[test]
fn normalize_label_gates_and_facts() {
    // N1/N2: the "" falsy gate (the seam runs ZERO times); N3: the
    // <WS> trim -> "" -> the SAME gate. A KNOWN label rides the
    // recorded `.encoding` VERBATIM; an unknown label serves the
    // None miss leg (RECORDED).
    let mut facts = EncodingFacts::new();
    facts.record_validate("utf-8", Some("utf-8"));
    let seam = facts.validate_seam();
    assert_eq!(normalize_and_validate_encoding_label("", &seam), None);
    assert_eq!(normalize_and_validate_encoding_label("   ", &seam), None);
    assert_eq!(
        normalize_and_validate_encoding_label("  utf-8  ", &seam),
        Some("utf-8".to_owned()),
        "the trim rides + the encoding VERBATIM"
    );
    assert_eq!(
        normalize_and_validate_encoding_label("x-brk", &seam),
        None,
        "the miss leg (RECORDED)"
    );
}

#[test]
fn sniff_charset_bom_priority() {
    // C1/C2/C3: the BOM legs WIN over meta + header (the HIGHEST
    // priority); BE is checked BEFORE LE; the length gates >= 3 /
    // >= 2 (a lone 0xef byte is NOT a BOM — the default leg).
    let facts = EncodingFacts::new();
    let decode = facts.decode_head_seam();
    let validate = facts.validate_seam();
    assert_eq!(
        sniff_charset(
            &[0xef, 0xbb, 0xbf, b'<'],
            "<meta charset='shift_jis'>",
            &decode,
            &validate
        ),
        "utf-8",
        "C1 — the BOM beats header AND meta"
    );
    assert_eq!(
        sniff_charset(&[0xfe, 0xff, 0x00], "", &decode, &validate),
        "utf-16be",
        "C2 — BE before LE"
    );
    assert_eq!(
        sniff_charset(&[0xff, 0xfe, b'<'], "", &decode, &validate),
        "utf-16le"
    );
    assert_eq!(
        sniff_charset(&[0xef], "", &decode, &validate),
        "utf-8",
        "the length gate — a lone byte falls to the default"
    );
}

#[test]
fn sniff_charset_meta_leg() {
    // C13: the capture rides VERBATIM (the regex group IS what the
    // validate seam gets); the `if (norm)` truthy gate — an
    // unrecorded capture falls through to the header/default leg.
    let mut facts = EncodingFacts::new();
    let head = b"<html><meta charset=\"windows-1252\">";
    facts.record_decode_head(head, "<html><meta charset=\"windows-1252\">");
    facts.record_validate("windows-1252", Some("windows-1252"));
    // The unrecorded capture: the head DOES match the regex, but
    // the validate miss -> None -> the falsy gate -> the default.
    let head2 = b"<meta charset=\"x-custom\">";
    facts.record_decode_head(head2, "<meta charset=\"x-custom\">");
    let decode = facts.decode_head_seam();
    let validate = facts.validate_seam();
    assert_eq!(sniff_charset(head, "", &decode, &validate), "windows-1252");
    assert_eq!(
        sniff_charset(head2, "", &decode, &validate),
        "utf-8",
        "the capture miss falls to the default"
    );
}

#[test]
fn sniff_charset_http_equiv_leg() {
    // C4/C7: the charset match WINS over http-equiv (the
    // first-match priority); the http-equiv leg ALONE also rides
    // (the content-type form).
    let mut facts = EncodingFacts::new();
    let head_both = "<meta charset=\"shift_jis\"><meta http-equiv=\"Content-Type\" content=\"text/html; charset=euc-jp\">";
    facts.record_decode_head(b"both", head_both);
    facts.record_validate("shift_jis", Some("shift_jis"));
    facts.record_validate("euc-jp", Some("euc-jp"));
    facts.record_validate("iso-8859-1", Some("iso-8859-1"));
    let head_he = "<meta http-equiv=\"content-type\" content=\"text/html; charset=iso-8859-1\">";
    facts.record_decode_head(b"he", head_he);
    let decode = facts.decode_head_seam();
    let validate = facts.validate_seam();
    assert_eq!(
        sniff_charset(b"both", "", &decode, &validate),
        "shift_jis",
        "C4/C7 — charset BEFORE http-equiv"
    );
    assert_eq!(
        sniff_charset(b"he", "", &decode, &validate),
        "iso-8859-1",
        "the http-equiv leg alone"
    );
}

#[test]
fn sniff_charset_header_and_default_legs() {
    // C10: the header truthy gate (the non-empty leg rides the
    // normalize); C11: the "utf-8" default; the unrecorded header
    // label -> the normalize None -> the SAME default leg.
    let mut facts = EncodingFacts::new();
    facts.record_validate("utf-8", Some("utf-8"));
    let decode = facts.decode_head_seam();
    let validate = facts.validate_seam();
    assert_eq!(
        sniff_charset(b"<html>", "utf-8", &decode, &validate),
        "utf-8",
        "the header leg"
    );
    assert_eq!(
        sniff_charset(b"<html>", "", &decode, &validate),
        "utf-8",
        "C11 — the default"
    );
    assert_eq!(
        sniff_charset(b"<html>", "x-brk", &decode, &validate),
        "utf-8",
        "the header miss -> the default"
    );
}

// --- C. SAVE_STATE (Q1864) --------------------------------------------------

#[test]
fn save_state_uninitialized_gate() {
    // The `:636-638` gate — an uninitialized manager returns
    // BEFORE the loop: the write seam fires ZERO times.
    let amb = FolderAmbient::new();
    let mut map = map_with(&["f1"]);
    let dismissed = HashSet::new();
    let mut writes = Vec::new();
    save_state(
        false,
        true,
        &mut map,
        &dismissed,
        &amb.get_folder_for_live_folder_seam(),
        &amb.get_tabs_seam(),
        &amb.get_attribute_seam(),
        &amb.serialize_seam(),
        |records, soon| writes.push((records, soon)),
    );
    assert!(writes.is_empty(), "the gate fires before the loop");
}

#[test]
fn save_state_folder_miss_aborts_zero_writes() {
    // SS4: the getFolderForLiveFolder None -> the RETURN aborts
    // the ENTIRE save — the write seam fires ZERO times (the
    // earlier folders' write-backs already happened — host-side).
    // (The HashMap order is the recorded nondeterministic QUIRK —
    // the abort leg holds under EITHER order.)
    let amb = FolderAmbient::new();
    amb.record_folder_for("f1", 42); // "f2" UNRECORDED -> the miss
    let mut map = map_with(&["f1", "f2"]);
    let dismissed = HashSet::new();
    let mut writes = Vec::new();
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &amb.get_folder_for_live_folder_seam(),
        &amb.get_tabs_seam(),
        &amb.get_attribute_seam(),
        &amb.serialize_seam(),
        |records, soon| writes.push((records, soon)),
    );
    assert!(writes.is_empty(), "SS4 — the abort discards the data");
}

#[test]
fn save_state_full_path_record() {
    // SS6: the falsy item-id skip (None AND ""); SS7: the
    // sublabel None SURVIVES (never ""); the serialize value +
    // the dismissed prefix filter + the soon flag ride the
    // record. (SINGLE folder — the HashMap order quirk stays out
    // of the witness.)
    let amb = FolderAmbient::new();
    amb.record_folder_for("f1", 42);
    amb.record_tabs(42, vec![7, 8, 9]);
    amb.record_attribute(7, "zen-live-folder-item-id", "item-a");
    // tab 7: the sublabel UNRECORDED -> None (SS7 — the null).
    amb.record_attribute(8, "zen-live-folder-item-id", "");
    // tab 8: the EMPTY item-id -> the falsy skip (SS6).
    amb.record_attribute(9, "zen-live-folder-item-id", "item-b");
    amb.record_attribute(9, "zen-show-sublabel", "sub-b");
    amb.record_serialized("f1", 999);
    let mut map = map_with(&["f1"]);
    let mut dismissed = HashSet::new();
    dismissed.insert("f1:x".to_owned());
    dismissed.insert("f2:y".to_owned());
    dismissed.insert("orphan".to_owned());
    let mut writes = Vec::new();
    save_state(
        true,
        true,
        &mut map,
        &dismissed,
        &amb.get_folder_for_live_folder_seam(),
        &amb.get_tabs_seam(),
        &amb.get_attribute_seam(),
        &amb.serialize_seam(),
        |records, soon| writes.push((records, soon)),
    );
    assert_eq!(writes.len(), 1, "the write seam fires ONCE");
    let (records, soon) = &writes[0];
    assert!(soon, "the soon flag rides");
    assert_eq!(
        records,
        &vec![SaveStateRecord {
            id: "f1".to_owned(),
            type_: "rss".to_owned(),
            data: 999,
            dismissed_items: vec!["f1:x".to_owned()],
            tabs_state: vec![
                TabsState {
                    item_id: "item-a".to_owned(),
                    label: None,
                },
                TabsState {
                    item_id: "item-b".to_owned(),
                    label: Some("sub-b".to_owned()),
                },
            ],
        }],
        "the SS6 skip + the SS7 null + the prefix filter"
    );
    // The soon=false leg: the flag rides UNCHANGED.
    let mut map2 = map_with(&["f1"]);
    let mut writes2 = Vec::new();
    save_state(
        true,
        false,
        &mut map2,
        &dismissed,
        &amb.get_folder_for_live_folder_seam(),
        &amb.get_tabs_seam(),
        &amb.get_attribute_seam(),
        &amb.serialize_seam(),
        |records, soon| writes2.push((records, soon)),
    );
    assert!(!writes2[0].1, "the soon=false leg");
}

// --- D. OBSERVE (Q1842) ------------------------------------------------------

#[test]
fn observe_stop_start_adjacency() {
    // O1: the per-folder stop→start adjacency IS preserved (the
    // between-folder order is the recorded HashMap-nondeterminism
    // QUIRK — the adjacency invariant holds under EITHER order).
    let amb = FolderAmbient::new();
    let map = map_with(&["a", "b"]);
    observe(
        "wake_notification",
        &map,
        &amb.stop_folder_seam(),
        &amb.start_folder_seam(),
    );
    let actions = amb.actions();
    assert_eq!(actions.len(), 4, "2 folders x (stop + start)");
    let ids: Vec<&str> = actions
        .iter()
        .map(|action| match action {
            FolderAction::Stop { id } | FolderAction::Start { id } => id.as_str(),
            FolderAction::ButtonClick { .. } => "",
        })
        .collect();
    assert_eq!(ids[0], ids[1], "O1 — the first pair is adjacent");
    assert_eq!(ids[2], ids[3], "O1 — the second pair is adjacent");
    assert_ne!(ids[0], ids[2], "the pairs are DISTINCT folders");
}

#[test]
fn observe_unknown_topic_silent() {
    // O2: the switch has ONE case, NO default — unknown topics
    // silently pass (ZERO actions).
    let amb = FolderAmbient::new();
    let map = map_with(&["a"]);
    observe(
        "some-other-topic",
        &map,
        &amb.stop_folder_seam(),
        &amb.start_folder_seam(),
    );
    assert!(amb.actions().is_empty(), "O2 — the silent pass");
}

// --- E. ON_ACTION_BUTTON_CLICK (Q1846) --------------------------------------

#[test]
fn on_action_button_click_pins() {
    // A3: the null action attr -> the None leg (Map.get(null) ->
    // undefined); A4/A6: the missing folder -> ZERO dispatch (the
    // `?.` short-circuit — 0 l10n reads on the miss path); the
    // hit leg dispatches WITH the l10n attribute (the None l10n
    // rides as None — the SS7 null-survives precedent).
    let amb = FolderAmbient::new();
    let map = map_with(&["f1"]);
    let seam = amb.button_click_seam();
    on_action_button_click(None, Some("l10n-x"), &map, &seam);
    on_action_button_click(Some("missing"), Some("l10n-x"), &map, &seam);
    assert!(amb.actions().is_empty(), "A3/A4 — no dispatch");
    on_action_button_click(Some("f1"), Some("l10n-x"), &map, &seam);
    assert_eq!(
        amb.actions(),
        vec![FolderAction::ButtonClick {
            id: "f1".to_owned(),
            l10n: Some("l10n-x".to_owned()),
        }],
        "the hit leg dispatches with the l10n attr"
    );
    on_action_button_click(Some("f1"), None, &map, &seam);
    assert_eq!(
        amb.actions()[1],
        FolderAction::ButtonClick {
            id: "f1".to_owned(),
            l10n: None,
        },
        "the None l10n rides as None"
    );
}

// --- F. GET_SYNCABLE_FOLDER_DATA (Q1849) ------------------------------------

#[test]
fn get_syncable_folder_data_envelope() {
    // S2/S3: the deletes -> the envelope ALWAYS carries None/None;
    // S4: the spread-copy — the recorded table value is UNTOUCHED
    // (the second call yields the SAME envelope); S5: the
    // folder_type rides the constructor_type seam (the
    // CLASS-STATIC read).
    let amb = FolderAmbient::new();
    amb.record_syncable_state(
        "f1",
        SyncableState {
            last_fetched: Some(5),
            last_error_id: Some("e1".to_owned()),
        },
    );
    amb.record_constructor_type("f1", "rss");
    let map = map_with(&["f1"]);
    let env = get_syncable_folder_data(
        &map,
        "f1",
        &amb.serialize_state_seam(),
        &amb.constructor_type_seam(),
    );
    assert_eq!(
        env,
        Some(SyncableEnvelope {
            folder_type: "rss".to_owned(),
            state: SyncableState {
                last_fetched: None,
                last_error_id: None,
            },
        }),
        "S2/S3 — the deletes; S5 — the static type"
    );
    let env2 = get_syncable_folder_data(
        &map,
        "f1",
        &amb.serialize_state_seam(),
        &amb.constructor_type_seam(),
    );
    assert_eq!(env, env2, "S4 — the table value untouched");
}

#[test]
fn get_syncable_folder_data_missing_none() {
    // The `:213-216` falsy gate — a missing id -> None (the `?`
    // mirror; the seams run ZERO times).
    let amb = FolderAmbient::new();
    let map = map_with(&["f1"]);
    assert_eq!(
        get_syncable_folder_data(
            &map,
            "nope",
            &amb.serialize_state_seam(),
            &amb.constructor_type_seam()
        ),
        None
    );
}

// --- G. ADOPT_SYNCED_FOLDER (Q1850) -----------------------------------------

#[test]
fn adopt_synced_folder_gates() {
    // D7: the has-gate fires BEFORE the registry read (the map
    // UNCHANGED, ZERO actions, the BARE save seam ZERO calls);
    // D2: the registry None -> the falsy gate; D2-second-leg: the
    // state None gates EVEN with a registry hit.
    let amb = FolderAmbient::new();
    amb.record_registry(Some("rss"), 42);
    amb.record_constructed_provider(42, "sync-1", "rss");
    let mut saved = 0;
    let mut map = map_with(&["sync-1"]);
    adopt_synced_folder(
        "sync-1",
        Some("rss"),
        Some(FolderStateValues::default()),
        &mut map,
        &amb.registry_get_seam(),
        &amb.construct_provider_seam(),
        &amb.start_folder_seam(),
        || saved += 1,
    );
    assert_eq!(map.len(), 1, "D7 — the map UNCHANGED");
    assert!(amb.actions().is_empty(), "D7 — ZERO actions");
    assert_eq!(saved, 0, "the BARE save seam: ZERO calls");
    let mut map2 = HashMap::new();
    adopt_synced_folder(
        "sync-2",
        None,
        Some(FolderStateValues::default()),
        &mut map2,
        &amb.registry_get_seam(),
        &amb.construct_provider_seam(),
        &amb.start_folder_seam(),
        || saved += 1,
    );
    assert!(map2.is_empty(), "D2 — the registry None gates");
    let mut map3 = HashMap::new();
    adopt_synced_folder(
        "sync-3",
        Some("rss"),
        None,
        &mut map3,
        &amb.registry_get_seam(),
        &amb.construct_provider_seam(),
        &amb.start_folder_seam(),
        || saved += 1,
    );
    assert!(map3.is_empty(), "D2 — the state None gates");
    assert_eq!(saved, 0);
}

#[test]
fn adopt_synced_folder_insert_before_start() {
    // D8: the set BEFORE the start (the start seam receives the
    // INSERTED folder — the log order IS the pin); D10: the EMPTY
    // state carrier PASSES the falsy gate (the object domain —
    // Some(anything) passes); D6: the ctor state the seam
    // received = the input through apply_default_state_values
    // (Q1857 DONE — the port-side spread-clone; the received
    // values ARE the witness); the constructed identity rides the
    // record.
    let amb = FolderAmbient::new();
    amb.record_registry(Some("rss"), 42);
    amb.record_constructed_provider(42, "sync-1", "rss");
    let mut map = HashMap::new();
    let mut saved = 0;
    adopt_synced_folder(
        "sync-1",
        Some("rss"),
        Some(FolderStateValues::default()),
        &mut map,
        &amb.registry_get_seam(),
        &amb.construct_provider_seam(),
        &amb.start_folder_seam(),
        || saved += 1,
    );
    assert!(map.contains_key("sync-1"), "D8 — the insert");
    assert_eq!(
        amb.actions(),
        vec![FolderAction::Start {
            id: "sync-1".to_owned()
        }],
        "D8 — the start AFTER the insert"
    );
    assert_eq!(saved, 1, "the BARE save seam fires ONCE");
    let mut expected = FolderStateValues::default();
    apply_default_state_values(&mut expected);
    assert_eq!(
        expected.interval,
        Some(DEFAULT_FETCH_INTERVAL),
        "the defaults pin (the Q1857 domain)"
    );
    assert_eq!(
        amb.last_ctor_state(),
        Some(expected),
        "D6 — the received ctor state = the defaults applied"
    );
    assert_eq!(
        map.get("sync-1").map(|f| f.id.as_str()),
        Some("sync-1"),
        "the constructed identity rides the record"
    );
}

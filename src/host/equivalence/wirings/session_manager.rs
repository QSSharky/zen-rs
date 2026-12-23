// This Source Code Form is subject to the terms of the MPL
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SESSION-MANAGER family wirings — INTEGRATION-153 (slice 1:
//! the ZenSessionManager.sys.mjs accessor cluster — the EIGHT DONE
//! ports Q2055/Q2056/Q2060/Q2061/Q2059/Q2071/Q2072/Q2080, 22 trace
//! cells; the family spans 19 DONE rows — the rest ride later slices).
//!
//! The leg conventions (the b102-b119 house style — colon-joined,
//! flattened; EVERY seam call rides a leg): the clone seam leg
//! «clone» — the Cu.cloneInto target of the data getters (Q2055 / the
//! Q2071 delegation) fires EXACTLY once (the bin pin); the join seam
//! leg «join» — the PathUtils.join target of the path getters
//! (Q2060/Q2061) fires EXACTLY once; the arm seam leg «arm» — the
//! #deferredBackupTask.arm() target (Q2080) fires EXACTLY once; the
//! emit leg «emit» — the gated console.debug of the log (Q2059 — the
//! gShouldLog guard SILENCES it: the OFF cell carries NO leg — the
//! window_sync_log precedent). The as-is ports (Q2056/Q2072) carry NO
//! legs (pure member reads).
//!
//! The result encodings (data contracts): the ZenSidebarState rides
//! the BARE identity tag (u64 — the carrier's sole observable; the
//! B013 GlanceNode model-level-carrier precedent); the path getters
//! ride the seam's output STRING (the bin pin: the unit returns
//! exactly what PathUtils.join answers); the log rides the emitted
//! payload ARRAY or null (the window_sync_log precedent); the void
//! ports ride null.
//!
//! The clone-target shape (Q2055 / Q2071): the trace records the
//! host-side Cu.cloneInto answer as clone_offset (the wrapping-add
//! over the slot tag — the offset_clone bin convention) OR
//! clone_constant (the `{}`-fresh-target fold — the constant-target
//! bin pin); offset 0 rides the contents-preserving clone (the
//! identity tag is the model-level carrier — recorded).
//!
//! The DELEGATION pins (the slice signature): Q2071 #sidebar is PURE
//! DELEGATION to Q2055 (the JS body :468 IS the delegation — the wire
//! RIDES the data wiring) and Q2072 #sidebarWithoutCloning to Q2056
//! (the body :472 — the wire rides the REAL port, whose body IS the
//! delegation): the SAME slot
//! answers DIFFERENTLY per path (the clone contract vs the as-is
//! contract — the delegation_pin witness pin). The queue
//! port-location for Q2071 (compact_mode/sidebar.rs:37) is the
//! canonical-name-match artifact (the ZenCompactMode Q0962 identity
//! forwarder — a distinct JS origin, already wired in b135-138;
//! recorded, NOT touched).
//!
//! The leading-# convention (B171): #storeFilePath / #backupFolderPath
//! / #debounceRegeneration / #sidebar / #sidebarWithoutCloning -> the
//! bare wire names.
//!
//! INTEGRATION-154 (slice 2: the tab-trio + restore decisions — the
//! FIVE DONE ports Q2085/Q2086/Q2087/Q2066/Q2067, 32 trace cells):
//! the tab-trio legs are EMPTY — the isBlankTabData call inside
//! shouldCollectTab/isBetterTabData is an IN-MODULE composition
//! (name-only, the B348 lesson: the port owns the internal call). The
//! restore pair carries the seam decomposition: the log seam rides
//! «log:{message}|key:value...» (the spaces.rs log:{message}|...
//! precedent — the payload pairs keep the port's VERBATIM order); the
//! pref-write seam rides «write_last_build_id:{key}:{value}» (the
//! library_sections write-last-pointer_x:{value} precedent — the leg
//! name IS the seam name). The gShouldLog gate stays Q2059's domain
//! (the port calls the log seam unconditionally — the seam-call
//! contract; the gate rides the slice-1 log wiring). The trio
//! extraction contract (the b326 probe 32/32): the four bools are the
//! JS truthiness of zenIsEmpty / groupId / zenSyncId / splitViewId;
//! entry_urls mirrors the entries .url fields IN ORDER (the `|| []`
//! leg is HOST-SIDE); the url None fails every `==` comparison.
//!
//! INTEGRATION-155 (slice 3: the restore-flow + save/collect — the
//! SIX DONE ports Q2075/Q2076/Q2077/Q2088/Q2089/Q2079, 42 trace
//! cells): the OCW/FUT mutation observables ride the POST-STATE
//! encoding (the tabs/groups pinned-flags after the filter — the
//! undefined-tabs leg maps to the empty vec HOST-SIDE, the ocw:
//! undef-tabs probe); the collect flow rides the collected-tab list
//! (zen_sync_id + url — the winner visibility); the Q2089
//! partial-write observability rides the {err, sidebar} envelope
//! (the tabs assignment lands BEFORE the firstWindow throw — the
//! T2b probe). The collect-flow tab shape: the RAW zen_sync_id (the
//! Map key — None the undefined key, "" a DISTINCT key per
//! SameValueZero) x the flat trio fields; the parts.zen_sync_id
//! truthiness is the HOST-side extraction (the mk_tab bin convention:
//! falsy includes the empty string). Q2079 getSidebarData is PURE
//! DELEGATION to #sidebarWithoutCloning (the body :643 IS the
//! return — the wire RIDES the Q2072 wiring, the b153 delegation
//! convention; the queue port-location sync/model.rs:1095 is the
//! canonical-name-match artifact — recorded, NOT touched).
//!
//! The queue layer-5 NOT_STARTED positions stay UNTOUCHED (the
//! ZenSessionManager.sys.mjs family rows Q2057/Q2058/Q2062-Q2065/
//! Q2068-Q2070/Q2073/Q2074/Q2078 — later slices of this family).

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::sessionstore::zen_session_manager::{
    backup_folder_path, collect_tabs_data, collect_used_tabs_from_windows, data,
    data_without_cloning, debounce_regeneration, filter_unpinned_tabs, is_better_tab_data,
    is_blank_tab_data, is_window_saveable, log, on_restoring_closed_window, should_collect_tab,
    should_restore_from_crash, should_restore_only_pinned, sidebar_without_cloning,
    store_file_path, CollectedTabParts, SidebarDataParts, StateWindowParts, TabDataParts,
    WindowDataParts, WindowGroupParts, WindowSaveableProbe, WindowTabParts, ZenSidebarObject,
    ZenSidebarState,
};
use serde_json::Value;
use std::cell::RefCell;
use std::rc::Rc;

// ================================================================
// the fact-read helpers (the call-riding fact convention — the
// facts:{} stays EMPTY; EVERY fact rides the call free-JSON; the
// helper NAMES ride the existing wirings modules — the cp counter
// takes the unique names)
// ================================================================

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

fn f_str(call: &Value, key: &str) -> String {
    call[key]
        .as_str()
        .unwrap_or_else(|| panic!("the trace carries the string fact {key}"))
        .to_string()
}

/// The Option<u64> read (null OR absent → None — the clone_constant
/// mirror: the absent key rides the offset path).
fn f_opt_u64(call: &Value, key: &str) -> Option<u64> {
    match call.get(key) {
        None | Some(Value::Null) => None,
        Some(v) => Some(
            v.as_u64()
                .unwrap_or_else(|| panic!("the trace carries the optional u64 {key}")),
        ),
    }
}

fn f_str_array(call: &Value, key: &str) -> Vec<String> {
    serde_json::from_value(call[key].clone())
        .unwrap_or_else(|_| panic!("the trace carries the string array {key}"))
}

/// The i64 fact read (the startup-page number — the port's i64 shape;
/// the NAME rides the existing wirings module — the cp counter takes
/// the unique names).
fn f_i64(call: &Value, key: &str) -> i64 {
    call[key]
        .as_i64()
        .unwrap_or_else(|| panic!("the trace carries the i64 fact {key}"))
}

/// The TabDataParts carrier build (the trio's shared extraction — the
/// b326 probe contract 32/32: the four bools are the JS truthiness of
/// zenIsEmpty / groupId / zenSyncId / splitViewId; entry_urls mirrors
/// the entries .url fields IN ORDER — a missing/falsy entry rides the
/// empty vec, the `|| []` leg is HOST-SIDE; the url None fails every
/// `==` comparison).
fn f_tab_data(value: &Value) -> TabDataParts {
    let entry_urls = value["entry_urls"]
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the entry-url array"))
        .iter()
        .map(|entry| match entry {
            Value::Null => None,
            other => Some(
                other
                    .as_str()
                    .unwrap_or_else(|| panic!("the trace carries the entry urls as strings"))
                    .to_string(),
            ),
        })
        .collect();
    TabDataParts {
        zen_is_empty: f_bool(value, "zen_is_empty"),
        group_id: f_bool(value, "group_id"),
        zen_sync_id: f_bool(value, "zen_sync_id"),
        split_view_id: f_bool(value, "split_view_id"),
        entry_urls,
        zen_is_active_tab: f_bool(value, "zen_is_active_tab"),
    }
}

/// The WindowDataParts build (the OCW/FUT carrier): the tabs null
/// rides the HOST-side undefined-tabs mapping to the empty vec (the
/// ocw:undef-tabs probe — undefined and empty are BOTH falsy behind
/// the :563 guard); the groups null rides the :576 `?.` hop None leg.
fn f_win_data(value: &Value) -> WindowDataParts {
    let tabs = match value.get("tabs") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(arr)) => arr
            .iter()
            .map(|tab| WindowTabParts {
                pinned: f_bool(tab, "pinned"),
            })
            .collect(),
        Some(_) => panic!("the trace carries the window tabs array"),
    };
    let groups = match value.get("groups") {
        None | Some(Value::Null) => None,
        Some(Value::Array(arr)) => Some(
            arr.iter()
                .map(|group| WindowGroupParts {
                    pinned: f_bool(group, "pinned"),
                })
                .collect(),
        ),
        Some(_) => panic!("the trace carries the window groups array"),
    };
    WindowDataParts { tabs, groups }
}

/// The CollectedTabParts build (the collect-flow tab — the mk_tab bin
/// convention): the RAW zen_sync_id is the Map key (None the
/// undefined key; "" a DISTINCT key per SameValueZero); the
/// parts.zen_sync_id truthiness is the HOST-side extraction (falsy
/// includes the empty string); the url rides the single-entry
/// entry_urls leg (None the missing-url leg).
fn f_collected_tab(value: &Value) -> CollectedTabParts {
    let raw = match value.get("zen_sync_id") {
        None | Some(Value::Null) => None,
        Some(_) => Some(f_str(value, "zen_sync_id")),
    };
    let sync_truthy = raw.as_ref().is_some_and(|sync_id| !sync_id.is_empty());
    let entry_urls = match value.get("url") {
        None | Some(Value::Null) => vec![None],
        Some(_) => vec![Some(f_str(value, "url"))],
    };
    CollectedTabParts {
        zen_sync_id: raw,
        parts: TabDataParts {
            zen_is_empty: f_bool(value, "is_empty"),
            group_id: f_bool(value, "group_id"),
            zen_sync_id: sync_truthy,
            split_view_id: f_bool(value, "split_view_id"),
            entry_urls,
            zen_is_active_tab: f_bool(value, "active"),
        },
    }
}

/// The StateWindowParts build (the save-flow window): the tabs null
/// rides the falsy leg (:821 `window.tabs || []` — the empty
/// iteration); the array elements are Option (the :822
/// missing-element leg — null elements skip); the four opaque u64
/// handles are the firstWindow field reads (None the absent-field
/// leg).
fn f_state_window(value: &Value) -> StateWindowParts {
    let tabs = match value.get("tabs") {
        None | Some(Value::Null) => None,
        Some(Value::Array(arr)) => Some(
            arr.iter()
                .map(|tab| match tab {
                    Value::Null => None,
                    other => Some(f_collected_tab(other)),
                })
                .collect(),
        ),
        Some(_) => panic!("the trace carries the state-window tabs array"),
    };
    StateWindowParts {
        tabs,
        folders: f_opt_u64(value, "folders"),
        split_view_data: f_opt_u64(value, "split_view_data"),
        groups: f_opt_u64(value, "groups"),
        spaces: f_opt_u64(value, "spaces"),
    }
}

fn f_state_windows(value: &Value) -> Vec<StateWindowParts> {
    value
        .as_array()
        .unwrap_or_else(|| panic!("the trace carries the state-windows array"))
        .iter()
        .map(f_state_window)
        .collect()
}

/// The sidebar previous-state build (the Q2089 written-state carrier
/// input — the partial-write observability reads the PREVIOUS values
/// on the Err leg).
fn f_sidebar_prev(value: &Value) -> SidebarDataParts {
    SidebarDataParts {
        tabs: value["tabs"]
            .as_array()
            .unwrap_or_else(|| panic!("the trace carries the sidebar tabs array"))
            .iter()
            .map(f_collected_tab)
            .collect(),
        folders: f_opt_u64(value, "folders"),
        split_view_data: f_opt_u64(value, "split_view_data"),
        groups: f_opt_u64(value, "groups"),
        spaces: f_opt_u64(value, "spaces"),
    }
}

// ================================================================
// the result encoders (the slice-3 observables)
// ================================================================

/// The OCW/FUT post-state: the tabs/groups pinned-flags AFTER the
/// filter (the mutation observable — the groups None rides the `?.`
/// hop).
fn win_state_json(win: &WindowDataParts) -> Value {
    let groups = match &win.groups {
        None => Value::Null,
        Some(groups) => Value::Array(
            groups
                .iter()
                .map(|group| Value::from(group.pinned))
                .collect(),
        ),
    };
    serde_json::json!({
        "tabs": win.tabs.iter().map(|tab| Value::from(tab.pinned)).collect::<Vec<Value>>(),
        "groups": groups,
    })
}

/// The collected-tab encoder: the zen_sync_id + url pair (the winner
/// visibility — the dedup observables).
fn collected_json(t: &CollectedTabParts) -> Value {
    serde_json::json!({
        "zen_sync_id": t.zen_sync_id.clone(),
        "url": t.parts.entry_urls.first().and_then(|url| url.as_deref()),
    })
}

/// The sidebar post-state encoder (the Q2089 observable).
fn sidebar_json(sidebar: &SidebarDataParts) -> Value {
    serde_json::json!({
        "tabs": sidebar.tabs.iter().map(collected_json).collect::<Vec<Value>>(),
        "folders": sidebar.folders,
        "split_view_data": sidebar.split_view_data,
        "groups": sidebar.groups,
        "spaces": sidebar.spaces,
    })
}

// ================================================================
// the wire functions (the 8 ports — the trace-family order)
// ================================================================

/// The Q2055 data wiring — the nsZenSidebarObject data getter
/// (`Cu.cloneInto(this.#sidebar, {})`, :68-70): the answer is the
/// clone target's output over the slot tag, never the raw slot. The
/// clone seam rides the «clone» leg (EXACTLY once — the bin pin).
pub(in crate::host::equivalence) fn wire_session_manager_data(spec: &TraceSpec) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let clone_offset = f_u64(&spec.call, "clone_offset");
    let clone_constant = f_opt_u64(&spec.call, "clone_constant");
    let object = ZenSidebarObject::new(ZenSidebarState { identity });
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = data(&object, {
        let l = legs.clone();
        move |source: ZenSidebarState| {
            l.borrow_mut().push("clone".to_string());
            ZenSidebarState {
                identity: clone_constant.unwrap_or(source.identity.wrapping_add(clone_offset)),
            }
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer.identity)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2056 dataWithoutCloning wiring — the slot AS-IS (:72-74):
/// no clone, no seam (the pure member read — the as-is sibling of
/// the Q2055 clone path).
pub(in crate::host::equivalence) fn wire_session_manager_data_without_cloning(
    spec: &TraceSpec,
) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let object = ZenSidebarObject::new(ZenSidebarState { identity });
    let answer = data_without_cloning(&object);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer.identity)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2071 #sidebar wiring — the manager getter is PURE
/// DELEGATION to the object data getter (:467-469: the body IS
/// `return this.#sidebarObject.data;`) — the wire RIDES the Q2055
/// data wiring (same trace shape, same clone contract; the clone
/// leg rides).
pub(in crate::host::equivalence) fn wire_session_manager_sidebar(spec: &TraceSpec) -> Verdict {
    wire_session_manager_data(spec)
}

/// The Q2072 #sidebarWithoutCloning wiring — the manager getter is
/// PURE DELEGATION to the object as-is getter (:471-473: the body
/// IS `return this.#sidebarObject.dataWithoutCloning;`) — the wire
/// rides the REAL port (its body IS the delegation — the port
/// answers what the Q2056 getter answers; no legs).
pub(in crate::host::equivalence) fn wire_session_manager_sidebar_without_cloning(
    spec: &TraceSpec,
) -> Verdict {
    let identity = f_u64(&spec.call, "identity");
    let object = ZenSidebarObject::new(ZenSidebarState { identity });
    let answer = sidebar_without_cloning(&object);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer.identity)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2060 #storeFilePath wiring — the two-component join
/// (:130-132): the seam receives the profile dir FIRST and the
/// FILE_NAME literal SECOND (:49 VERBATIM), EXACTLY once; the unit
/// adds no separator of its own (the empty-dir edge rides the
/// host-side join shape — recorded).
pub(in crate::host::equivalence) fn wire_session_manager_store_file_path(
    spec: &TraceSpec,
) -> Verdict {
    let profile_dir = f_str(&spec.call, "profile_dir");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = store_file_path(&profile_dir, {
        let l = legs.clone();
        move |dir: &str, filename: &str| {
            l.borrow_mut().push("join".to_string());
            format!("{dir}/{filename}")
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2061 #backupFolderPath wiring — the two-component join with
/// the inline literal (:134-136, VERBATIM — 19 chars, no extension;
/// the family pin: distinct from the store-file literal).
pub(in crate::host::equivalence) fn wire_session_manager_backup_folder_path(
    spec: &TraceSpec,
) -> Verdict {
    let profile_dir = f_str(&spec.call, "profile_dir");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = backup_folder_path(&profile_dir, {
        let l = legs.clone();
        move |dir: &str, folder: &str| {
            l.borrow_mut().push("join".to_string());
            format!("{dir}/{folder}")
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2080 #debounceRegeneration wiring — the deferred-backup arm
/// (:651-653): the seam fires EXACTLY once (the bin pin); the
/// deferral mechanics stay host-side (the :648-649 JSDoc — the
/// clustering is the host DeferredTask's job). The void rides null.
pub(in crate::host::equivalence) fn wire_session_manager_debounce_regeneration(
    spec: &TraceSpec,
) -> Verdict {
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    debounce_regeneration({
        let l = legs.clone();
        move || {
            l.borrow_mut().push("arm".to_string());
        }
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2059 log wiring — the debug logger (the flag guard + the
/// VERBATIM prefix «ZenSessionManager:» — trailing colon, no space +
/// the SPREAD args; disabled → silence — the emit leg NEVER rides —
/// the window_sync_log shape precedent).
pub(in crate::host::equivalence) fn wire_session_manager_log(spec: &TraceSpec) -> Verdict {
    let g_should_log = f_bool(&spec.call, "g_should_log");
    let args = f_str_array(&spec.call, "args");
    let args_ref: Vec<&str> = args.iter().map(|s| s.as_str()).collect();
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let emitted: Rc<RefCell<Option<Vec<String>>>> = Rc::new(RefCell::new(None));
    log(g_should_log, &args_ref, {
        let l = legs.clone();
        let e = emitted.clone();
        move |payload: Vec<String>| {
            *e.borrow_mut() = Some(payload);
            l.borrow_mut().push("emit".to_string());
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = match emitted.borrow().clone() {
        Some(payload) => Value::Array(payload.into_iter().map(Value::from).collect()),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2085 #shouldCollectTab wiring — the collect-keep decision
/// (:766-772): the guard `!tabData || (zenIsEmpty && !groupId)`
/// (:767) PRECEDES the gh-12152 line; a truthy zenSyncId then
/// short-circuits the blank check. The isBlankTabData call inside is
/// an IN-MODULE composition (name-only — the B348 lesson: the port
/// owns the internal call) — NO legs. The Option carries the
/// missing-tab leg (the consumer :822 feeds array elements that may
/// be missing — null rides None).
pub(in crate::host::equivalence) fn wire_session_manager_should_collect_tab(
    spec: &TraceSpec,
) -> Verdict {
    let answer = match spec.call.get("tab_data") {
        None | Some(Value::Null) => should_collect_tab(None),
        Some(value) => should_collect_tab(Some(&f_tab_data(value))),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2086 #isBlankTabData wiring — the stand-in tab probe
/// (:780-796): empty entries are blank BEFORE any url check; the url
/// inspection runs ONLY for exactly one entry (STRICT — two or more
/// entries are never blank); the split view gates about:home /
/// about:newtab ONLY. NO legs (pure member reads).
pub(in crate::host::equivalence) fn wire_session_manager_is_blank_tab_data(
    spec: &TraceSpec,
) -> Verdict {
    let answer = is_blank_tab_data(&f_tab_data(&spec.call["tab_data"]));
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2087 #isBetterTabData wiring — the keep-the-better-copy
/// decision (:805-812): the blankness MISMATCH dominates (the
/// non-blank copy wins — `!candidateIsBlank`); with equal blankness
/// only the CANDIDATE's _zenIsActiveTab decides (the kept copy's own
/// flag is never read). NO legs (the blankness checks are in-module
/// compositions).
pub(in crate::host::equivalence) fn wire_session_manager_is_better_tab_data(
    spec: &TraceSpec,
) -> Verdict {
    let candidate = f_tab_data(&spec.call["candidate"]);
    let kept = f_tab_data(&spec.call["kept"]);
    let answer = is_better_tab_data(&candidate, &kept);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2066 #shouldRestoreOnlyPinned wiring — the restore-decision
/// getter (:318-340): the build-id compare (STRICT !==) DOMINATES —
/// the log seam fires FIRST (message + the buildId/lastBuildId
/// payload pairs), then the pref WRITE of the NEW id, then false;
/// unchanged: the `startup !== 3 || ppb` disjunction (the ||
/// short-circuit hides the second pure read). The legs: the log seam
/// rides «log:{message}|key:value...» (the spaces.rs log:{message}|...
/// precedent — the pair order is the port's VERBATIM order); the
/// write seam rides «write_last_build_id:{key}:{value}» (the
/// library_sections write-last-pointer_x:{value} precedent — the leg
/// name IS the seam name). The gShouldLog gate stays Q2059's domain
/// (the port calls the seam unconditionally — the seam-call contract).
pub(in crate::host::equivalence) fn wire_session_manager_should_restore_only_pinned(
    spec: &TraceSpec,
) -> Verdict {
    let build_id = f_str(&spec.call, "build_id");
    let last_build_id = f_str(&spec.call, "last_build_id");
    let startup_page = f_i64(&spec.call, "startup_page");
    let permanent_private_browsing = f_bool(&spec.call, "permanent_private_browsing");
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    let answer = should_restore_only_pinned(
        &build_id,
        &last_build_id,
        startup_page,
        permanent_private_browsing,
        {
            let l = legs.clone();
            move |message: &str, pairs: &[(&'static str, &str)]| {
                let mut leg = format!("log:{message}");
                for (key, value) in pairs {
                    leg.push_str(&format!("|{key}:{value}"));
                }
                l.borrow_mut().push(leg);
            }
        },
        {
            let l = legs.clone();
            move |key: &str, value: &str| {
                l.borrow_mut()
                    .push(format!("write_last_build_id:{key}:{value}"));
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2067 #shouldRestoreFromCrash wiring — the plain conjunction
/// (:342-347): the && short-circuit skips the pure pref read behind a
/// false first operand (unobservable). NO legs, NO seams (both
/// operands are host-extracted bools).
pub(in crate::host::equivalence) fn wire_session_manager_should_restore_from_crash(
    spec: &TraceSpec,
) -> Verdict {
    let answer = should_restore_from_crash(
        f_bool(&spec.call, "previous_session_crashed"),
        f_bool(&spec.call, "resume_from_crash_pref"),
    );
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2075 onRestoringClosedWindow wiring — the closed-window
/// restore entry (:560-567): the guard reads the SROP flag FIRST
/// (host-extracted — the host calls the Q2066 port first, same
/// order), then the tabs length; on pass: the log seam fires FIRST
/// (:564 VERBATIM message), THEN the in-module filter (the
/// ocw:one-pinned-seq order — B348). The log seam rides the
/// «log:{message}» leg (the window_sync log precedent). The
/// observable is the POST-STATE (the undefined win_data rides null;
/// the undefined-tabs leg maps to the empty vec HOST-SIDE).
pub(in crate::host::equivalence) fn wire_session_manager_on_restoring_closed_window(
    spec: &TraceSpec,
) -> Verdict {
    let should_restore_only_pinned = f_bool(&spec.call, "should_restore_only_pinned");
    let mut win_data = match spec.call.get("win_data") {
        None | Some(Value::Null) => None,
        Some(value) => Some(f_win_data(value)),
    };
    let legs: Rc<RefCell<Vec<String>>> = Rc::new(RefCell::new(Vec::new()));
    on_restoring_closed_window(should_restore_only_pinned, win_data.as_mut(), {
        let l = legs.clone();
        move |message: &str| {
            l.borrow_mut().push(format!("log:{message}"));
        }
    });
    let observed = legs.borrow().clone();
    let answer_json = match &win_data {
        None => Value::Null,
        Some(win) => win_state_json(win),
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q2076 #filterUnpinnedTabs wiring — the unpinned-tab filter
/// (:574-577): the tabs filter has NO ?. (the original throws on
/// undefined — both call sites guarantee presence); the groups
/// filter carries the ?. hop (None rides the no-op assignment; an
/// empty array STAYS an array). NO seams (the pure mutation — the
/// observable is the POST-STATE).
pub(in crate::host::equivalence) fn wire_session_manager_filter_unpinned_tabs(
    spec: &TraceSpec,
) -> Verdict {
    let mut win_data = f_win_data(&spec.call["win_data"]);
    filter_unpinned_tabs(&mut win_data);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, win_state_json(&win_data)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2077 #isWindowSaveable wiring — the saveability predicate
/// (:585-592): the four legs AND left-to-right; the !!spaces?.length
/// — None the nullish short-circuit, Some(0) the empty list. NO
/// seams (pure reads).
pub(in crate::host::equivalence) fn wire_session_manager_is_window_saveable(
    spec: &TraceSpec,
) -> Verdict {
    let probe = WindowSaveableProbe {
        is_popup: f_bool(&spec.call, "is_popup"),
        is_taskbar_tab: f_bool(&spec.call, "is_taskbar_tab"),
        is_zen_unsynced: f_bool(&spec.call, "is_zen_unsynced"),
        spaces_len: f_opt_u64(&spec.call, "spaces_len").map(|len| len as usize),
    };
    let answer = is_window_saveable(&probe);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::from(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2088 collectUsedTabsFromWindows wiring — the save-flow
/// grouping (:814-831): the Map key order rides the keys list; the
/// falsy-tabs leg iterates nothing; the missing-element leg skips;
/// the replacement KEEPS the first-insertion position (the C7
/// probe). The trio decisions are IN-MODULE compositions (:822/
/// :826 — B348). The observable is the collected-tab list.
pub(in crate::host::equivalence) fn wire_session_manager_collect_used_tabs_from_windows(
    spec: &TraceSpec,
) -> Verdict {
    let windows = f_state_windows(&spec.call["state_windows"]);
    let kept = collect_used_tabs_from_windows(&windows);
    let answer_json = Value::Array(kept.iter().map(collected_json).collect());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2089 collectTabsData wiring — the tabs-and-first-window
/// wiring (:840-848): the tabs leg composes the Q2088 port
/// internally (:841 — B175 affinity) and lands BEFORE the
/// firstWindow reads; the empty windows array THROWS (the Err leg —
/// the partial write, the T2b probe). The observable is the
/// {err, sidebar} envelope over the POST-STATE.
pub(in crate::host::equivalence) fn wire_session_manager_collect_tabs_data(
    spec: &TraceSpec,
) -> Verdict {
    let mut sidebar = f_sidebar_prev(&spec.call["sidebar"]);
    let windows = f_state_windows(&spec.call["state_windows"]);
    let outcome = collect_tabs_data(&mut sidebar, &windows);
    let answer_json = serde_json::json!({
        "err": outcome.is_err(),
        "sidebar": sidebar_json(&sidebar),
    });
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, answer_json),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q2079 getSidebarData wiring — PURE DELEGATION to
/// #sidebarWithoutCloning (:642-644: the body IS the return) — the
/// wire RIDES the Q2072 wiring (the same trace shape, the as-is
/// answer; the b153 delegation convention). The queue
/// port-location (sync/model.rs:1095) is the canonical-name-match
/// artifact — recorded, NOT touched.
pub(in crate::host::equivalence) fn wire_session_manager_get_sidebar_data(
    spec: &TraceSpec,
) -> Verdict {
    wire_session_manager_sidebar_without_cloning(spec)
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The BOOSTS-MANAGER family wirings — slice 6 of the ZenBoosts
//! family (ZenBoostsManager.sys.mjs :44-53 / :106-111 / :119-125 /
//! :132-137 / :144-148 / :156-163 / :195-232 / :240-254 /
//! :262-278 / :288-304 / :312-333 / :495-497 / :532-535 /
//! :543-546 / :1048-1050 — the entry/store cluster; the Rust
//! ports live in manager_ops.rs). The 15 wire-ports: observe (the
//! two-verbatim-topic dispatch + the silent unknown fall-through),
//! notify (the null-subject broadcast), createDomainEntry +
//! getEmptyBoostEntry (the pure factories — the nineteen members
//! VERBATIM, the f64 legs ride the Rust Display form), the
//! domain-entry seams (getOrCreate / get / delete — the redundant
//! has-guard mirrored, not simplified), getActiveBoostId,
//! createNewBoost (the return-null guard divergence RECORDED),
//! the three load positions (the continue-after-error guards; the
//! Map insertion-order records; the created branches wire
//! createNewBoost DIRECTLY through the shared log),
//! areTabsOnRightSide (the dotted pref key VERBATIM) and the two
//! path getters (the join seams).
//!
//! The opaque convention: the boost-entry position renders the
//! FIXED tag «boost-entry» (the value flows through UNTOUCHED —
//! its members are NOT observed at the position; the model-level
//! tag, the glance injected-tag precedent — recorded, not
//! fabricated). Q0523 init is NOT wireable — the queue
//! counterpart is a name-collision artifact (share_dialog::init);
//! the empty original body carries no port of its own (recorded).
//!
//! Slice 7 (the selectors/active/update/disk cluster — 16 wire-ports):
//! applySizeOverride + updateBoostSizeOverride (the f64 matrix — the
//! MARKER call facts decode the non-finite values; the legs ride the
//! Rust Display form), canBoostSite + shareBoost (the ||
//! short-circuits; the dialog open legs), selectorsForMode +
//! updateBoost + registeredBoostForDomain + isValidSharedDomain (the
//! internal ternary; the Q0525 NOT_STARTED seam; the null route),
//! the zap add/remove/clear trio (the VERBATIM guard message; the
//! UNCONDITIONAL updateBoost quirk; the written-state lists), the
//! CSS read/write pair (the makeDirectory-BEFORE-exists order; the
//! disjunctive falsy guard), receiveBoost (the out-param mutation),
//! writeToDisk (the insertion-order records; the UNCONDITIONAL
//! tail) and sanitizeSharedCSS (the pure sanitizer — the
//! backslashes-first order).
//!
//! Slice 8 (the sync/shared cluster — 9 wire-ports): the
//! isSafeSharedSelector guard (the trim-truthy AND brace-free
//! predicate — the consumer-side filter of the Q0565 chain), the
//! backend-sync pair (syncAllBoostsToBackend — the
//! removeAllBoosts-FIRST order + the Map INSERTION order;
//! syncBoostToBackend — the pref/safe-mode && SHORT-CIRCUIT ×2,
//! the 2-leg SET vs 1-leg REMOVE matrix, the null domain
//! VERBATIM), the store pair (readBoostsFromStore — the
//! promise-erasure sequence + the disk-data marker passthrough;
//! saveBoostToStore — the TRUTHY boost guard + the UNCONDITIONAL
//! write/notify tail), boostDataFromShared (the 19-accessor
//! shape-checked adoption + the post-loop chain — the null
//! members/items DROP at the shared-value conversion, the drop
//! observationally equivalent), the activator pair (make-
//! BoostActiveForDomain — the FOUR unconditional tail legs;
//! toggleBoostActiveForDomain — the === STRICT branch + the tail
//! INSIDE the has guard — the Q0545 DIFFERENTIAL) and
//! syncWorkspaceAccents (the window loop + the primary pick +
//! the c-guard — the skip CONTINUES the loop). The guard-exit
//! facts ride Option with the expect INSIDE the callbacks (the
//! b108 null-class lesson).

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::manager_ops::{
    add_zap_selector_to_active, apply_size_override, are_tabs_on_right_side,
    boost_data_from_shared, can_boost_site, clear_zap_selectors_for_active, create_domain_entry,
    create_new_boost, css_path, delete_domain_entry, get_active_boost_id, get_domain_entry,
    get_empty_boost_entry, get_or_create_domain_entry, is_safe_shared_selector,
    is_valid_shared_domain, load_active_boost_from_store, load_boost_from_store,
    load_boosts_from_store, make_boost_active_for_domain, notify, observe, read_boost_css,
    read_boosts_from_store, receive_boost, registered_boost_for_domain,
    remove_zap_selector_to_active, sanitize_shared_css, save_boost_to_store, selectors_for_mode,
    share_boost, store_path, sync_all_boosts_to_backend, sync_boost_to_backend,
    sync_workspace_accents, toggle_boost_active_for_domain, update_boost,
    update_boost_size_override, write_boost_css, write_to_disk, AccentColor, BoostEntry,
    CreatedBoost, DomainBoostsEntry, DomainEntry, EmptyBoostData, EmptyBoostEntry,
    LoadActiveDomainEntry, LoadedActiveBoost, LoadedBoost, NewDomainEntry, SharedValue,
    WriteToDiskBoostEntry, WriteToDiskDomain,
};
use crate::zen::boosts::share_dialog::{ShareBoostData, ShareBoostEntry, ShareDialogBoost};
use serde_json::{json, Value};
use std::cell::RefCell;

/// The opaque boost-entry tag — the FIXED model-level marker for
/// the boost-entry position (the port carries the value UNTOUCHED;
/// its members are NOT observed at the position — the glance
/// injected-tag precedent; recorded, not fabricated).
const BOOST_ENTRY_TAG: &str = "boost-entry";

/// The leg rendering of an Option<&str> seam argument — None rides
/// «null», Some rides the string verbatim (the empty string the
/// bare colon — the b106 raw-verbatim precedent).
fn opt_render(v: Option<&str>) -> &str {
    v.unwrap_or("null")
}

/// The result rendering of an Option<String> carrier member —
/// the string or the JSON null (the Option<&String> form — the
/// ref_option-lint avoidance; the as_ref() call-site precedent).
fn render_opt_string(v: Option<&String>) -> Value {
    match v {
        Some(s) => json!(s),
        None => Value::Null,
    }
}

/// The Map-pairs rendering — the (id, boost-entry) pairs in
/// INSERTION order (the DomainBoostsEntry convention).
fn render_entry_pairs(pairs: &[(String, BoostEntry)]) -> Value {
    Value::Array(
        pairs
            .iter()
            .map(|(id, _)| json!([id, BOOST_ENTRY_TAG]))
            .collect(),
    )
}

/// The domain-entry rendering — { boostEntries, activeBoostId }.
fn render_domain_entry(entry: &NewDomainEntry) -> Value {
    json!({
        "boostEntries": render_entry_pairs(&entry.boost_entries),
        "activeBoostId": render_opt_string(entry.active_boost_id.as_ref()),
    })
}

/// The nineteen-member boost-data rendering — the f64 members ride
/// the json_f64 normalization (integral floats take the INTEGER
/// lexical form — the browser records JSON.stringify(1) as 1).
fn render_boost_data(data: &EmptyBoostData) -> Value {
    json!({
        "boostName": data.boost_name,
        "dotAngleDeg": json_f64(data.dot_angle_deg),
        "dotPos": json!({ "x": json_f64(data.dot_pos.x), "y": json_f64(data.dot_pos.y) }),
        "dotDistance": json_f64(data.dot_distance),
        "secondaryDotAngleDegDelta": json_f64(data.secondary_dot_angle_deg_delta),
        "secondaryDotPos": json!({ "x": json_f64(data.secondary_dot_pos.x), "y": json_f64(data.secondary_dot_pos.y) }),
        "brightness": json_f64(data.brightness),
        "saturation": json_f64(data.saturation),
        "contrast": json_f64(data.contrast),
        "fontFamily": data.font_family,
        "enableColorBoost": data.enable_color_boost,
        "smartInvert": data.smart_invert,
        "autoTheme": data.auto_theme,
        "textCaseOverride": data.text_case_override,
        "sizeOverride": json_f64(data.size_override),
        "zapSelectors": data.zap_selectors,
        "focusSelectors": data.focus_selectors,
        "customCSS": data.custom_css,
        "changeWasMade": data.change_was_made,
    })
}

/// The factory-entry rendering — { boostData: { 19 members } }.
fn render_empty_entry(entry: &EmptyBoostEntry) -> Value {
    json!({ "boostData": render_boost_data(&entry.boost_data) })
}

/// The created-boost rendering — { id, domain, boostEntry } with
/// the CONCRETE factory entry (the opaque tag does NOT apply —
/// the entry is the fresh factory output at this position).
fn render_created(boost: &CreatedBoost) -> Value {
    json!({
        "id": boost.id,
        "domain": render_opt_string(boost.domain.as_ref()),
        "boostEntry": render_empty_entry(&boost.boost_entry),
    })
}

/// The Q0524 observe wiring — the switch mirror: the two
/// VERBATIM topics route to the seam legs; the unknown topic
/// falls through silently (zero legs). The subject rides PLAIN.
pub(in crate::host::equivalence) fn wire_boosts_manager_observe(spec: &TraceSpec) -> Verdict {
    let subject: u64 = serde_json::from_value(spec.call["subject"].clone())
        .expect("the observe trace carries the subject handle");
    let topic: String = serde_json::from_value(spec.call["topic"].clone())
        .expect("the observe trace carries the topic");
    let legs = RefCell::new(Vec::<String>::new());
    observe(
        subject,
        &topic,
        |subj| {
            legs.borrow_mut()
                .push(format!("apply_size_override:{subj}"))
        },
        || legs.borrow_mut().push("sync_workspace_accents".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0550 notify wiring — the single broadcast; the subject is
/// the literal null (None — the K1 differential); the topic
/// VERBATIM. Zero input surface.
pub(in crate::host::equivalence) fn wire_boosts_manager_notify(spec: &TraceSpec) -> Verdict {
    let legs = RefCell::new(Vec::<String>::new());
    notify(|subject, topic| {
        let rendered = match subject {
            Some(s) => s.to_string(),
            None => "null".to_string(),
        };
        legs.borrow_mut()
            .push(format!("notify_observers:{rendered}:{topic}"));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0530 createDomainEntry wiring — the PURE factory (a fresh
/// entry per call; the empty Map renders the empty pair array).
pub(in crate::host::equivalence) fn wire_boosts_manager_create_domain_entry(
    spec: &TraceSpec,
) -> Verdict {
    let answer = create_domain_entry();
    let rendered = render_domain_entry(&answer);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0531 getOrCreateDomainEntry wiring — the member seams over
/// the registeredDomains caller state: absent → create + set + get;
/// present → get only (the identity). The generic carrier instantiates
/// the NewDomainEntry shape.
pub(in crate::host::equivalence) fn wire_boosts_manager_get_or_create_domain_entry(
    spec: &TraceSpec,
) -> Verdict {
    let domain: String = serde_json::from_value(spec.call["domain"].clone())
        .expect("the get-or-create trace carries the domain");
    let entry_present: bool = serde_json::from_value(spec.call["entry_present"].clone())
        .expect("the get-or-create trace carries the presence flag");
    let existing_active: Option<String> =
        serde_json::from_value(spec.call["existing"]["active_boost_id"].clone())
            .expect("the get-or-create trace carries the existing active id");
    let existing_ids: Vec<String> =
        serde_json::from_value(spec.call["existing"]["boost_entry_ids"].clone())
            .expect("the get-or-create trace carries the existing entry ids");
    let legs = RefCell::new(Vec::<String>::new());
    let stored = RefCell::new(NewDomainEntry {
        boost_entries: Vec::new(),
        active_boost_id: None,
    });
    let answer: NewDomainEntry = get_or_create_domain_entry(
        &domain,
        |d| {
            legs.borrow_mut().push(format!("has_domain:{d}"));
            entry_present
        },
        || {
            legs.borrow_mut().push("create_entry".to_string());
            NewDomainEntry {
                boost_entries: Vec::new(),
                active_boost_id: None,
            }
        },
        |d, e| {
            legs.borrow_mut().push(format!("set_domain:{d}"));
            *stored.borrow_mut() = e;
        },
        |d| {
            legs.borrow_mut().push(format!("get_domain:{d}"));
            if entry_present {
                NewDomainEntry {
                    boost_entries: existing_ids
                        .iter()
                        .map(|id| (id.clone(), BoostEntry))
                        .collect(),
                    active_boost_id: existing_active.clone(),
                }
            } else {
                stored.borrow().clone()
            }
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, render_domain_entry(&answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0532 getDomainEntry wiring — absent: null (the get does NOT
/// fire); present: the stored entry as-is. The domain rides raw.
pub(in crate::host::equivalence) fn wire_boosts_manager_get_domain_entry(
    spec: &TraceSpec,
) -> Verdict {
    let domain: String = serde_json::from_value(spec.call["domain"].clone())
        .expect("the get-domain-entry trace carries the domain");
    let entry_present: bool = serde_json::from_value(spec.call["entry_present"].clone())
        .expect("the get-domain-entry trace carries the presence flag");
    let existing_active: Option<String> =
        serde_json::from_value(spec.call["existing"]["active_boost_id"].clone())
            .expect("the get-domain-entry trace carries the existing active id");
    let existing_ids: Vec<String> =
        serde_json::from_value(spec.call["existing"]["boost_entry_ids"].clone())
            .expect("the get-domain-entry trace carries the existing entry ids");
    let legs = RefCell::new(Vec::<String>::new());
    let answer: Option<NewDomainEntry> = get_domain_entry(
        &domain,
        |d| {
            legs.borrow_mut().push(format!("has_domain:{d}"));
            entry_present
        },
        |d| {
            legs.borrow_mut().push(format!("get_domain:{d}"));
            NewDomainEntry {
                boost_entries: existing_ids
                    .iter()
                    .map(|id| (id.clone(), BoostEntry))
                    .collect(),
                active_boost_id: existing_active.clone(),
            }
        },
    );
    let observed = legs.borrow().clone();
    let rendered = match &answer {
        Some(entry) => render_domain_entry(entry),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0533 deleteDomainEntry wiring — the redundant has-guard
/// MIRRORED not simplified; present: has + delete; absent: has
/// only (the delete does NOT fire — the guard witness).
pub(in crate::host::equivalence) fn wire_boosts_manager_delete_domain_entry(
    spec: &TraceSpec,
) -> Verdict {
    let domain: String = serde_json::from_value(spec.call["domain"].clone())
        .expect("the delete-domain-entry trace carries the domain");
    let entry_present: bool = serde_json::from_value(spec.call["entry_present"].clone())
        .expect("the delete-domain-entry trace carries the presence flag");
    let legs = RefCell::new(Vec::<String>::new());
    delete_domain_entry(
        &domain,
        |d| {
            legs.borrow_mut().push(format!("has_domain:{d}"));
            entry_present
        },
        |d| legs.borrow_mut().push(format!("delete_domain:{d}")),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0534 getActiveBoostId wiring — the #getDomainEntry seam leg;
/// entry present: the active id (the string or null); absent: null.
pub(in crate::host::equivalence) fn wire_boosts_manager_get_active_boost_id(
    spec: &TraceSpec,
) -> Verdict {
    let domain: String = serde_json::from_value(spec.call["domain"].clone())
        .expect("the get-active-boost-id trace carries the domain");
    let entry_present: bool = serde_json::from_value(spec.call["entry_present"].clone())
        .expect("the get-active-boost-id trace carries the presence flag");
    let active: Option<String> = serde_json::from_value(spec.call["active_boost_id"].clone())
        .expect("the get-active-boost-id trace carries the active id");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = get_active_boost_id(&domain, |d| {
        legs.borrow_mut().push(format!("get_domain_entry:{d}"));
        if entry_present {
            Some(DomainEntry {
                active_boost_id: active.clone(),
            })
        } else {
            None
        }
    });
    let observed = legs.borrow().clone();
    let rendered = match answer {
        Some(id) => Value::String(id),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0536 getEmptyBoostEntry wiring — the PURE factory; the
/// nineteen members VERBATIM (the f64 legs ride the json_f64
/// normalization). Zero legs.
pub(in crate::host::equivalence) fn wire_boosts_manager_get_empty_boost_entry(
    spec: &TraceSpec,
) -> Verdict {
    let answer = get_empty_boost_entry();
    let rendered = render_empty_entry(&answer);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0537 createNewBoost wiring — the falsy-domain guard (null
/// AND the empty string) logs and RETURNS null (the divergence from
/// the load-siblings RECORDED); the uuid seam fires only on the
/// happy path (the pinned id rides the call fact); the factory call
/// is intra-cluster (no leg); the domain rides verbatim.
pub(in crate::host::equivalence) fn wire_boosts_manager_create_new_boost(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the create-new-boost trace carries the domain (null included)");
    let uuid: String = serde_json::from_value(spec.call["uuid"].clone())
        .expect("the create-new-boost trace carries the pinned uuid");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = create_new_boost(
        domain.as_deref(),
        |msg| legs.borrow_mut().push(format!("console_error:{msg}")),
        || {
            legs.borrow_mut().push("random_uuid".to_string());
            uuid.clone()
        },
        |d| {
            legs.borrow_mut()
                .push(format!("get_or_create_domain:{}", opt_render(d)))
        },
        |d, id, _e| {
            legs.borrow_mut()
                .push(format!("set_boost_entry:{}:{id}", opt_render(d)))
        },
    );
    let observed = legs.borrow().clone();
    let rendered = match &answer {
        Some(boost) => render_created(boost),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0538 loadBoostsFromStore wiring — the falsy-domain guard is
/// ERROR-ONLY (the sequence CONTINUES); the #getDomainEntry leg
/// rides the raw domain; absent: null; present: the records in Map
/// INSERTION order; an empty Map is an EMPTY ARRAY, not null; the
/// opaque boost-entry position rides the fixed tag.
pub(in crate::host::equivalence) fn wire_boosts_manager_load_boosts_from_store(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the load-boosts trace carries the domain (null included)");
    let entry_present: bool = serde_json::from_value(spec.call["entry_present"].clone())
        .expect("the load-boosts trace carries the presence flag");
    let ids: Vec<String> = serde_json::from_value(spec.call["boost_entry_ids"].clone())
        .expect("the load-boosts trace carries the entry ids");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = load_boosts_from_store(
        domain.as_deref(),
        |msg| legs.borrow_mut().push(format!("console_error:{msg}")),
        |d| {
            legs.borrow_mut()
                .push(format!("get_domain_entry:{}", opt_render(d)));
            if entry_present {
                Some(DomainBoostsEntry {
                    boost_entries: ids.iter().map(|id| (id.clone(), BoostEntry)).collect(),
                })
            } else {
                None
            }
        },
    );
    let observed = legs.borrow().clone();
    let rendered = match &answer {
        Some(list) => Value::Array(
            list.iter()
                .map(|b| {
                    json!({
                        "id": b.id,
                        "domain": render_opt_string(b.domain.as_ref()),
                        "boostEntry": BOOST_ENTRY_TAG,
                    })
                })
                .collect(),
        ),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0540 loadBoostFromStore wiring — BOTH guards CONTINUE (the
/// domain-then-id order); the has-branch: the record with the
/// stored entry (the opaque tag); the created-branch: createNewBoost
/// DIRECTLY through the shared log (the creator legs ride the
/// witness in order); the falsy-domain created path yields the
/// creator own null (the JSDoc quirk RECORDED).
pub(in crate::host::equivalence) fn wire_boosts_manager_load_boost_from_store(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the load-boost trace carries the domain (null included)");
    let id: Option<String> = serde_json::from_value(spec.call["id"].clone())
        .expect("the load-boost trace carries the id (null included)");
    let has_result: bool = serde_json::from_value(spec.call["has_boost_result"].clone())
        .expect("the load-boost trace carries the has-boost flag");
    let uuid: String = serde_json::from_value(spec.call["uuid"].clone())
        .expect("the load-boost trace carries the pinned uuid");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = load_boost_from_store(
        domain.as_deref(),
        id.as_deref(),
        |msg: &str| legs.borrow_mut().push(format!("console_error:{msg}")),
        |d| {
            legs.borrow_mut()
                .push(format!("get_or_create_domain:{}", opt_render(d)))
        },
        |d, i| {
            legs.borrow_mut()
                .push(format!("has_boost:{}:{}", opt_render(d), opt_render(i)));
            has_result
        },
        |d, i| {
            legs.borrow_mut()
                .push(format!("get_boost:{}:{}", opt_render(d), opt_render(i)));
            BoostEntry
        },
        |d| {
            create_new_boost(
                d,
                |msg| legs.borrow_mut().push(format!("console_error:{msg}")),
                || {
                    legs.borrow_mut().push("random_uuid".to_string());
                    uuid.clone()
                },
                |dd| {
                    legs.borrow_mut()
                        .push(format!("get_or_create_domain:{}", opt_render(dd)))
                },
                |dd, i2, _e| {
                    legs.borrow_mut()
                        .push(format!("set_boost_entry:{}:{i2}", opt_render(dd)))
                },
            )
        },
    );
    let observed = legs.borrow().clone();
    let rendered = match &answer {
        Some(LoadedBoost::Existing {
            id: rid,
            domain: rdom,
            ..
        }) => json!({
            "id": render_opt_string(rid.as_ref()),
            "domain": render_opt_string(rdom.as_ref()),
            "boostEntry": BOOST_ENTRY_TAG,
        }),
        Some(LoadedBoost::Created(boost)) => render_created(boost),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0541 loadActiveBoostFromStore wiring — the falsy-domain
/// guard CONTINUES; the #getDomainEntry leg; absent entry: null (the
/// create does NOT fire); the EMPTY map: createNewBoost AS-IS; the
/// has(activeBoostId) branch: the record (the has→get pair collapses
/// into ONE find); the null activeBoostId skips (has(null) false);
/// the set-but-absent key falls through to null.
pub(in crate::host::equivalence) fn wire_boosts_manager_load_active_boost_from_store(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the load-active trace carries the domain (null included)");
    let entry_present: bool = serde_json::from_value(spec.call["entry_present"].clone())
        .expect("the load-active trace carries the presence flag");
    let ids: Vec<String> = serde_json::from_value(spec.call["boost_entry_ids"].clone())
        .expect("the load-active trace carries the entry ids");
    let active: Option<String> = serde_json::from_value(spec.call["active_boost_id"].clone())
        .expect("the load-active trace carries the active id");
    let uuid: String = serde_json::from_value(spec.call["uuid"].clone())
        .expect("the load-active trace carries the pinned uuid");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = load_active_boost_from_store(
        domain.as_deref(),
        |msg| legs.borrow_mut().push(format!("console_error:{msg}")),
        |d| {
            legs.borrow_mut()
                .push(format!("get_domain_entry:{}", opt_render(d)));
            if entry_present {
                Some(LoadActiveDomainEntry {
                    boost_entries: ids.iter().map(|id| (id.clone(), BoostEntry)).collect(),
                    active_boost_id: active.clone(),
                })
            } else {
                None
            }
        },
        |d| {
            create_new_boost(
                d,
                |msg| legs.borrow_mut().push(format!("console_error:{msg}")),
                || {
                    legs.borrow_mut().push("random_uuid".to_string());
                    uuid.clone()
                },
                |dd| {
                    legs.borrow_mut()
                        .push(format!("get_or_create_domain:{}", opt_render(dd)))
                },
                |dd, i2, _e| {
                    legs.borrow_mut()
                        .push(format!("set_boost_entry:{}:{i2}", opt_render(dd)))
                },
            )
        },
    );
    let observed = legs.borrow().clone();
    let rendered = match &answer {
        Some(LoadedActiveBoost::Created(boost)) => render_created(boost),
        Some(LoadedActiveBoost::Active {
            id: rid,
            domain: rdom,
            ..
        }) => json!({
            "id": render_opt_string(rid.as_ref()),
            "domain": render_opt_string(rdom.as_ref()),
            "boostEntry": BOOST_ENTRY_TAG,
        }),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0573 areTabsOnRightSide wiring — the pref key VERBATIM
/// (dots, NOT underscores); the answer returns verbatim (no
/// coercion); zero input surface.
pub(in crate::host::equivalence) fn wire_boosts_manager_are_tabs_on_right_side(
    spec: &TraceSpec,
) -> Verdict {
    let value: bool = serde_json::from_value(spec.call["value"].clone())
        .expect("the are-tabs trace carries the pref value");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = are_tabs_on_right_side(|key| {
        legs.borrow_mut().push(format!("get_bool_pref:{key}"));
        value
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0553 storePath wiring — the getter joins the profile dir
/// with the saveFilename constant via the join seam (the witness
/// convention «a/b»).
pub(in crate::host::equivalence) fn wire_boosts_manager_store_path(spec: &TraceSpec) -> Verdict {
    let profile: String = serde_json::from_value(spec.call["profile_dir"].clone())
        .expect("the store-path trace carries the profile dir");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = store_path(&profile, |a, b| {
        legs.borrow_mut().push(format!("join:{a}:{b}"));
        format!("{a}/{b}")
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0554 cssPath wiring — the sibling getter; the same seam
/// convention as the store_path sibling.
pub(in crate::host::equivalence) fn wire_boosts_manager_css_path(spec: &TraceSpec) -> Verdict {
    let profile: String = serde_json::from_value(spec.call["profile_dir"].clone())
        .expect("the css-path trace carries the profile dir");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = css_path(&profile, |a, b| {
        legs.borrow_mut().push(format!("join:{a}:{b}"));
        format!("{a}/{b}")
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

// --- slice 7: the selectors/active/update/disk cluster (16 ports) ---

/// The f64 call-fact decoder — the trace carries the number OR the
/// MARKER string («nan» / «inf» / «-inf»; JSON cannot carry the
/// non-finite values; the -0 class cannot ride a JSON call fact
/// (JSON.stringify(-0) = «0») — documented, NOT traced).
fn f64_from_call(v: Value) -> f64 {
    if let Value::String(s) = &v {
        match s.as_str() {
            "nan" => return f64::NAN,
            "inf" => return f64::INFINITY,
            "-inf" => return f64::NEG_INFINITY,
            _ => {}
        }
    }
    serde_json::from_value(v).expect("the trace carries the f64 (number or marker string)")
}

/// The f64 leg rendering — the Rust Display form (integral floats
/// take the INTEGER lexical form — 55 rides «55», 1 rides «1»; the
/// decimal form for 2.5 / 0.5 — the json_f64 discipline in leg form).
fn render_f64_leg(v: f64) -> String {
    format!("{v}")
}

/// The Option<u64> leg rendering — Some rides the number, None rides
/// «null» (the opt_render sibling for the u64 handle seams).
fn render_opt_u64(v: Option<u64>) -> String {
    match v {
        Some(n) => n.to_string(),
        None => "null".to_string(),
    }
}

/// The list leg rendering — the empty created list rides «[]» (the
/// selectors_for_mode set_key leg; the non-empty case never fires —
/// the set runs only on the absent branch).
fn render_list_leg(list: &[String]) -> String {
    if list.is_empty() {
        "[]".to_string()
    } else {
        list.join(",")
    }
}

/// The Option<Vec<String>> result rendering — the list or the JSON
/// null (the clear_zap per-key gate — null = the mode gate SKIPPED
/// the key; the Option<&Vec<String>> form — the ref_option-lint
/// avoidance, the render_opt_string precedent).
fn render_opt_list(v: Option<&Vec<String>>) -> Value {
    match v {
        Some(list) => json!(list),
        None => Value::Null,
    }
}

/// The Q0528 applySizeOverride wiring — the || SHORT-CIRCUIT guards
/// (the falsy domain AND the missing browser return BEFORE the
/// registered leg); the registered leg FIRES even when it refuses;
/// guard-true: the load leg (the f64 rideback) THEN the in-family
/// update leg (the leg rides the Rust Display form).
pub(in crate::host::equivalence) fn wire_boosts_manager_apply_size_override(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the apply-size trace carries the domain (null included)");
    let browser: Option<u64> = serde_json::from_value(spec.call["browser"].clone())
        .expect("the apply-size trace carries the browser handle (null included)");
    let registered: bool = serde_json::from_value(spec.call["registered"].clone())
        .expect("the apply-size trace carries the registered flag");
    let size = f64_from_call(spec.call["size"].clone());
    let legs = RefCell::new(Vec::<String>::new());
    apply_size_override(
        domain.as_deref(),
        browser,
        |d| {
            legs.borrow_mut()
                .push(format!("registered_boost_for_domain:{d}"));
            registered
        },
        |d| {
            legs.borrow_mut().push(format!("load_size_override:{d}"));
            size
        },
        |b, s| {
            legs.borrow_mut().push(format!(
                "update_boost_size_override:{b}:{}",
                render_f64_leg(s)
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0529 updateBoostSizeOverride wiring — the f64 TRUTHINESS
/// guard (the JS && mirror) + the EXPLICIT isFinite + the
/// (sizeOverride !== 1 || disable) comparison; guard-true → the
/// setZoom chain leg. The MARKER call facts decode the non-finite
/// values; -0 cannot ride a JSON call fact (documented, NOT traced).
pub(in crate::host::equivalence) fn wire_boosts_manager_update_boost_size_override(
    spec: &TraceSpec,
) -> Verdict {
    let browser: u64 = serde_json::from_value(spec.call["browser"].clone())
        .expect("the update-size trace carries the browser handle");
    let size_override = f64_from_call(spec.call["size_override"].clone());
    let disable: bool = serde_json::from_value(spec.call["disable"].clone())
        .expect("the update-size trace carries the disable flag");
    let legs = RefCell::new(Vec::<String>::new());
    update_boost_size_override(browser, size_override, disable, |b, s| {
        legs.borrow_mut()
            .push(format!("set_zoom:{b}:{}", render_f64_leg(s)));
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0560 canBoostSite wiring — the guard !uri || !uri.schemeIs
/// (BOTH legs host-resolved: the uri presence + the method presence
/// — None = the method MISSING on the object); the || SHORT-CIRCUIT
/// over the two scheme checks (the second call ONLY when the first
/// is falsy); the scheme literals ride the port VERBATIM. The
/// GUARD-EXIT cells carry NO later facts (uri_absent: no scheme
/// presence; method_absent: no scheme results — the checks never
/// fire) — the trace facts ride Option<bool>.
pub(in crate::host::equivalence) fn wire_boosts_manager_can_boost_site(
    spec: &TraceSpec,
) -> Verdict {
    let uri_present: bool = serde_json::from_value(spec.call["uri_present"].clone())
        .expect("the can-boost trace carries the uri presence");
    let scheme_is_missing: Option<bool> =
        serde_json::from_value(spec.call["scheme_is_missing"].clone())
            .expect("the can-boost trace carries the method presence (null when the uri guard already returned)");
    let http_result: Option<bool> = serde_json::from_value(spec.call["http_result"].clone())
        .expect(
            "the can-boost trace carries the http result (null when the scheme checks never fire)",
        );
    let https_result: Option<bool> = serde_json::from_value(spec.call["https_result"].clone())
        .expect(
            "the can-boost trace carries the https result (null when the scheme checks never fire)",
        );
    let legs = RefCell::new(Vec::<String>::new());
    let answer = if scheme_is_missing.unwrap_or(false) {
        can_boost_site(uri_present, None::<fn(&str) -> bool>)
    } else {
        can_boost_site(
            uri_present,
            Some(|scheme: &str| {
                legs.borrow_mut().push(format!("scheme_is:{scheme}"));
                if scheme == "http" {
                    http_result.expect("the scheme-check cells carry the http result")
                } else {
                    https_result.expect("the scheme-check cells carry the https result")
                }
            }),
        )
    };
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0562 shareBoost wiring — ONE delegation: the gDialogBox.open
/// with the VERBATIM chrome URL; the RETURN passes the open result
/// through UNCHANGED (the JS Promise is host-side); the boost
/// renders the OBSERVED members id + domain — the boostEntry member
/// is opaque (the carrier minimal-constructs it — NOT observed at
/// the position); the default browser = null rides the caller's
/// Option.
pub(in crate::host::equivalence) fn wire_boosts_manager_share_boost(spec: &TraceSpec) -> Verdict {
    let parent_window: u64 = serde_json::from_value(spec.call["parent_window"].clone())
        .expect("the share-boost trace carries the parent window handle");
    let browser: Option<u64> = serde_json::from_value(spec.call["browser"].clone())
        .expect("the share-boost trace carries the browser (null included)");
    let id: String = serde_json::from_value(spec.call["boost"]["id"].clone())
        .expect("the share-boost trace carries the boost id");
    let domain: String = serde_json::from_value(spec.call["boost"]["domain"].clone())
        .expect("the share-boost trace carries the boost domain");
    let open_result: u64 = serde_json::from_value(spec.call["open_result"].clone())
        .expect("the share-boost trace carries the open result");
    let boost = ShareDialogBoost {
        id: id.clone(),
        domain: domain.clone(),
        boost_entry: ShareBoostEntry {
            boost_data: ShareBoostData {
                boost_name: String::new(),
            },
        },
    };
    let legs = RefCell::new(Vec::<String>::new());
    let answer = share_boost(parent_window, &boost, browser, |url, args| {
        legs.borrow_mut().push(format!(
            "open:{url}:{}:{}:{}:{}",
            args.parent_window,
            render_opt_u64(args.browser),
            args.boost.id,
            args.boost.domain
        ));
        open_result
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0542 selectorsForMode wiring — the INTERNAL ternary (the
/// literals VERBATIM; the comparison CASE-SENSITIVE — «FOCUS» and
/// «» take the else leg); the falsy guard: None = absent → the []
/// CREATE fires; Some([]) is TRUTHY → as-is; the read→write→read
/// sequence COLLAPSES into read→(write)→unwrap (the has→get
/// collapse precedent).
pub(in crate::host::equivalence) fn wire_boosts_manager_selectors_for_mode(
    spec: &TraceSpec,
) -> Verdict {
    let mode: String = serde_json::from_value(spec.call["mode"].clone())
        .expect("the selectors trace carries the mode");
    let value: Option<Vec<String>> = serde_json::from_value(spec.call["value"].clone())
        .expect("the selectors trace carries the value (null included)");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = selectors_for_mode(
        &mode,
        |key| {
            legs.borrow_mut().push(format!("get_key:{key}"));
            value.clone()
        },
        |key, list| {
            legs.borrow_mut()
                .push(format!("set_key:{key}:{}", render_list_leg(&list)));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, json!(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0549 updateBoost wiring — the DESTRUCTURE members ride the
/// arguments (the falsy id REACHABLE — the editor passes raw
/// records); leg 1 getOrCreate (the result NOT captured —
/// idempotent); leg 2 the Map set (the null key VERBATIM); leg 3
/// the Q0525 NOT_STARTED seam (the unported-covering rule; the raw
/// falsy domain flows in); leg 4 the Q0550 notify COMPOSED DIRECTLY
/// («zen-boosts-update» rides inside). The entry carrier
/// instantiates the opaque BoostEntry (NOT observed at the
/// position).
pub(in crate::host::equivalence) fn wire_boosts_manager_update_boost(spec: &TraceSpec) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the update-boost trace carries the domain (null included)");
    let id: Option<String> = serde_json::from_value(spec.call["id"].clone())
        .expect("the update-boost trace carries the id (null included)");
    let legs = RefCell::new(Vec::<String>::new());
    update_boost(
        domain.as_deref(),
        id.as_deref(),
        BoostEntry,
        |d| {
            legs.borrow_mut()
                .push(format!("get_or_create_domain:{}", opt_render(d)));
        },
        |d, i, _e| {
            legs.borrow_mut().push(format!(
                "set_boost_entry:{}:{}",
                opt_render(d),
                opt_render(i)
            ));
        },
        |d| {
            legs.borrow_mut()
                .push(format!("sync_boost_to_backend:{}", opt_render(d)));
        },
        |subject, topic| {
            let rendered = match subject {
                Some(s) => s.to_string(),
                None => "null".to_string(),
            };
            legs.borrow_mut()
                .push(format!("notify_observers:{rendered}:{topic}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0559 registeredBoostForDomain wiring — the falsy-carrying
/// domain (the null route REACHABLE through updateBoost →
/// syncBoostToBackend(null) → has(null) = false); leg 2 ONLY when
/// the entry is present (the guard-first order — the load leg NEVER
/// fires without the entry); the chain RIDES BACK through the bool
/// seam. The generic instantiates the opaque BoostEntry. The
/// entry-absent cells carry NO change-was-made fact (the load leg
/// never fires) — the fact rides Option<bool>.
pub(in crate::host::equivalence) fn wire_boosts_manager_registered_boost_for_domain(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the registered trace carries the domain (null included)");
    let entry_present: bool = serde_json::from_value(spec.call["entry_present"].clone())
        .expect("the registered trace carries the presence flag");
    let change_was_made: Option<bool> = serde_json::from_value(spec.call["change_was_made"].clone())
        .expect("the registered trace carries the change-was-made flag (null when the entry guard already returned)");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = registered_boost_for_domain(
        domain.as_deref(),
        |d| {
            legs.borrow_mut()
                .push(format!("get_domain_entry:{}", opt_render(d)));
            if entry_present {
                Some(BoostEntry)
            } else {
                None
            }
        },
        |d| {
            legs.borrow_mut()
                .push(format!("load_active_change_was_made:{}", opt_render(d)));
            change_was_made.expect("the entry-present cells carry the change-was-made fact")
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0563 isValidSharedDomain wiring — the typeof guard + the ||
/// SHORT-CIRCUIT (the regex NEVER evaluates for None); the VERBATIM
/// pattern (the {1,253} QUANTIFIER rejects «» and 254+ characters);
/// the URL leg COMPOSES the early url port (the template port-side);
/// the seam None = the WHATWG constructor THREW → the catch leg.
pub(in crate::host::equivalence) fn wire_boosts_manager_is_valid_shared_domain(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the shared-domain trace carries the domain (null included)");
    let sea_host: Option<String> = serde_json::from_value(spec.call["sea_host"].clone())
        .expect("the shared-domain trace carries the seam host (null included)");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = is_valid_shared_domain(domain.as_deref(), |built| {
        legs.borrow_mut().push(format!("url_host:{built}"));
        sea_host.clone()
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0543 addZapSelectorToActive wiring — the falsy guard (the
/// VERBATIM message then SILENT return); the DEFAULT PARAMETER
/// mode = «zap» resolves port-side; the INCLUDES-CHECK is port-side
/// (an existing selector does NOT duplicate); the updateBoost leg
/// receives the SAME handle; the mutation rides the returned final
/// list (the written-state convention).
pub(in crate::host::equivalence) fn wire_boosts_manager_add_zap_selector_to_active(
    spec: &TraceSpec,
) -> Verdict {
    let selector: String = serde_json::from_value(spec.call["selector"].clone())
        .expect("the add-zap trace carries the selector");
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the add-zap trace carries the domain (null included)");
    let mode: Option<String> = serde_json::from_value(spec.call["mode"].clone())
        .expect("the add-zap trace carries the mode (null included)");
    let boost_handle: Option<u64> = serde_json::from_value(spec.call["boost_handle"].clone())
        .expect("the add-zap trace carries the boost handle (null included)");
    let entries: Vec<String> = serde_json::from_value(spec.call["entries"].clone())
        .expect("the add-zap trace carries the entries");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = add_zap_selector_to_active(
        &selector,
        domain.as_deref(),
        mode.as_deref(),
        |msg| legs.borrow_mut().push(format!("console_error:{msg}")),
        |d| {
            legs.borrow_mut()
                .push(format!("load_active_boost:{}", opt_render(d)));
            boost_handle
        },
        |mode_text, handle| {
            legs.borrow_mut()
                .push(format!("selectors_for_mode:{mode_text}:{handle}"));
            entries.clone()
        },
        |handle| legs.borrow_mut().push(format!("update_boost:{handle}")),
    );
    let observed = legs.borrow().clone();
    let rendered = match &answer {
        Some(list) => json!(list),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0544 removeZapSelectorToActive wiring — the MIRROR of the
/// adder (the SAME guard with the SAME VERBATIM message; the
/// indexOf/splice pair is port-side — the FIRST occurrence only,
/// duplicates keep the tail); QUIRK: the updateBoost leg runs
/// UNCONDITIONALLY after the guard — even when the selector was
/// absent and nothing changed.
pub(in crate::host::equivalence) fn wire_boosts_manager_remove_zap_selector_to_active(
    spec: &TraceSpec,
) -> Verdict {
    let selector: String = serde_json::from_value(spec.call["selector"].clone())
        .expect("the remove-zap trace carries the selector");
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the remove-zap trace carries the domain (null included)");
    let mode: Option<String> = serde_json::from_value(spec.call["mode"].clone())
        .expect("the remove-zap trace carries the mode (null included)");
    let boost_handle: Option<u64> = serde_json::from_value(spec.call["boost_handle"].clone())
        .expect("the remove-zap trace carries the boost handle (null included)");
    let entries: Vec<String> = serde_json::from_value(spec.call["entries"].clone())
        .expect("the remove-zap trace carries the entries");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = remove_zap_selector_to_active(
        &selector,
        domain.as_deref(),
        mode.as_deref(),
        |msg| legs.borrow_mut().push(format!("console_error:{msg}")),
        |d| {
            legs.borrow_mut()
                .push(format!("load_active_boost:{}", opt_render(d)));
            boost_handle
        },
        |mode_text, handle| {
            legs.borrow_mut()
                .push(format!("selectors_for_mode:{mode_text}:{handle}"));
            entries.clone()
        },
        |handle| legs.borrow_mut().push(format!("update_boost:{handle}")),
    );
    let observed = legs.borrow().clone();
    let rendered = match &answer {
        Some(list) => json!(list),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0556 readBoostCSS wiring — the TEMPLATE «{id}.css» is
/// port-side (the exact bytes pinned); the directoryPath = the
/// #cssPath member read is CALLER-SIDE wiring; the ORDER quirk
/// pinned: the makeDirectory leg ALWAYS runs BEFORE the exists
/// check; the falsy-resolve case maps to None (the JS return null).
pub(in crate::host::equivalence) fn wire_boosts_manager_read_boost_css(
    spec: &TraceSpec,
) -> Verdict {
    let id: String =
        serde_json::from_value(spec.call["id"].clone()).expect("the read-css trace carries the id");
    let css_directory: String = serde_json::from_value(spec.call["css_directory"].clone())
        .expect("the read-css trace carries the css directory");
    let exists_flag: bool = serde_json::from_value(spec.call["exists"].clone())
        .expect("the read-css trace carries the exists flag");
    let css: Option<String> = serde_json::from_value(spec.call["css"].clone())
        .expect("the read-css trace carries the css (null included)");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = read_boost_css(
        &id,
        &css_directory,
        |a, b| {
            legs.borrow_mut().push(format!("join:{a}:{b}"));
            format!("{a}/{b}")
        },
        |dir| legs.borrow_mut().push(format!("make_directory:{dir}")),
        |path| {
            legs.borrow_mut().push(format!("exists:{path}"));
            exists_flag
        },
        |path| {
            legs.borrow_mut().push(format!("read_utf8:{path}"));
            css.clone().expect("the exists branch carries the css fact")
        },
    );
    let observed = legs.borrow().clone();
    let rendered = match &answer {
        Some(text) => Value::String(text.clone()),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0558 writeBoostCSS wiring — the guard is the DISJUNCTION
/// (null AND the empty string AND the WHITESPACE-ONLY string all
/// take the DELETION path; the deletion path checks exists FIRST —
/// absent → silent return); the write path runs makeDirectory →
/// writeUTF8 with NO exists check; the TEMPLATE is port-side. The
/// floating-promise caller quirk is documented at the port. The
/// write-path cell carries NO exists fact (the check is
/// deletion-path-only) — the fact rides Option<bool>.
pub(in crate::host::equivalence) fn wire_boosts_manager_write_boost_css(
    spec: &TraceSpec,
) -> Verdict {
    let id: String = serde_json::from_value(spec.call["id"].clone())
        .expect("the write-css trace carries the id");
    let css: Option<String> = serde_json::from_value(spec.call["css"].clone())
        .expect("the write-css trace carries the css (null included)");
    let css_directory: String = serde_json::from_value(spec.call["css_directory"].clone())
        .expect("the write-css trace carries the css directory");
    let exists_flag: Option<bool> = serde_json::from_value(spec.call["exists"].clone())
        .expect("the write-css trace carries the exists flag (null on the write path — the exists check is deletion-path-only)");
    let legs = RefCell::new(Vec::<String>::new());
    write_boost_css(
        &id,
        css.as_deref(),
        &css_directory,
        |a, b| {
            legs.borrow_mut().push(format!("join:{a}:{b}"));
            format!("{a}/{b}")
        },
        |path| {
            legs.borrow_mut().push(format!("exists:{path}"));
            exists_flag.expect("the deletion-path cells carry the exists fact")
        },
        |path| legs.borrow_mut().push(format!("remove:{path}")),
        |dir| legs.borrow_mut().push(format!("make_directory:{dir}")),
        |path, css_text| {
            legs.borrow_mut()
                .push(format!("write_utf8:{path}:{css_text}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0564 receiveBoost wiring — the guard consumes the
/// OPTIONAL-CHAIN value shared?.domain (None = the chain yielded
/// undefined — the Q0563 DONE port decides, wired as a seam); the
/// chrome URL literal VERBATIM PORT-SIDE; the ARGS OBJECT is the
/// OUT-PARAM MUTATION (the open seam RETURNS the final written
/// state — the B251 written-state convention); the URL template
/// «https://{domain}/» is port-side. The guard-exit cells carry NO
/// added fact (the open leg never fires) — the fact rides
/// Option<bool>.
pub(in crate::host::equivalence) fn wire_boosts_manager_receive_boost(spec: &TraceSpec) -> Verdict {
    let shared_domain: Option<String> = serde_json::from_value(spec.call["shared_domain"].clone())
        .expect("the receive trace carries the shared domain (null included)");
    let parent_window: u64 = serde_json::from_value(spec.call["parent_window"].clone())
        .expect("the receive trace carries the parent window handle");
    let shared_handle: u64 = serde_json::from_value(spec.call["shared_handle"].clone())
        .expect("the receive trace carries the shared handle");
    let author: Option<String> = serde_json::from_value(spec.call["author"].clone())
        .expect("the receive trace carries the author (null included)");
    let valid: bool = serde_json::from_value(spec.call["valid"].clone())
        .expect("the receive trace carries the validity flag");
    let added: Option<bool> = serde_json::from_value(spec.call["added"].clone()).expect(
        "the receive trace carries the added flag (null when the validity guard already returned)",
    );
    let legs = RefCell::new(Vec::<String>::new());
    let answer = receive_boost(
        shared_domain.as_deref(),
        parent_window,
        shared_handle,
        author.as_deref(),
        |d| {
            legs.borrow_mut()
                .push(format!("is_valid_shared_domain:{}", opt_render(d)));
            valid
        },
        |parent, url, shared, aut| {
            legs.borrow_mut().push(format!(
                "open_dialog:{parent}:{url}:{shared}:{}",
                opt_render(aut)
            ));
            added.expect("the valid cells carry the added fact")
        },
        |url| {
            legs.borrow_mut()
                .push(format!("open_and_change_to_tab:{url}"))
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0547 clearZapSelectorsForActive wiring — the SIBLING of the
/// zap pair (the SAME guard with the SAME VERBATIM message; the TWO
/// default parameters mode/selectors; the mode gates SKIP keys —
/// «focus» skips the zap key, «zap» skips the focus key; the clear
/// LAMBDA is a PURE computation — the MEMBERSHIP filter removes
/// EVERY occurrence, duplicates included; the current lists ride as
/// PARAMETERS (None = the undefined field → the ?? [] default
/// port-side); the per-key outcome rides the returned carrier
/// (null = the mode gate SKIPPED the key).
pub(in crate::host::equivalence) fn wire_boosts_manager_clear_zap_selectors_for_active(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the clear-zap trace carries the domain (null included)");
    let mode: Option<String> = serde_json::from_value(spec.call["mode"].clone())
        .expect("the clear-zap trace carries the mode (null included)");
    let selectors: Option<Vec<String>> = serde_json::from_value(spec.call["selectors"].clone())
        .expect("the clear-zap trace carries the selectors (null included)");
    let zap_selectors: Option<Vec<String>> =
        serde_json::from_value(spec.call["zap_selectors"].clone())
            .expect("the clear-zap trace carries the zap selectors (null included)");
    let focus_selectors: Option<Vec<String>> =
        serde_json::from_value(spec.call["focus_selectors"].clone())
            .expect("the clear-zap trace carries the focus selectors (null included)");
    let boost_handle: Option<u64> = serde_json::from_value(spec.call["boost_handle"].clone())
        .expect("the clear-zap trace carries the boost handle (null included)");
    let legs = RefCell::new(Vec::<String>::new());
    let answer = clear_zap_selectors_for_active(
        domain.as_deref(),
        mode.as_deref(),
        selectors,
        zap_selectors,
        focus_selectors,
        |msg| legs.borrow_mut().push(format!("console_error:{msg}")),
        |d| {
            legs.borrow_mut()
                .push(format!("load_active_boost:{}", opt_render(d)));
            boost_handle
        },
        |handle| legs.borrow_mut().push(format!("update_boost:{handle}")),
    );
    let observed = legs.borrow().clone();
    let rendered = match &answer {
        Some(outcome) => json!({
            "zapSelectors": render_opt_list(outcome.zap_selectors.as_ref()),
            "focusSelectors": render_opt_list(outcome.focus_selectors.as_ref()),
        }),
        None => Value::Null,
    };
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, rendered),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0557 writeToDisk wiring — the TWO-level iteration (domains →
/// boost entries; INSERTION order); the per-entry THREE-leg chain:
/// structuredClone (the seam — the host deep-clones; the leg rides
/// the map-order id queue — the seam receives the ENTRY, the wire
/// supplies the id from the trace facts) → the delete leg PORT-SIDE
/// on the carrier (the disk copy loses the member — renders {}) →
/// the writeBoostCSS leg with the ORIGINAL css (NOT the deleted
/// clone's — the Q0558 DONE port host-wired as the seam); the
/// activeBoostId ?? null identity; the UNCONDITIONAL tail (the
/// empty map still fires the file-data write + saveSoon); the
/// written object rides the set_file_data seam as the compact JSON
/// of the [[domain, {activeBoostId, boostEntries}]] pairs in
/// INSERTION order.
pub(in crate::host::equivalence) fn wire_boosts_manager_write_to_disk(spec: &TraceSpec) -> Verdict {
    let map_value = spec.call["map"].clone();
    let pairs = map_value
        .as_array()
        .expect("the write-to-disk trace carries the map array");
    let mut map: Vec<(String, WriteToDiskDomain)> = Vec::new();
    for pair in pairs {
        let domain: String =
            serde_json::from_value(pair[0].clone()).expect("the map pair carries the domain");
        let record = &pair[1];
        let active: Option<String> = serde_json::from_value(record["active_boost_id"].clone())
            .expect("the map record carries the active id (null included)");
        let entries_value = record["boost_entries"]
            .as_array()
            .expect("the map record carries the boost entries array");
        let mut entries = Vec::new();
        for e in entries_value {
            let id: String =
                serde_json::from_value(e[0].clone()).expect("the entry pair carries the id");
            let css: Option<String> = serde_json::from_value(e[1]["custom_css"].clone())
                .expect("the entry pair carries the custom css (null included)");
            entries.push((id, WriteToDiskBoostEntry { custom_css: css }));
        }
        map.push((
            domain,
            WriteToDiskDomain {
                active_boost_id: active,
                boost_entries: entries,
            },
        ));
    }
    let mut id_order = Vec::new();
    for (_, entry) in &map {
        for (id, _) in &entry.boost_entries {
            id_order.push(id.clone());
        }
    }
    let legs = RefCell::new(Vec::<String>::new());
    let idx = RefCell::new(0usize);
    write_to_disk(
        &map,
        |entry: &WriteToDiskBoostEntry| {
            let i = *idx.borrow();
            let id = id_order
                .get(i)
                .cloned()
                .expect("the structured_clone legs ride the map order");
            *idx.borrow_mut() = i + 1;
            legs.borrow_mut().push(format!("structured_clone:{id}"));
            WriteToDiskBoostEntry {
                custom_css: entry.custom_css.clone(),
            }
        },
        |id, css| {
            legs.borrow_mut()
                .push(format!("write_boost_css:{id}:{}", opt_render(css)));
        },
        |obj| {
            let mut arr = Vec::new();
            for (domain, entry) in &obj {
                let mut boosts = Vec::new();
                for (id, _) in &entry.boost_entries {
                    boosts.push(json!([id, {}]));
                }
                arr.push(json!([
                    domain,
                    {
                        "activeBoostId": render_opt_string(entry.active_boost_id.as_ref()),
                        "boostEntries": boosts,
                    }
                ]));
            }
            legs.borrow_mut()
                .push(format!("set_file_data:{}", Value::Array(arr)));
        },
        || legs.borrow_mut().push("save_soon".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0567 sanitizeSharedCSS wiring — the PURE sanitizer (zero
/// legs); the backslashes-FIRST order (the CSS-parser rationale);
/// the falsy coercion; the SINGLE-SPACE @import replacement (NOT
/// empty); the \b word boundaries («@importfoo» and «ximage-set(y)»
/// SURVIVE); the alternation order url|src|image-set|image; the
/// class stops at the FIRST ); the OPTIONAL closing paren. The
/// regexes ride the port VERBATIM.
pub(in crate::host::equivalence) fn wire_boosts_manager_sanitize_shared_css(
    spec: &TraceSpec,
) -> Verdict {
    let css: Option<String> = serde_json::from_value(spec.call["css"].clone())
        .expect("the sanitize trace carries the css (null included)");
    let answer = sanitize_shared_css(css.as_deref());
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::String(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

// --- slice 8: the sync/shared cluster (9 ports) ---

/// The JSON→SharedValue conversion — the boostDataFromShared call
/// fact carries the shared data as JSON; the port's accessor seam
/// returns the SharedValue enum. The NULL members/items DROP at
/// the conversion (the enum carries no Null member — recorded):
/// the drop is OBSERVATIONALLY EQUIVALENT — the accessor None is
/// the JS undefined/null/missing class (sameShape rejects it for
/// EVERY template type → skip) and the object merge skips a null
/// member (the typeof mismatch). The JSON numbers are finite by
/// the format (the NaN/Infinity class cannot ride — the
/// f64_from_call marker precedent; the string→Number path carries
/// the «1e999» form as a STRING fact).
fn shared_value_from_json(v: &Value) -> Option<SharedValue> {
    match v {
        Value::Null => None,
        Value::Bool(b) => Some(SharedValue::Bool(*b)),
        Value::Number(n) => Some(SharedValue::Number(
            n.as_f64().expect("the trace carries a finite JSON number"),
        )),
        Value::String(s) => Some(SharedValue::Str(s.clone())),
        Value::Array(items) => {
            let mut converted = Vec::new();
            for item in items {
                if let Some(shared) = shared_value_from_json(item) {
                    converted.push(shared);
                }
            }
            Some(SharedValue::Array(converted))
        }
        Value::Object(map) => {
            let mut converted = Vec::new();
            for (key, item) in map {
                if let Some(shared) = shared_value_from_json(item) {
                    converted.push((key.clone(), shared));
                }
            }
            Some(SharedValue::Object(converted))
        }
    }
}

/// The wire-local accent-colour carrier (the derive precedent) —
/// the fixed-schema form of the port AccentColor: c = the [r, g,
/// b] octet array OR null (the missing/falsy c — the primary?.c
/// guard skips); is_primary the host-resolved truthiness. The JS
/// arity/type quirks (c = [] / c = «abc») are NOT representable
/// (the IDL arity contract — recorded in the port doc; NOT
/// traced) — a malformed fact fails the decode LOUDLY (the
/// expect).
#[derive(serde::Deserialize)]
struct AccentColorFact {
    c: Option<[u8; 3]>,
    is_primary: bool,
}

/// The Q0568 isSafeSharedSelector wiring — the PURE guard (zero
/// legs): the trim-truthy AND the brace-free conjunction; the
/// consumer-side filter predicate of the Q0565 post-loop chain.
pub(in crate::host::equivalence) fn wire_boosts_manager_is_safe_shared_selector(
    spec: &TraceSpec,
) -> Verdict {
    let selector: String = serde_json::from_value(spec.call["selector"].clone())
        .expect("the safe-selector trace carries the selector");
    let answer = is_safe_shared_selector(&selector);
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Bool(answer)),
        compare_legs(spec.expected.legs.as_ref(), &[]),
    ]))
}

/// The Q0526 syncAllBoostsToBackend wiring — the removeAllBoosts
/// leg FIRST (the observed order — BEFORE any iteration), then
/// the per-domain sync leg in the call-facts order (the Map
/// INSERTION order — the trace rides it). The empty domains →
/// remove only, zero syncs.
pub(in crate::host::equivalence) fn wire_boosts_manager_sync_all_boosts_to_backend(
    spec: &TraceSpec,
) -> Verdict {
    let domains: Vec<String> = serde_json::from_value(spec.call["domains"].clone())
        .expect("the sync-all trace carries the domains array");
    let legs = RefCell::new(Vec::<String>::new());
    sync_all_boosts_to_backend(
        || legs.borrow_mut().push("remove_all_boosts".to_string()),
        domains,
        |domain| {
            legs.borrow_mut()
                .push(format!("sync_boost_to_backend:{domain}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0552 readBoostsFromStore wiring — the promise-erasure
/// sequence (read → assign → done); the disk-data carrier is the
/// wire-local String (the GENERIC D — the shape NOT observed at
/// this position, passthrough only; the trace marker rides
/// VERBATIM through the set leg).
pub(in crate::host::equivalence) fn wire_boosts_manager_read_boosts_from_store(
    spec: &TraceSpec,
) -> Verdict {
    let data: String = serde_json::from_value(spec.call["data"].clone())
        .expect("the read trace carries the disk-data marker");
    let legs = RefCell::new(Vec::<String>::new());
    read_boosts_from_store(
        || {
            legs.borrow_mut().push("read_from_disk".to_string());
            data
        },
        |registered| {
            legs.borrow_mut()
                .push(format!("set_registered_domains:{registered}"));
        },
        || legs.borrow_mut().push("done".to_string()),
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0551 saveBoostToStore wiring — the wire-local carrier
/// (the domain/id pair; the boostEntry position NOT carried — the
/// opaque convention); the TRUTHY guard (null skips the update
/// leg); the UNCONDITIONAL write + notify tail (the notify() Q0550
/// port COMPOSED DIRECTLY — the B246 precedent).
pub(in crate::host::equivalence) fn wire_boosts_manager_save_boost_to_store(
    spec: &TraceSpec,
) -> Verdict {
    let carrier: Option<(Option<String>, Option<String>)> = if spec.call["boost"].is_null() {
        None
    } else {
        Some((
            serde_json::from_value(spec.call["boost"]["domain"].clone())
                .expect("the save trace carries the boost domain (null included)"),
            serde_json::from_value(spec.call["boost"]["id"].clone())
                .expect("the save trace carries the boost id (null included)"),
        ))
    };
    let legs = RefCell::new(Vec::<String>::new());
    save_boost_to_store(
        carrier,
        |(domain, id)| {
            legs.borrow_mut().push(format!(
                "update_boost:{}:{}",
                opt_render(domain.as_deref()),
                opt_render(id.as_deref())
            ));
        },
        || legs.borrow_mut().push("write_to_disk".to_string()),
        || {
            notify(|subject, topic| {
                legs.borrow_mut().push(format!(
                    "notify_observers:{}:{topic}",
                    render_opt_u64(subject)
                ));
            });
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0565 boostDataFromShared wiring — the 19-accessor
/// shape-checked adoption (the accessor legs ride the TEMPLATE
/// DECLARATION order — G1) + the post-loop chain; the in-family
/// seams COMPOSE the real ports directly (the factory / the
/// sanitizer / the safe-selector guard — the create_new_boost
/// precedent); the get_data_field leg is the WIRE seam (the
/// per-key accessor log). The result renders through the
/// nineteen-member rendering (the json_f64 discipline).
pub(in crate::host::equivalence) fn wire_boosts_manager_boost_data_from_shared(
    spec: &TraceSpec,
) -> Verdict {
    let shared = shared_value_from_json(&spec.call["data"]);
    let name: Option<String> = serde_json::from_value(spec.call["name"].clone())
        .expect("the shared-data trace carries the name (null included)");
    let legs = RefCell::new(Vec::<String>::new());
    let result = boost_data_from_shared(
        |key| {
            legs.borrow_mut().push(format!("get_data_field:{key}"));
            match &shared {
                Some(SharedValue::Object(entries)) => entries
                    .iter()
                    .find(|(entry_key, _)| entry_key == key)
                    .map(|(_, value)| value.clone()),
                _ => None,
            }
        },
        name.as_deref(),
        get_empty_boost_entry,
        |css| sanitize_shared_css(Some(&css)),
        is_safe_shared_selector,
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, render_boost_data(&result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0525 syncBoostToBackend wiring — the pref/safe-mode gate
/// (the && SHORT-CIRCUIT ×2 — the pref-false skips the registered
/// leg ENTIRELY; the guard-exit cells carry NO registered fact —
/// the fact rides Option<bool> with the expect INSIDE the
/// callback, the b108 null-class lesson); the 2-leg SET path
/// (load + set — the opaque BoostEntry carrier rides untouched)
/// vs the 1-leg REMOVE path; the null domain VERBATIM through
/// every seam.
pub(in crate::host::equivalence) fn wire_boosts_manager_sync_boost_to_backend(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the sync trace carries the domain (null included)");
    let boosts_enabled_pref: bool =
        serde_json::from_value(spec.call["boosts_enabled_pref"].clone())
            .expect("the sync trace carries the pref flag");
    let in_safe_mode: bool = serde_json::from_value(spec.call["in_safe_mode"].clone())
        .expect("the sync trace carries the safe-mode flag");
    let registered: Option<bool> = serde_json::from_value(spec.call["registered"].clone())
        .expect("the sync trace carries the registered flag (null when the gate already refused)");
    let legs = RefCell::new(Vec::<String>::new());
    sync_boost_to_backend(
        domain.as_deref(),
        boosts_enabled_pref,
        in_safe_mode,
        |d| {
            legs.borrow_mut()
                .push(format!("registered_boost_for_domain:{}", opt_render(d)));
            registered.expect("the enabled cells carry the registered fact")
        },
        |d| {
            legs.borrow_mut()
                .push(format!("load_boost_data:{}", opt_render(d)));
            BoostEntry
        },
        |d, _entry| {
            legs.borrow_mut().push(format!(
                "set_boost_for_domain:{}:{BOOST_ENTRY_TAG}",
                opt_render(d)
            ));
        },
        |d| {
            legs.borrow_mut()
                .push(format!("remove_boost_for_domain:{}", opt_render(d)));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0545 makeBoostActiveForDomain wiring — the NESTED guards
/// (the entry presence THEN the has-boost; the raw falsy id rides
/// VERBATIM) around the active-write leg; the FOUR UNCONDITIONAL
/// tail legs (the notify-active THREE-arg data form — the subject
/// None (K1) + the topic VERBATIM + the id raw; the write; the
/// sync; the notify() composition). The entry-absent cells carry
/// NO has fact — the fact rides Option<bool>, expect INSIDE the
/// callback.
pub(in crate::host::equivalence) fn wire_boosts_manager_make_boost_active_for_domain(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the make-active trace carries the domain (null included)");
    let id: Option<String> = serde_json::from_value(spec.call["id"].clone())
        .expect("the make-active trace carries the id (null included)");
    let entry_present: bool = serde_json::from_value(spec.call["entry_present"].clone())
        .expect("the make-active trace carries the entry-presence flag");
    let has: Option<bool> = serde_json::from_value(spec.call["has"].clone()).expect(
        "the make-active trace carries the has flag (null when the entry guard already returned)",
    );
    let legs = RefCell::new(Vec::<String>::new());
    make_boost_active_for_domain(
        domain.as_deref(),
        id.as_deref(),
        |d| {
            legs.borrow_mut()
                .push(format!("get_domain_entry:{}", opt_render(d)));
            entry_present
        },
        |hid| {
            legs.borrow_mut()
                .push(format!("has_boost:{}", opt_render(hid)));
            has.expect("the entry-present cells carry the has fact")
        },
        |aid| {
            legs.borrow_mut()
                .push(format!("set_active_boost_id:{}", opt_render(aid)));
        },
        |subject, topic, nid| {
            legs.borrow_mut().push(format!(
                "notify_active_change:{}:{}:{}",
                render_opt_u64(subject),
                topic,
                opt_render(nid)
            ));
        },
        || legs.borrow_mut().push("write_to_disk".to_string()),
        |d| {
            legs.borrow_mut()
                .push(format!("sync_boost_to_backend:{}", opt_render(d)));
        },
        |subject, topic| {
            legs.borrow_mut().push(format!(
                "notify_observers:{}:{topic}",
                render_opt_u64(subject)
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0546 toggleBoostActiveForDomain wiring — the activator
/// SIBLING: the SAME nested guards; the === STRICT branch (the
/// get_active_boost_id fact compares against the id — null===null
/// OFF); the OFF data variant { id: null } vs the ON { id }; the
/// THREE tail legs INSIDE the has guard (the Q0545 DIFFERENTIAL —
/// entry-absent → ZERO legs beyond the get).
pub(in crate::host::equivalence) fn wire_boosts_manager_toggle_boost_active_for_domain(
    spec: &TraceSpec,
) -> Verdict {
    let domain: Option<String> = serde_json::from_value(spec.call["domain"].clone())
        .expect("the toggle trace carries the domain (null included)");
    let id: Option<String> = serde_json::from_value(spec.call["id"].clone())
        .expect("the toggle trace carries the id (null included)");
    let entry_present: bool = serde_json::from_value(spec.call["entry_present"].clone())
        .expect("the toggle trace carries the entry-presence flag");
    let has: Option<bool> = serde_json::from_value(spec.call["has"].clone()).expect(
        "the toggle trace carries the has flag (null when the entry guard already returned)",
    );
    let active_boost_id: Option<String> =
        serde_json::from_value(spec.call["active_boost_id"].clone())
            .expect("the toggle trace carries the active-boost id (null included)");
    let legs = RefCell::new(Vec::<String>::new());
    toggle_boost_active_for_domain(
        domain.as_deref(),
        id.as_deref(),
        |d| {
            legs.borrow_mut()
                .push(format!("get_domain_entry:{}", opt_render(d)));
            entry_present
        },
        |hid| {
            legs.borrow_mut()
                .push(format!("has_boost:{}", opt_render(hid)));
            has.expect("the entry-present cells carry the has fact")
        },
        || active_boost_id,
        |aid| {
            legs.borrow_mut()
                .push(format!("set_active_boost_id:{}", opt_render(aid)));
        },
        |subject, topic, nid| {
            legs.borrow_mut().push(format!(
                "notify_active_change:{}:{}:{}",
                render_opt_u64(subject),
                topic,
                opt_render(nid)
            ));
        },
        || legs.borrow_mut().push("write_to_disk".to_string()),
        |d| {
            legs.borrow_mut()
                .push(format!("sync_boost_to_backend:{}", opt_render(d)));
        },
        |subject, topic| {
            legs.borrow_mut().push(format!(
                "notify_observers:{}:{topic}",
                render_opt_u64(subject)
            ));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q0527 syncWorkspaceAccents wiring — the window loop (the
/// enumerator literal «navigator:browser» rides VERBATIM — the
/// colons inside the literal ride as-is, the chrome-URL
/// precedent); the per-window gradient colours (the chain-break
/// empty vec — the ?? [] result); the primary pick (the FIRST
/// is_primary, fallback colors[0]) + the c-guard (the skip
/// CONTINUES the loop); the 3 octets ride VERBATIM. The
/// missing-c class rides the carrier (c: null — the guard skips).
pub(in crate::host::equivalence) fn wire_boosts_manager_sync_workspace_accents(
    spec: &TraceSpec,
) -> Verdict {
    let windows: Vec<u64> = serde_json::from_value(spec.call["windows"].clone())
        .expect("the accent trace carries the windows array");
    let mut colors_by_win: std::collections::BTreeMap<u64, Vec<AccentColor>> =
        std::collections::BTreeMap::new();
    if let Some(map) = spec.call["colors"].as_object() {
        for (key, value) in map {
            let win: u64 = key
                .parse()
                .expect("the accent trace keys the colours by window number");
            let colors: Vec<AccentColor> = value
                .as_array()
                .expect("the accent trace carries the colour array")
                .iter()
                .map(|color| {
                    let fact: AccentColorFact = serde_json::from_value(color.clone())
                        .expect("the accent trace carries the carrier-schema colour (c = [r,g,b] | null + is_primary — the IDL arity contract; the c-arity/type quirks recorded, NOT traced)");
                    AccentColor {
                        c: fact.c,
                        is_primary: fact.is_primary,
                    }
                })
                .collect();
            colors_by_win.insert(win, colors);
        }
    }
    let legs = RefCell::new(Vec::<String>::new());
    sync_workspace_accents(
        |window_type| {
            legs.borrow_mut().push(format!("get_windows:{window_type}"));
            windows
        },
        |win| {
            legs.borrow_mut().push(format!("get_gradient_colors:{win}"));
            colors_by_win.get(&win).cloned().unwrap_or_default()
        },
        |win, r, g, b| {
            legs.borrow_mut()
                .push(format!("set_workspace_accent:{win}:{r}:{g}:{b}"));
        },
    );
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, Value::Null),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

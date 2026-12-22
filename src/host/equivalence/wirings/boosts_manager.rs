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

use super::{compare_legs, compare_result, json_f64, merge_details, verdict, TraceSpec, Verdict};
use crate::zen::boosts::manager_ops::{
    are_tabs_on_right_side, create_domain_entry, create_new_boost, css_path, delete_domain_entry,
    get_active_boost_id, get_domain_entry, get_empty_boost_entry, get_or_create_domain_entry,
    load_active_boost_from_store, load_boost_from_store, load_boosts_from_store, notify, observe,
    store_path, BoostEntry, CreatedBoost, DomainBoostsEntry, DomainEntry, EmptyBoostData,
    EmptyBoostEntry, LoadActiveDomainEntry, LoadedActiveBoost, LoadedBoost, NewDomainEntry,
};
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

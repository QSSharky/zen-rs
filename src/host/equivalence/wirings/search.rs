// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room integration-phase code; no original code copied.

//! The SEARCH-SECTION family wirings — ONE file per family (the
//! review-27 watch plan; the widget.rs b49 precedent). The slice
//! (INTEGRATION-51): the fifteen ZenLibrarySearchSection.mjs ports
//! of sections/search.rs — the «when» group builder (Q1655
//! whenFilterGroup; the VERBATIM titleL10nId forward) + the
//! pairwise-DISTINCT EMPTY placeholders (Q1657 + Q1658 — the
//! bodies ARE «», probe L2) + the empty filter list (Q1659; the
//! FILE header marker says Q1630 but the QUEUE canon says Q1659 —
//! the recorded discrepancy class: the Q1630 row is the MEDIA
//! placeholder) + the null render items (Q1660; header Q1631 —
//! the MEDIA filter-title row) + the THREE empty-base hooks
//! (Q1661/Q1662/Q1663 — the R2 empty-original-mirror class; the
//! port models them with the disposition marker) + the key
//! membership reader (Q1664; header Q1635 — the MEDIA enabled
//! row) + the when-days walk (Q1665) + the exclusive toggle with
//! the TF4 quirk (Q1670) + the chip builder (Q1671) + the
//! top-button builder (Q1672) + the panel forward (Q1673; header
//! Q1644 — the MEDIA context-menu row) + the null footer
//! (Q1674; header Q1645 — the MEDIA item-click row). The
//! observable: the result projection + the `legs` sequence where
//! a seam fires (the library convention REUSED); the PURE-shape
//! ports carry the result alone. The search units are private
//! #members behind the Lit element — the hand-fixture route (the
//! expected side verified against the ZenLibrarySearchSection.mjs
//! bodies and the port mirrors).

use crate::zen::library::sections::downloads;
use crate::zen::library::sections::search;

use super::{compare_legs, compare_result, merge_details, verdict, TraceSpec, Verdict};

use serde_json::Value;

/// The pure-result observable tail (the ZERO-SEAM ports: the
/// builders, the getters, the membership reader — the result
/// alone, no seam observable; the family-local copy per the
/// widget.rs precedent).
fn pure_verdict(spec: &TraceSpec, actual: Value) -> Verdict {
    verdict(merge_details(vec![compare_result(
        &spec.expected.result,
        actual,
    )]))
}

/// The click-binding projection (the untagged-enum convention —
/// the render_node_json sibling): the Toggle variant rides the
/// target pair; the OpenPanel variant rides the null payload.
fn click_json(click: &search::FilterClickBinding) -> Value {
    match click {
        search::FilterClickBinding::Toggle {
            group_id,
            option_id,
        } => serde_json::json!({
            "Toggle": {"group_id": group_id, "option_id": option_id},
        }),
        search::FilterClickBinding::OpenPanel => serde_json::json!({"OpenPanel": null}),
    }
}

/// The chip render projection (the descriptor tree + the recorded
/// part-bindings + the click binding — the decision-6 data
/// contract, the B343/B344 shape).
fn chip_render_json(render: &search::FilterChipRender) -> Value {
    serde_json::json!({
        "node": render_node_json(&render.node),
        "active": render.active,
        "disabled": render.disabled,
        "click": click_json(&render.click),
    })
}

/// Render a RenderNode descriptor tree to its trace JSON
/// projection (the Element/Text variant shapes — the family-local
/// copy of the library_sections.rs helper; the attrs ride as
/// [name, value] pairs in template order — the decision-6
/// descriptor convention: the HOST wires lit-html, the trace
/// records the tree as data).
fn render_node_json(node: &downloads::RenderNode) -> Value {
    match node {
        downloads::RenderNode::Element {
            tag,
            attrs,
            children,
        } => serde_json::json!({
            "Element": {
                "tag": tag,
                "attrs": attrs
                    .iter()
                    .map(|(name, value)| serde_json::json!([name, value]))
                    .collect::<Vec<Value>>(),
                "children": children
                    .iter()
                    .map(render_node_json)
                    .collect::<Vec<Value>>(),
            }
        }),
        downloads::RenderNode::Text(text) => serde_json::json!({"Text": text}),
    }
}

/// The Q1655 whenFilterGroup wiring — the exclusive «when» group
/// builder: the port-owned «when» id + the TRUE exclusive + the
/// VERBATIM titleL10nId forward (probe W2/W7 — the builder
/// STORES, never evaluates; inert payloads pass through) + the
/// options walk the WHEN_DAYS insertion order (the
/// library-filter-${id} template per entry — probe W3-W5). PURE.
pub(in crate::host::equivalence) fn wire_search_when_filter_group(spec: &TraceSpec) -> Verdict {
    let title_l10n_id: String = serde_json::from_value(spec.call["title_l10n_id"].clone())
        .expect("the search_when_filter_group traces carry the title operand");
    let group = search::when_filter_group(&title_l10n_id);
    pure_verdict(
        spec,
        serde_json::json!({
            "id": group.id,
            "title_l10n_id": group.title_l10n_id,
            "exclusive": group.exclusive,
            "options": group
                .options
                .iter()
                .map(|option| {
                    serde_json::json!({"id": option.id, "l10n_id": option.l10n_id})
                })
                .collect::<Vec<Value>>(),
        }),
    )
}

/// The Q1657 searchPlaceholderL10nId wiring — the EMPTY literal
/// getter (the body IS «»; probe L2 pin — a «helpful» non-empty
/// default would fail it). The third of the THREE
/// pairwise-DISTINCT same-name placeholders (downloads Q1531 +
/// media Q1630 — their own binaries). PURE.
pub(in crate::host::equivalence) fn wire_search_placeholder_l10n_id(spec: &TraceSpec) -> Verdict {
    pure_verdict(
        spec,
        serde_json::json!(search::search_placeholder_l10n_id()),
    )
}

/// The Q1658 filterTitleL10nId wiring — the EMPTY literal getter
/// (the body IS «»). The sections-level glob re-export is NOT
/// touched (the canonical name stays shadow-bound — the B174
/// precedent); the full module path is the reached one. PURE.
pub(in crate::host::equivalence) fn wire_search_filter_title_l10n_id(spec: &TraceSpec) -> Verdict {
    pure_verdict(spec, serde_json::json!(search::filter_title_l10n_id()))
}

/// The Q1659 filterGroups wiring — the base-class empty list
/// (sections without filters keep it empty, which also hides the
/// filter button). The LENGTH is the complete observable (the
/// port-owned FilterGroup type carries no serde; an empty list
/// has no items to project). PURE.
pub(in crate::host::equivalence) fn wire_search_filter_groups(spec: &TraceSpec) -> Verdict {
    pure_verdict(spec, serde_json::json!(search::filter_groups().len()))
}

/// The Q1660 renderItems wiring — the base-class null (the
/// Option projection rides the trace). PURE.
pub(in crate::host::equivalence) fn wire_search_render_items(spec: &TraceSpec) -> Verdict {
    pure_verdict(spec, serde_json::json!(search::render_items()))
}

/// The Q1661 onSearchChanged wiring — the R2
/// empty-original-mirror class: the original body IS empty
/// (js:77 — the undefined answer); the port models the
/// base-class hook with the disposition marker; the wire
/// projects the marker as the observable. PURE.
pub(in crate::host::equivalence) fn wire_search_on_search_changed(spec: &TraceSpec) -> Verdict {
    let result = search::on_search_changed();
    pure_verdict(spec, serde_json::json!(format!("{result:?}")))
}

/// The Q1662 onFiltersChanged wiring — the SECOND empty-base
/// hook (js:78 — the R2 class). PURE.
pub(in crate::host::equivalence) fn wire_search_on_filters_changed(spec: &TraceSpec) -> Verdict {
    let result = search::on_filters_changed();
    pure_verdict(spec, serde_json::json!(format!("{result:?}")))
}

/// The Q1663 onListScrolledToEnd wiring — the THIRD empty-base
/// hook (js:79 — the R2 class). PURE.
pub(in crate::host::equivalence) fn wire_search_on_list_scrolled_to_end(
    spec: &TraceSpec,
) -> Verdict {
    let result = search::on_list_scrolled_to_end();
    pure_verdict(spec, serde_json::json!(format!("{result:?}")))
}

/// The Q1664 isFilterActive wiring — the key membership reader:
/// the `${group.id}:${optionId}` colon-VERBATIM key (the B227
/// precedent) against the host-owned active set. PURE (the set
/// rides the trace as the input, not as a seam).
pub(in crate::host::equivalence) fn wire_search_is_filter_active(spec: &TraceSpec) -> Verdict {
    let active_filters: std::collections::HashSet<String> =
        serde_json::from_value(spec.call["active_filters"].clone())
            .expect("the search_is_filter_active traces carry the active set");
    let group_id: String = serde_json::from_value(spec.call["group_id"].clone())
        .expect("the search_is_filter_active traces carry the group operand");
    let option_id: String = serde_json::from_value(spec.call["option_id"].clone())
        .expect("the search_is_filter_active traces carry the option operand");
    let result = search::is_filter_active(&active_filters, &group_id, &option_id);
    pure_verdict(spec, serde_json::json!(result))
}

/// The Q1665 activeWhenDays wiring — the WHEN_DAYS walk: the seam
/// answers the per-id membership (the «when» group prefix is
/// CALLER-OWNED — the B236 convention; the leg witnesses the
/// full pair); the walk STOPS at the first hit (the JS `for` +
/// `return`) and answers the null on the miss.
pub(in crate::host::equivalence) fn wire_search_active_when_days(spec: &TraceSpec) -> Verdict {
    let active_ids: Vec<String> = serde_json::from_value(spec.call["active_ids"].clone())
        .expect("the search_active_when_days traces carry the active list");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = search::active_when_days(|id| {
        legs.borrow_mut()
            .push(format!("is_filter_active:when|{id}"));
        active_ids.iter().any(|active| active.as_str() == id)
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1670 toggleFilter wiring — the WRITTEN-STATE pure
/// transition (the «return NEW state» convention — the host
/// writes it back). The QUIRK (probe TF4): `wasActive` is
/// captured BEFORE the exclusive loop — an exclusive group whose
/// clicked option was active ENDS with the whole group cleared
/// (the key is NOT re-added). The null-exclusive trace pins the
/// falsy fold (the port's unwrap_or — the JS undefined-is-
/// falsy). Legs IN ORDER: request_update then the in-family
/// Q1662 leg. The group title_l10n_id rides an empty string (the
/// toggle path reads the id + options ONLY). The result set
/// projects SORTED (the HashSet order is not deterministic).
pub(in crate::host::equivalence) fn wire_search_toggle_filter(spec: &TraceSpec) -> Verdict {
    let active: std::collections::HashSet<String> =
        serde_json::from_value(spec.call["active"].clone())
            .expect("the search_toggle_filter traces carry the active set");
    let group_id: String = serde_json::from_value(spec.call["group"]["id"].clone())
        .expect("the search_toggle_filter traces carry the group id");
    let exclusive: Option<bool> = match &spec.call["group"]["exclusive"] {
        Value::Null => None,
        other => Some(
            serde_json::from_value(other.clone())
                .expect("the search_toggle_filter traces carry the exclusive member"),
        ),
    };
    let option_ids: Vec<String> = serde_json::from_value(spec.call["group"]["options"].clone())
        .expect("the search_toggle_filter traces carry the option list");
    let option_id: String = serde_json::from_value(spec.call["option_id"].clone())
        .expect("the search_toggle_filter traces carry the option operand");
    let group = search::FilterGroup {
        id: group_id,
        title_l10n_id: String::new(),
        exclusive,
        options: option_ids
            .into_iter()
            .map(|id| search::FilterOption {
                id,
                l10n_id: None,
                label: None,
                icon: None,
                disabled: None,
            })
            .collect(),
    };
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let next = search::toggle_filter(
        &active,
        &group,
        &option_id,
        || legs.borrow_mut().push(String::from("request_update")),
        || legs.borrow_mut().push(String::from("on_filters_changed")),
    );
    let observed = legs.borrow().clone();
    let mut keys: Vec<&String> = next.iter().collect();
    keys.sort();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(keys)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1671 renderFilterOption wiring — the chip builder: the
/// button (class VERBATIM) with the recorded `?active` /
/// `?disabled` bindings (the is_active fact rides the trace —
/// the caller-owned-cache convention) + the `@click` toggle
/// target pair. The children: the img ONLY when the icon is
/// TRUTHY (the JS empty-string-is-FALSY — probe FC6); the
/// l10nId ternary (the TRUTHY l10n → the span with the
/// data-l10n-id attr, NO text child; else the span carrying the
/// label TEXT — the None label folds to the empty text via the
/// unwrap_or_default). PURE.
pub(in crate::host::equivalence) fn wire_search_render_filter_option(spec: &TraceSpec) -> Verdict {
    let group_id: String = serde_json::from_value(spec.call["group_id"].clone())
        .expect("the search_render_filter_option traces carry the group operand");
    let option = search::FilterOption {
        id: serde_json::from_value(spec.call["option"]["id"].clone())
            .expect("the search_render_filter_option traces carry the option id"),
        l10n_id: match &spec.call["option"]["l10n_id"] {
            Value::Null => None,
            other => Some(
                serde_json::from_value(other.clone())
                    .expect("the search_render_filter_option traces carry the l10n member"),
            ),
        },
        label: match &spec.call["option"]["label"] {
            Value::Null => None,
            other => Some(
                serde_json::from_value(other.clone())
                    .expect("the search_render_filter_option traces carry the label member"),
            ),
        },
        icon: match &spec.call["option"]["icon"] {
            Value::Null => None,
            other => Some(
                serde_json::from_value(other.clone())
                    .expect("the search_render_filter_option traces carry the icon member"),
            ),
        },
        disabled: match &spec.call["option"]["disabled"] {
            Value::Null => None,
            other => Some(
                serde_json::from_value(other.clone())
                    .expect("the search_render_filter_option traces carry the disabled member"),
            ),
        },
    };
    let is_active: bool = serde_json::from_value(spec.call["is_active"].clone())
        .expect("the search_render_filter_option traces carry the is_active fact");
    let render = search::render_filter_option(&group_id, &option, is_active);
    pure_verdict(spec, chip_render_json(&render))
}

/// The Q1672 renderTopButton wiring — the NULL branch when there
/// are no filter groups (the host-extracted has_groups bool —
/// the B236 truthiness family); else the button (class
/// VERBATIM) + the img (the src/draggable/alt literals
/// VERBATIM — the draggable "false" is the STRING — probe TB3) +
/// the span (the data-l10n-id VERBATIM) + the OpenPanel click
/// binding (the host sets filtersOpen = true). PURE.
pub(in crate::host::equivalence) fn wire_search_render_top_button(spec: &TraceSpec) -> Verdict {
    let has_groups: bool = serde_json::from_value(spec.call["has_groups"].clone())
        .expect("the search_render_top_button traces carry the has_groups fact");
    let result = search::render_top_button(has_groups);
    let actual = match &result {
        Some(render) => serde_json::json!({
            "node": render_node_json(&render.node),
            "click": click_json(&render.click),
        }),
        None => Value::Null,
    };
    pure_verdict(spec, actual)
}

/// The Q1673 renderPanel wiring — the base-class forward: the
/// panel string rides the seam answer (the JS delegates to the
/// private #renderFilterPanel). PURE apart from the single
/// forward leg.
pub(in crate::host::equivalence) fn wire_search_render_panel(spec: &TraceSpec) -> Verdict {
    let panel_answer: String = serde_json::from_value(spec.call["panel_answer"].clone())
        .expect("the search_render_panel traces carry the panel answer");
    let legs = std::cell::RefCell::new(Vec::<String>::new());
    let result = search::render_panel(|| {
        legs.borrow_mut().push(String::from("render_filter_panel"));
        panel_answer.clone()
    });
    let observed = legs.borrow().clone();
    verdict(merge_details(vec![
        compare_result(&spec.expected.result, serde_json::json!(result)),
        compare_legs(spec.expected.legs.as_ref(), &observed),
    ]))
}

/// The Q1674 renderFooter wiring — the base-class null (the
/// Option projection rides the trace). PURE.
pub(in crate::host::equivalence) fn wire_search_render_footer(spec: &TraceSpec) -> Verdict {
    pure_verdict(spec, serde_json::json!(search::render_footer()))
}

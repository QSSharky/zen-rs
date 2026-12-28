// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `renderPanel()` —
// src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:352-371
// (Q1707 — size 19, SYNC, PUBLIC): the filter panel — header div
// (?inert=${!filtersOpen}) + h2 (data-l10n-id=${draft?.id ? edit : new}
// — JS truthiness: 0 FALSY) + panel > inner div (?inert) +
// when(!!draft, () => #renderForm(draft)) — нога Q1708 (seam). Pins
// from probe b266_probe.js G13-G21. FAMILY: the B266 render six-pack;
// sibling — search.rs FilterChipRender Q1671 (boolean part-bindings
// recorded — the host wires them).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::space_routing::{
    render_panel, Draft, RoutingPanelRender, MOST_RECENT_SPACE,
};

fn draft(id: Option<u64>) -> Draft {
    Draft {
        id,
        reference: String::new(),
        match_type: "contains".to_string(),
        open_in: MOST_RECENT_SPACE.to_string(),
    }
}

fn header_h2_l10n(r: &RoutingPanelRender) -> String {
    match &r.header {
        RenderNode::Element { children, .. } => match &children[0] {
            RenderNode::Element { attrs, .. } => attrs
                .iter()
                .find(|(n, _)| *n == "data-l10n-id")
                .map(|(_, v)| v.clone())
                .unwrap_or_default(),
            other => panic!("ожидался h2, получено: {other:?}"),
        },
        other => panic!("ожидался header div, получено: {other:?}"),
    }
}

fn inner_children(r: &RoutingPanelRender) -> Vec<RenderNode> {
    match &r.panel {
        RenderNode::Element { children, .. } => match &children[0] {
            RenderNode::Element { children, .. } => children.clone(),
            other => panic!("ожидался inner div, получено: {other:?}"),
        },
        other => panic!("ожидался panel div, получено: {other:?}"),
    }
}

#[test]
fn pin_draft_null_new_title() {
    // Наблюдение: :357-361 — draft?.id (undefined при draft=null) falsy -> new-title.
    let r = render_panel(None, true, |_| RenderNode::Text("F".into()));
    assert_eq!(header_h2_l10n(&r), "library-space-routing-new-title");
}

#[test]
fn pin_draft_id_truthy_edit_title() {
    // Наблюдение: :357-361 — draft?.id = 5 (truthy) -> edit-title.
    let r = render_panel(Some(&draft(Some(5))), true, |_| {
        RenderNode::Text("F".into())
    });
    assert_eq!(header_h2_l10n(&r), "library-space-routing-edit-title");
}

#[test]
fn pin_draft_id_zero_new_title_but_form_fires() {
    // Наблюдение: :357-361 + :368 — ДВА разных truthiness: draft?.id=0 FALSY -> new-title,
    // но !!draft (объект) TRUTHY -> when-нога ФИКСИРУЕТ (G15/G16 проба).
    let r = render_panel(Some(&draft(Some(0))), true, |_| {
        RenderNode::Text("F".into())
    });
    assert_eq!(header_h2_l10n(&r), "library-space-routing-new-title");
    assert_eq!(inner_children(&r).len(), 1);
}

#[test]
fn pin_draft_null_form_silent() {
    // Наблюдение: :368 — when(!!draft, ...): draft=null -> нога НЕ зван (children пуст).
    let r = render_panel(None, true, |_| RenderNode::Text("F".into()));
    assert!(inner_children(&r).is_empty());
}

#[test]
fn pin_inert_bindings_both_divs() {
    // Наблюдение: :355 + :367 — ?inert=${!this.filtersOpen} на header И inner div:
    // filters_open=false -> inert true; true -> false.
    let closed = render_panel(None, false, |_| RenderNode::Text("F".into()));
    assert!(closed.header_inert);
    assert!(closed.inner_inert);
    let open = render_panel(None, true, |_| RenderNode::Text("F".into()));
    assert!(!open.header_inert);
    assert!(!open.inner_inert);
}

#[test]
fn pin_form_leg_receives_the_draft() {
    // Наблюдение: :368 — when-нога получает draft (id 7 -> нога его видит).
    let r = render_panel(Some(&draft(Some(7))), true, |d| {
        RenderNode::Text(format!("F{}", d.id.unwrap_or(0)))
    });
    match inner_children(&r).first() {
        Some(RenderNode::Text(t)) => assert_eq!(t, "F7"),
        other => panic!("ожидался Text формы, получено: {other:?}"),
    }
}

#[test]
fn pin_template_classes_verbatim() {
    // Наблюдение: :355/:365/:367 — классы шаблона VERBATIM: header/panel/inner.
    let r = render_panel(None, true, |_| RenderNode::Text("F".into()));
    match &r.header {
        RenderNode::Element { tag, attrs, .. } => {
            assert_eq!(*tag, "div");
            assert!(attrs.contains(&("class", "zen-library-filter-header".to_string())));
        }
        other => panic!("ожидался header div, получено: {other:?}"),
    }
    match &r.panel {
        RenderNode::Element { tag, attrs, .. } => {
            assert_eq!(*tag, "div");
            assert!(attrs.contains(&("class", "zen-library-filter-panel".to_string())));
        }
        other => panic!("ожидался panel div, получено: {other:?}"),
    }
}

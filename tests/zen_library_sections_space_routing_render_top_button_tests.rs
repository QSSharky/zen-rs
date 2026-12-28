// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `renderTopButton()` —
// src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:339-351
// (Q1706 — size 12, SYNC, PUBLIC): the static top-button template —
// button.zen-library-filter-button + @click=#startNewRoute (маркер —
// host wire-ит start_new_route Q1696 DONE) + img (plus.svg VERBATIM,
// draggable="false" — СТРОКА) + span (l10n VERBATIM). Pins from probe
// b266_probe.js G6-G12. FAMILY: the B266 render six-pack; sibling —
// search.rs render_top_button Q1672 (TopButtonRender shape).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::space_routing::{
    render_top_button, RoutingClickBinding, RoutingTopButtonRender,
};

fn button_children(r: &RoutingTopButtonRender) -> Vec<RenderNode> {
    match &r.node {
        RenderNode::Element { children, .. } => children.clone(),
        other => panic!("ожидался button-элемент, получено: {other:?}"),
    }
}

#[test]
fn pin_button_tag_and_class() {
    // Наблюдение: :341 — <button class="zen-library-filter-button" ...>.
    let r = render_top_button();
    match &r.node {
        RenderNode::Element { tag, attrs, .. } => {
            assert_eq!(*tag, "button");
            assert_eq!(
                *attrs,
                vec![("class", "zen-library-filter-button".to_string())]
            );
        }
        other => panic!("ожидался button, получено: {other:?}"),
    }
}

#[test]
fn pin_click_binding_start_new_route_marker() {
    // Наблюдение: :341 — @click=${this.#startNewRoute} — записанный маркер
    // (host wire-ит DONE start_new_route Q1696 с его тремя швами).
    assert_eq!(
        render_top_button().click,
        RoutingClickBinding::StartNewRoute
    );
}

#[test]
fn pin_img_src_verbatim_plus_svg() {
    // Наблюдение: :343 — src="chrome://browser/skin/zen-icons/plus.svg" VERBATIM.
    let kids = button_children(&render_top_button());
    match &kids[0] {
        RenderNode::Element { tag, attrs, .. } => {
            assert_eq!(*tag, "img");
            assert!(attrs.contains(&(
                "src",
                "chrome://browser/skin/zen-icons/plus.svg".to_string()
            )));
        }
        other => panic!("ожидался img, получено: {other:?}"),
    }
}

#[test]
fn pin_draggable_is_string_false() {
    // Наблюдение: :344 — draggable="false" — СТРОКА «false» (не bool), прецедент TB3 Q1672.
    let kids = button_children(&render_top_button());
    match &kids[0] {
        RenderNode::Element { attrs, .. } => {
            assert!(attrs.contains(&("draggable", "false".to_string())));
        }
        other => panic!("ожидался img, получено: {other:?}"),
    }
}

#[test]
fn pin_img_alt_empty() {
    // Наблюдение: :345 — alt="" (пустая строка).
    let kids = button_children(&render_top_button());
    match &kids[0] {
        RenderNode::Element { attrs, .. } => {
            assert!(attrs.contains(&("alt", String::new())));
        }
        other => panic!("ожидался img, получено: {other:?}"),
    }
}

#[test]
fn pin_span_l10n_verbatim_new_button() {
    // Наблюдение: :346 — <span data-l10n-id="library-space-routing-new-button"></span>.
    let kids = button_children(&render_top_button());
    match &kids[1] {
        RenderNode::Element {
            tag,
            attrs,
            children,
        } => {
            assert_eq!(*tag, "span");
            assert_eq!(
                *attrs,
                vec![(
                    "data-l10n-id",
                    "library-space-routing-new-button".to_string()
                )]
            );
            assert!(children.is_empty());
        }
        other => panic!("ожидался span, получено: {other:?}"),
    }
}

#[test]
fn pin_children_order_img_then_span() {
    // Наблюдение: :342-347 — порядок детей шаблона: [img, span] (2 ребёнка).
    let kids = button_children(&render_top_button());
    assert_eq!(kids.len(), 2);
    assert!(matches!(kids[0], RenderNode::Element { tag: "img", .. }));
    assert!(matches!(kids[1], RenderNode::Element { tag: "span", .. }));
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `renderItems()` —
// src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:499-519
// (Q1711 — size 20, SYNC, PUBLIC): the items list — shown.length guard
// (empty -> div.zen-library-empty + l10n-тернар routes.length ? no-results
// : empty); иначе repeat(shown, route => route.id, route => #renderRoute(route))
// — Many-форма (прецедент RenderItemsContent history.rs Q1626; repeat-ключ
// route.id ride host-side — lit diffing, никогда не в DOM). Pins from
// probe b266_probe.js G29-G35. FAMILY: the B266 render six-pack;
// нога render_route = Q1712 (seam, Fn на элемент).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::space_routing::{
    render_items, RoutingItemsContent, RoutingRouteParts,
};
use std::cell::RefCell;
use std::rc::Rc;

fn routes() -> Vec<RoutingRouteParts> {
    vec![
        RoutingRouteParts {
            id: "r1".to_string(),
            match_type: "contains".to_string(),
            open_in: "sp-a".to_string(),
            reference: "github.com".to_string(),
        },
        RoutingRouteParts {
            id: "r2".to_string(),
            match_type: "contains".to_string(),
            open_in: "sp-b".to_string(),
            reference: "example.org".to_string(),
        },
    ]
}

#[test]
fn pin_shown_empty_routes_positive_no_results() {
    // Наблюдение: :501-510 — !shown.length + routes.length>0 -> l10n «no-results».
    let r = render_items(&[], 1, |_| RenderNode::Text("T".into()));
    match r {
        RoutingItemsContent::One(RenderNode::Element { attrs, .. }) => {
            assert!(attrs.contains(&(
                "data-l10n-id",
                "library-space-routing-no-results".to_string()
            )));
        }
        other => panic!("ожидался One, получено: {other:?}"),
    }
}

#[test]
fn pin_shown_empty_routes_zero_empty() {
    // Наблюдение: :501-510 — !shown.length + routes.length==0 (falsy) -> l10n «empty».
    let r = render_items(&[], 0, |_| RenderNode::Text("T".into()));
    match r {
        RoutingItemsContent::One(RenderNode::Element { attrs, .. }) => {
            assert!(attrs.contains(&("data-l10n-id", "library-space-routing-empty".to_string())));
        }
        other => panic!("ожидался One, получено: {other:?}"),
    }
}

#[test]
fn pin_empty_branch_class_verbatim() {
    // Наблюдение: :503 — class="zen-library-empty" VERBATIM; дети пусты.
    let r = render_items(&[], 1, |_| RenderNode::Text("T".into()));
    match r {
        RoutingItemsContent::One(RenderNode::Element {
            tag,
            attrs,
            children,
        }) => {
            assert_eq!(tag, "div");
            assert!(attrs.contains(&("class", "zen-library-empty".to_string())));
            assert!(children.is_empty());
        }
        other => panic!("ожидался One, получено: {other:?}"),
    }
}

#[test]
fn pin_repeat_items_via_leg() {
    // Наблюдение: :512-516 — repeat по shown: по одному результату на маршрут.
    let rs = routes();
    let r = render_items(&rs, 2, |route| RenderNode::Text(format!("T-{}", route.id)));
    match r {
        RoutingItemsContent::Many(items) => {
            assert_eq!(items.len(), 2);
            assert_eq!(items[0], RenderNode::Text("T-r1".to_string()));
            assert_eq!(items[1], RenderNode::Text("T-r2".to_string()));
        }
        other => panic!("ожидался Many, получено: {other:?}"),
    }
}

#[test]
fn pin_leg_call_order_insertion() {
    // Наблюдение: :512-516 — нога вызывается в порядке вставки (preцедент IT11 history).
    let rs = routes();
    let n = Rc::new(RefCell::new(Vec::<String>::new()));
    let c = Rc::clone(&n);
    render_items(&rs, 2, move |route| {
        c.borrow_mut().push(route.id.clone());
        RenderNode::Text("T".into())
    });
    assert_eq!(*n.borrow(), vec!["r1".to_string(), "r2".to_string()]);
}

#[test]
fn pin_single_item_repeat() {
    // Наблюдение: :501 — guard по length: ОДИН элемент -> Many (не One).
    let rs = routes();
    let r = render_items(&rs[..1], 2, |route| RenderNode::Text(route.id.clone()));
    match r {
        RoutingItemsContent::Many(items) => assert_eq!(items.len(), 1),
        other => panic!("ожидался Many, получено: {other:?}"),
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `renderFooter()` —
// src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:580-591
// (Q1713 — size 11, SYNC, PUBLIC): the footer — div.zen-library-routing-
// footer + h3 (l10n VERBATIM) + #renderSpacePicker(getDefaultExternalRoute(),
// value => #setDefaultExternal(value)) — нога Q1709 (seam) + маркер
// SetDefaultExternalBinding (host wire-ит DONE set_default_external Q1705;
// default_external_route — host-extract из DONE get_default_external_route
// routing_ops.rs:64). Pins from probe b266_probe.js G36-G40. FAMILY:
// the B266 render six-pack.
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::space_routing::{
    render_footer, SetDefaultExternalBinding,
};

#[test]
fn pin_div_class_verbatim() {
    // Наблюдение: :582 — <div class="zen-library-routing-footer">.
    let r = render_footer("ext-route", |_, _| RenderNode::Text("P".into()));
    match &r {
        RenderNode::Element { tag, attrs, .. } => {
            assert_eq!(*tag, "div");
            assert_eq!(
                *attrs,
                vec![("class", "zen-library-routing-footer".to_string())]
            );
        }
        other => panic!("ожидался div, получено: {other:?}"),
    }
}

#[test]
fn pin_h3_l10n_verbatim() {
    // Наблюдение: :583 — <h3 data-l10n-id="library-space-routing-external-links"></h3>.
    let r = render_footer("ext-route", |_, _| RenderNode::Text("P".into()));
    match &r {
        RenderNode::Element { children, .. } => match &children[0] {
            RenderNode::Element {
                tag,
                attrs,
                children: kids,
            } => {
                assert_eq!(*tag, "h3");
                assert_eq!(
                    *attrs,
                    vec![(
                        "data-l10n-id",
                        "library-space-routing-external-links".to_string()
                    )]
                );
                assert!(kids.is_empty());
            }
            other => panic!("ожидался h3, получено: {other:?}"),
        },
        other => panic!("ожидался div, получено: {other:?}"),
    }
}

#[test]
fn pin_leg_receives_default_external_route() {
    // Наблюдение: :584-586 — нога получает getDefaultExternalRoute() (host-extract «ext-route»).
    let got = render_footer("ext-route", |value, _| RenderNode::Text(value.to_string()));
    match &got {
        RenderNode::Element { children, .. } => match &children[1] {
            RenderNode::Text(t) => assert_eq!(t, "ext-route"),
            other => panic!("ожидался Text pickerа, получено: {other:?}"),
        },
        other => panic!("ожидался div, получено: {other:?}"),
    }
}

#[test]
fn pin_setter_binding_recorded() {
    // Наблюдение: :585 — второй аргумент ноги = value => #setDefaultExternal(value):
    // записанный маркер SetDefaultExternalBinding (host wire-ит Q1705 DONE).
    let seen = render_footer("ext-route", |_, binding| {
        assert_eq!(binding, SetDefaultExternalBinding);
        RenderNode::Text("P".into())
    });
    let _ = seen;
}

#[test]
fn pin_children_order_h3_then_picker() {
    // Наблюдение: :582-587 — порядок детей: [h3, picker-result] (2 ребёнка).
    let r = render_footer("ext-route", |_, _| RenderNode::Text("P".into()));
    match &r {
        RenderNode::Element { children, .. } => {
            assert_eq!(children.len(), 2);
            assert!(matches!(children[0], RenderNode::Element { tag: "h3", .. }));
            assert!(matches!(children[1], RenderNode::Text(_)));
        }
        other => panic!("ожидался div, получено: {other:?}"),
    }
}

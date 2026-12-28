// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#renderDestinationIcon(openIn)` —
// src/zen/library/sections/ZenLibrarySpaceRoutingSection.mjs:127-137
// (Q1692 — size 10, SYNC, PRIVATE): the space destination icon — the
// && short-circuit (no space -> the space_icon leg NOT fired), the
// !icon guard (empty string FALSY -> lit nothing -> Option::None), the
// ends_with(".svg") branch (img src vs span+Text). Pins from probe
// b266_probe.js G1-G5. FAMILY: the B266 render six-pack (decision 6 —
// the RenderNode descriptor, the B343 anchor downloads.rs; the
// space/space_name in-module legs are the B043 DONE ports Q1661/Q1662).
use rewritten_rust::zen::library::sections::downloads::RenderNode;
use rewritten_rust::zen::library::sections::space_routing::{
    render_destination_icon, RoutingSpaceParts,
};
use std::cell::RefCell;
use std::rc::Rc;

fn spaces() -> Vec<RoutingSpaceParts> {
    vec![
        RoutingSpaceParts {
            uuid: "sp-a".to_string(),
            name: Some("Alpha".to_string()),
        },
        RoutingSpaceParts {
            uuid: "sp-b".to_string(),
            name: Some("Beta".to_string()),
        },
    ]
}

#[test]
fn pin_no_space_nothing_and_leg_not_fired() {
    // Наблюдение: ZenLibrarySpaceRoutingSection.mjs:128-131 — space && #spaceIcon(space):
    // нет space -> && короткое замыкание, нога НЕ зван; !icon -> nothing.
    let n = Rc::new(RefCell::new(0usize));
    let c = Rc::clone(&n);
    let r = render_destination_icon("sp-x", &spaces(), move |s| {
        *c.borrow_mut() += 1;
        s.name.clone().unwrap_or_default()
    });
    assert!(r.is_none());
    assert_eq!(*n.borrow(), 0);
}

#[test]
fn pin_svg_icon_img_branch() {
    // Наблюдение: :133-134 — icon.endsWith(".svg") -> html`<img src=${icon} alt="" />`.
    let r = render_destination_icon("sp-a", &spaces(), |_| "chrome://x/icon.svg".to_string());
    match r {
        Some(RenderNode::Element {
            tag,
            attrs,
            children,
        }) => {
            assert_eq!(tag, "img");
            assert_eq!(
                attrs,
                vec![
                    ("src", "chrome://x/icon.svg".to_string()),
                    ("alt", String::new()),
                ]
            );
            assert!(children.is_empty());
        }
        other => panic!("ожидался img-элемент, получено: {other:?}"),
    }
}

#[test]
fn pin_non_svg_span_text_branch() {
    // Наблюдение: :135 — иначе html`<span class="zen-library-routing-space-icon">${icon}</span>`.
    let r = render_destination_icon("sp-b", &spaces(), |_| "B".to_string());
    match r {
        Some(RenderNode::Element {
            tag,
            attrs,
            children,
        }) => {
            assert_eq!(tag, "span");
            assert_eq!(
                attrs,
                vec![("class", "zen-library-routing-space-icon".to_string())]
            );
            assert_eq!(children, vec![RenderNode::Text("B".to_string())]);
        }
        other => panic!("ожидался span-элемент, получено: {other:?}"),
    }
}

#[test]
fn pin_empty_icon_nothing_falsy() {
    // Наблюдение: :129-131 — #spaceIcon вернул "" (falsy, B236-семейство) -> !icon -> nothing.
    let r = render_destination_icon("sp-a", &spaces(), |_| String::new());
    assert!(r.is_none());
}

#[test]
fn pin_leg_receives_the_space_object() {
    // Наблюдение: :129 — #spaceIcon(space) получает НАЙДЕННЫЙ объект space (uuid-матч).
    let got = Rc::new(RefCell::new(String::new()));
    let g = Rc::clone(&got);
    render_destination_icon("sp-b", &spaces(), move |s| {
        *g.borrow_mut() = s.uuid.clone();
        "ic".to_string()
    });
    assert_eq!(*got.borrow(), "sp-b");
}

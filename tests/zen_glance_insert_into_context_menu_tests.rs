// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#insertIntoContextMenu()` —
// `src/zen/glance/ZenGlanceManager.mjs:222` (Q1212 — size 17): the
// createXULElement «menuitem» + the THREE setAttribute pairs + the
// «command» addEventListener + the getElementById «context-sep-open»
// + the insertAdjacentElement «beforebegin» — 7 legs. Citation:
// ZenGlanceManager.mjs:222 — the queue row Q1212 (own line, exact,
// no range). Pins from probe b226_probe.js P1 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::glance::insert_into_context_menu;
use std::cell::RefCell;

/// The IN-TEST reference — the 7-leg sequence.
fn ref_iicm(menu_item: u64, separator: u64) -> Vec<String> {
    vec![
        format!("createXULElement:menuitem:{menu_item}"),
        format!("setAttribute:{menu_item}:id:context-zenOpenLinkInGlance"),
        format!("setAttribute:{menu_item}:hidden:true"),
        format!("setAttribute:{menu_item}:data-l10n-id:zen-open-link-in-glance"),
        format!("addEventListener:{menu_item}:command"),
        "getElementById:context-sep-open".to_string(),
        format!("insertAdjacentElement:{separator}:beforebegin:{menu_item}"),
    ]
}

fn run_iicm(order: &RefCell<Vec<String>>, menu_item_result: u64, sep_result: u64) {
    insert_into_context_menu(
        |tag| {
            order
                .borrow_mut()
                .push(format!("createXULElement:{tag}:{menu_item_result}"));
            menu_item_result
        },
        |owner, name, value| {
            order
                .borrow_mut()
                .push(format!("setAttribute:{owner}:{name}:{value}"));
        },
        |owner, event| {
            order
                .borrow_mut()
                .push(format!("addEventListener:{owner}:{event}"))
        },
        |id| {
            order.borrow_mut().push(format!("getElementById:{id}"));
            sep_result
        },
        |owner, position, item| {
            order
                .borrow_mut()
                .push(format!("insertAdjacentElement:{owner}:{position}:{item}"));
        },
    );
}

#[test]
fn unit_reference_seven_legs() {
    // P1: the reference 7-leg sequence matches the harness.
    let order = RefCell::new(Vec::new());
    run_iicm(&order, 11, 22);
    assert_eq!(*order.borrow(), ref_iicm(11, 22));
    assert_eq!(order.borrow().len(), 7);
}

#[test]
fn order_exact_sequence() {
    // P1: the EXACT order — createXULElement → setAttribute ×3 →
    // addEventListener → getElementById → insertAdjacentElement.
    let order = RefCell::new(Vec::new());
    run_iicm(&order, 11, 22);
    assert_eq!(
        *order.borrow(),
        vec![
            "createXULElement:menuitem:11",
            "setAttribute:11:id:context-zenOpenLinkInGlance",
            "setAttribute:11:hidden:true",
            "setAttribute:11:data-l10n-id:zen-open-link-in-glance",
            "addEventListener:11:command",
            "getElementById:context-sep-open",
            "insertAdjacentElement:22:beforebegin:11",
        ]
    );
}

#[test]
fn verbatim_attribute_triple() {
    // P1: the THREE VERBATIM attribute pairs — «id»/
    // «context-zenOpenLinkInGlance» + «hidden»/«true» (the STRING
    // form) + «data-l10n-id»/«zen-open-link-in-glance».
    let order = RefCell::new(Vec::new());
    run_iicm(&order, 1, 2);
    let legs = order.borrow();
    assert!(legs.contains(&"setAttribute:1:id:context-zenOpenLinkInGlance".to_string()));
    assert!(legs.contains(&"setAttribute:1:hidden:true".to_string()));
    assert!(legs.contains(&"setAttribute:1:data-l10n-id:zen-open-link-in-glance".to_string()));
}

#[test]
fn command_listener_after_attributes() {
    // P1: the «command» addEventListener FOLLOWS the THREE
    // attribute writes (the JS source order).
    let order = RefCell::new(Vec::new());
    run_iicm(&order, 11, 22);
    let legs = order.borrow();
    assert_eq!(legs[1].starts_with("setAttribute:"), true);
    assert_eq!(legs[4], "addEventListener:11:command");
}

#[test]
fn separator_position_verbatim() {
    // P1: the «beforebegin» position + the «context-sep-open» id
    // are VERBATIM; the menuitem flows as the INSERTED element.
    let order = RefCell::new(Vec::new());
    run_iicm(&order, 999, 888);
    assert!(order
        .borrow()
        .contains(&"getElementById:context-sep-open".to_string()));
    assert!(order
        .borrow()
        .contains(&"insertAdjacentElement:888:beforebegin:999".to_string()));
}

#[test]
fn literal_leg_counts() {
    // The counts: EXACTLY 1 createXULElement + 3 setAttribute +
    // 1 addEventListener + 1 getElementById + 1 insertAdjacentElement
    // = 7 legs.
    let order = RefCell::new(Vec::new());
    run_iicm(&order, 1, 2);
    let legs = order.borrow();
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("createXULElement"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("setAttribute"))
            .count(),
        3
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("addEventListener"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("getElementById"))
            .count(),
        1
    );
    assert_eq!(
        legs.iter()
            .filter(|l| l.starts_with("insertAdjacentElement"))
            .count(),
        1
    );
}

#[test]
fn menuitem_handle_flow() {
    // The menuitem handle from createXULElement FLOWS into all
    // five subsequent legs (the THREE setAttribute owners + the
    // addEventListener owner + the insertAdjacentElement ITEM —
    // handle 999 witness).
    let order = RefCell::new(Vec::new());
    run_iicm(&order, 999, 888);
    let legs = order.borrow();
    assert_eq!(legs[1], "setAttribute:999:id:context-zenOpenLinkInGlance");
    assert_eq!(legs[2], "setAttribute:999:hidden:true");
    assert_eq!(
        legs[3],
        "setAttribute:999:data-l10n-id:zen-open-link-in-glance"
    );
    assert_eq!(legs[4], "addEventListener:999:command");
    assert_eq!(legs[6], "insertAdjacentElement:888:beforebegin:999");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 7 legs; the literals stable.
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_iicm(&order, i, i + 1);
        let legs = order.borrow();
        assert_eq!(legs.len(), 7, "iteration {i}");
        assert_eq!(*legs, ref_iicm(i, i + 1), "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    run_iicm(&order, u64::MAX, u64::MAX);
    let legs = order.borrow();
    assert_eq!(legs[0], format!("createXULElement:menuitem:{}", u64::MAX));
    assert_eq!(
        legs[6],
        format!(
            "insertAdjacentElement:{}:beforebegin:{}",
            u64::MAX,
            u64::MAX
        )
    );
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_iicm(&zero, 0, 0);
    assert_eq!(zero.borrow().len(), 7);
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#createBrowserElement(data,
// currentTab, existingTab = null)` — `src/zen/glance/ZenGlanceManager
// .mjs:343` (Q1220 — size 16): the createTabOptions (B222
// delegation) + generateUuidv4 + `_selected = true` + the ??-branch
// (existing ?? newURI+addTab) + configureNewTab (B221) +
// registerGlance + selectedTab write — 6/8 legs + the
// currentBrowser return. Citation: ZenGlanceManager.mjs:343 — the
// queue row Q1220 (own line, exact, no range). Pins from probe
// b225_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::glance::create_browser_element;
use std::cell::RefCell;

#[allow(clippy::too_many_arguments)]
fn run_cbe(
    order: &RefCell<Vec<String>>,
    url: &str,
    current_tab: u64,
    data: u64,
    existing_tab: Option<u64>,
    current_browser: u64,
    options_result: u64,
    uuid: u64,
    uri_result: u64,
    new_tab_result: u64,
) -> u64 {
    create_browser_element(
        url,
        current_tab,
        data,
        existing_tab,
        current_browser,
        |tab, d| {
            order
                .borrow_mut()
                .push(format!("createTabOptions:{tab}:{d}"));
            options_result
        },
        || {
            order.borrow_mut().push("generateUuidv4".to_string());
            uuid
        },
        |tab, value| {
            order
                .borrow_mut()
                .push(format!("setSelected:{tab}:{value}"))
        },
        |u| {
            order.borrow_mut().push(format!("newURI:{u}"));
            uri_result
        },
        |uri, options| {
            order.borrow_mut().push(format!("addTab:{uri}:{options}"));
            new_tab_result
        },
        |tab, cur, u| {
            order
                .borrow_mut()
                .push(format!("configureNewTab:{tab}:{cur}:{u}"));
        },
        |tab, cur, u| {
            order
                .borrow_mut()
                .push(format!("registerGlance:{tab}:{cur}:{u}"))
        },
        |tab| order.borrow_mut().push(format!("selectTab:{tab}")),
    )
}

#[test]
fn unit_reference_add_path() {
    // P2: the reference add-path sequence (8 legs) + the return.
    let order = RefCell::new(Vec::new());
    let result = run_cbe(
        &order,
        "https://example.com",
        44,
        55,
        None,
        100,
        66,
        77,
        88,
        99,
    );
    assert_eq!(order.borrow().len(), 8);
    assert_eq!(result, 100);
}

#[test]
fn order_exact_sequence() {
    // P2: the EXACT add-path order — options → uuid → selected →
    // newURI → addTab → configure → register → selectTab.
    let order = RefCell::new(Vec::new());
    run_cbe(
        &order,
        "https://example.com",
        44,
        55,
        None,
        100,
        66,
        77,
        88,
        99,
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "createTabOptions:44:55",
            "generateUuidv4",
            "setSelected:44:true",
            "newURI:https://example.com",
            "addTab:88:66",
            "configureNewTab:99:44:77",
            "registerGlance:99:44:77",
            "selectTab:99",
        ]
    );
}

#[test]
fn existing_tab_short_circuit() {
    // P2: the EXISTING-tab ?? short-circuit — 6 legs (the newURI +
    // addTab legs SKIPPED; the existing handle flows into the
    // delegations + selectTab).
    let order = RefCell::new(Vec::new());
    run_cbe(&order, "u", 44, 55, Some(123), 100, 66, 77, 88, 99);
    assert_eq!(
        *order.borrow(),
        vec![
            "createTabOptions:44:55",
            "generateUuidv4",
            "setSelected:44:true",
            "configureNewTab:123:44:77",
            "registerGlance:123:44:77",
            "selectTab:123",
        ]
    );
}

#[test]
fn verbatim_true_write() {
    // P2: the `_selected = true` write carries the VERBATIM true.
    let order = RefCell::new(Vec::new());
    run_cbe(&order, "u", 44, 55, None, 100, 66, 77, 88, 99);
    assert!(order.borrow().contains(&"setSelected:44:true".to_string()));
}

#[test]
fn uuid_flows_into_delegations() {
    // P2: the uuid flows into BOTH the configureNewTab AND the
    // registerGlance legs (the same handle — the JS newUUID double
    // use).
    let order = RefCell::new(Vec::new());
    run_cbe(&order, "u", 44, 55, None, 100, 66, 999, 88, 777);
    let legs = order.borrow();
    assert_eq!(legs[5], "configureNewTab:777:44:999");
    assert_eq!(legs[6], "registerGlance:777:44:999");
}

#[test]
fn selected_tab_last() {
    // P2: the selectTab leg is the LAST leg (the gBrowser
    // .selectedTab write AFTER the delegations).
    let order = RefCell::new(Vec::new());
    run_cbe(&order, "u", 44, 55, None, 100, 66, 77, 88, 99);
    let legs = order.borrow();
    assert!(legs[7].starts_with("selectTab:"));
}

#[test]
fn family_b222_b221_delegation_pin() {
    // P2: the family pin — the createTabOptions seam DELEGATES to
    // the B222 port shape; configureNewTab/registerGlance — the
    // B221/B219 delegation shapes (the same manager family).
    let order = RefCell::new(Vec::new());
    run_cbe(&order, "u", 1, 2, None, 3, 4, 5, 6, 7);
    let legs = order.borrow();
    assert!(legs[0].starts_with("createTabOptions:"));
    assert!(legs.iter().any(|l| l == "generateUuidv4"));
    assert!(legs[5].starts_with("configureNewTab:"));
    assert!(legs[6].starts_with("registerGlance:"));
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the add path ALWAYS 8 legs; the existing
    // path ALWAYS 6 (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_cbe(
            &order,
            "u",
            i,
            i + 1,
            None,
            i + 2,
            i + 3,
            i + 4,
            i + 5,
            i + 6,
        );
        assert_eq!(order.borrow().len(), 8, "iteration {i}");
        let existing = RefCell::new(Vec::new());
        run_cbe(
            &existing,
            "u",
            i,
            i + 1,
            Some(i + 9),
            i + 2,
            i + 3,
            i + 4,
            i + 5,
            i + 6,
        );
        assert_eq!(existing.borrow().len(), 6, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles — the legs carry them verbatim.
    let order = RefCell::new(Vec::new());
    let result = run_cbe(
        &order,
        "u",
        u64::MAX,
        u64::MAX,
        None,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
        u64::MAX,
    );
    assert_eq!(result, u64::MAX);
    assert!(order
        .borrow()
        .contains(&format!("addTab:{}:{}", u64::MAX, u64::MAX)));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_cbe(&zero, "u", 0, 0, Some(0), 0, 0, 0, 0, 0);
    assert_eq!(zero.borrow().len(), 6);
}

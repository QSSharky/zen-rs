// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#clearHostTabSubtitle(browser)` —
// `src/zen/share/ZenShareManager.mjs:364` (Q2322 — size 10 —
// PRIVATE): the getTabForBrowser leg + the optional-chain
// guard + the removeAttribute + the querySelector/l10n legs —
// 1/2/5 legs. Citation: ZenShareManager.mjs:364 — the queue
// row Q2322 (own line, exact, no range). Pins from probe
// b235_probe.js P5 (Node v24 host-language reimplementation;
// NOT original-code runs).
use rewritten_rust::zen::share::clear_host_tab_subtitle;
use std::cell::RefCell;

fn runchts(
    order: &RefCell<Vec<String>>,
    browser: u64,
    tab: Option<u64>,
    has_attr: bool,
    query_result: Option<u64>,
) {
    clear_host_tab_subtitle(
        browser,
        |handle| {
            order.borrow_mut().push(format!("getTab:{handle}"));
            tab
        },
        |handle, attr| {
            order.borrow_mut().push(format!("hasAttr:{handle}:{attr}"));
            has_attr
        },
        |handle, attr| {
            order
                .borrow_mut()
                .push(format!("removeAttr:{handle}:{attr}"));
        },
        |handle, selector| {
            order
                .borrow_mut()
                .push(format!("querySelector:{handle}:{selector}"));
            query_result
        },
        |element, key, value| {
            order.borrow_mut().push(format!(
                "setArgs:{}:{key}:{value}",
                element
                    .map(|e| e.to_string())
                    .unwrap_or_else(|| "null".to_string())
            ));
        },
    );
}

fn reference_rchts(order: &RefCell<Vec<String>>, browser: u64, tab: Option<u64>, has_attr: bool) {
    // Independent test reference for the original body
    // (ZenShareManager.mjs:364-373): the getTab leg + the
    // optional-chain guard + the trio.
    order.borrow_mut().push(format!("getTab:{browser}"));
    if let Some(tab) = tab {
        order
            .borrow_mut()
            .push(format!("hasAttr:{tab}:zen-show-sublabel"));
        if has_attr {
            order
                .borrow_mut()
                .push(format!("removeAttr:{tab}:zen-show-sublabel"));
            order
                .borrow_mut()
                .push(format!("querySelector:{tab}:.zen-tab-sublabel"));
            order
                .borrow_mut()
                .push(format!("setArgs:{tab}:tabSubtitle:zen-default-pinned"));
        }
    }
}

#[test]
fn unit_reference_matrix() {
    // The port legs equal the independent reference (all three
    // arms).
    let port = RefCell::new(Vec::new());
    let reference = RefCell::new(Vec::new());
    runchts(&port, 33, Some(44), true, Some(44));
    reference_rchts(&reference, 33, Some(44), true);
    assert_eq!(*port.borrow(), *reference.borrow());
    runchts(&port, 33, Some(44), false, Some(44));
    reference_rchts(&reference, 33, Some(44), false);
    assert_eq!(*port.borrow(), *reference.borrow());
    runchts(&port, 33, None, true, Some(44));
    reference_rchts(&reference, 33, None, true);
    assert_eq!(*port.borrow(), *reference.borrow());
}

#[test]
fn null_tab_guard() {
    // The tab None arm — 1 leg ONLY: getTab; the optional
    // chain short-circuits — hasAttr NEVER runs (the probe P5
    // noTab witness).
    let order = RefCell::new(Vec::new());
    runchts(&order, 33, None, true, Some(44));
    assert_eq!(*order.borrow(), vec!["getTab:33".to_string()]);
}

#[test]
fn no_attribute_guard() {
    // The attribute-absent arm — 2 legs: getTab + hasAttr; the
    // trio NEVER runs (the probe P5 noAttr witness).
    let order = RefCell::new(Vec::new());
    runchts(&order, 33, Some(44), false, Some(44));
    assert_eq!(
        *order.borrow(),
        vec![
            "getTab:33".to_string(),
            "hasAttr:44:zen-show-sublabel".to_string(),
        ]
    );
}

#[test]
fn full_path_legs() {
    // The FULL arm — 5 legs in the EXACT JS order: getTab →
    // hasAttr → removeAttr → querySelector → setArgs (the
    // probe P5 full witness).
    let order = RefCell::new(Vec::new());
    runchts(&order, 33, Some(44), true, Some(44));
    assert_eq!(
        *order.borrow(),
        vec![
            "getTab:33".to_string(),
            "hasAttr:44:zen-show-sublabel".to_string(),
            "removeAttr:44:zen-show-sublabel".to_string(),
            "querySelector:44:.zen-tab-sublabel".to_string(),
            "setArgs:44:tabSubtitle:zen-default-pinned".to_string(),
        ]
    );
}

#[test]
fn verbatim_literals_pin() {
    // The VERBATIM literals ride the port side: «zen-show-
    // sublabel» (guard + removal), «zen-default-pinned»
    // (default subtitle), «.zen-tab-sublabel» (selector),
    // «tabSubtitle» (key).
    let order = RefCell::new(Vec::new());
    runchts(&order, 1, Some(2), true, Some(2));
    let legs = order.borrow();
    assert!(legs[1].ends_with("zen-show-sublabel"));
    assert!(legs[2].ends_with("zen-show-sublabel"));
    assert!(legs[3].contains(".zen-tab-sublabel"));
    assert!(legs[4].contains("tabSubtitle"));
}

#[test]
fn default_subtitle_pin() {
    // The «zen-default-pinned» literal is the setArgs value
    // (the probe P5 default-pin witness).
    let order = RefCell::new(Vec::new());
    runchts(&order, 1, Some(2), true, Some(2));
    assert_eq!(
        order.borrow()[4],
        "setArgs:2:tabSubtitle:zen-default-pinned"
    );
}

#[test]
fn literal_leg_counts() {
    // The counts: the tab-null 1; the attr-absent 2; the full
    // 5 (the three answer shapes).
    let no_tab = RefCell::new(Vec::new());
    runchts(&no_tab, 1, None, true, None);
    assert_eq!(no_tab.borrow().len(), 1);
    let no_attr = RefCell::new(Vec::new());
    runchts(&no_attr, 1, Some(2), false, None);
    assert_eq!(no_attr.borrow().len(), 2);
    let full = RefCell::new(Vec::new());
    runchts(&full, 1, Some(2), true, Some(2));
    assert_eq!(full.borrow().len(), 5);
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the arms stable (no drift).
    for i in 0..1000u64 {
        let no_tab = RefCell::new(Vec::new());
        runchts(&no_tab, i, None, i % 2 == 0, None);
        assert_eq!(no_tab.borrow().len(), 1, "iteration {i}");
        let full = RefCell::new(Vec::new());
        runchts(&full, i, Some(i + 1), true, Some(i + 1));
        assert_eq!(full.borrow().len(), 5, "iteration {i}");
        assert_eq!(
            full.borrow()[4],
            format!("setArgs:{}:tabSubtitle:zen-default-pinned", i + 1),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles flow verbatim through the trio.
    let order = RefCell::new(Vec::new());
    runchts(&order, u64::MAX, Some(u64::MAX), true, Some(u64::MAX));
    let legs = order.borrow();
    assert_eq!(legs.len(), 5);
    assert_eq!(
        legs[2],
        format!("removeAttr:{}:zen-show-sublabel", u64::MAX)
    );
    assert_eq!(
        legs[4],
        format!("setArgs:{}:tabSubtitle:zen-default-pinned", u64::MAX)
    );
}

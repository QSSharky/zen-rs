// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#registerGlance(newTab, currentTab,
// glanceId)` — `src/zen/glance/ZenGlanceManager.mjs:405` (Q1223): the
// glance registration (map entry + current-id write). Pins from
// probe b117_probe.js P4/P6 (Node v24 host-language reimplementation
// with recording harness; NOT original-code runs).
use rewritten_rust::zen::glance::{current_browser, register_glance, GlanceEntry, GlanceNode};
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_entry_fields_triplet() {
    // P4a: the map-set seam receives (glance_id, tab, parent_tab,
    // browser) with tab=newTab, parentTab=currentTab (:407-408).
    let h = Harness::default();
    register_glance(
        10,
        20,
        30,
        |new_tab| new_tab + 1, // linkedBrowser(10) = 11
        |id, tab, parent_tab, browser| {
            h.log
                .borrow_mut()
                .push(format!("set:{id}={tab}/{parent_tab}/{browser}"))
        },
        |_| {},
    );
    assert_eq!(*h.log.borrow(), vec!["set:30=10/20/11".to_string()]);
}

#[test]
fn unit_linked_browser_from_new_tab() {
    // P4b: the linked-browser read comes from the NEW tab (:409 —
    // `browser: newTab.linkedBrowser`), NOT from the current tab.
    let h = Harness::default();
    register_glance(
        10,
        20,
        30,
        |tab| {
            h.log.borrow_mut().push(format!("read:{tab}"));
            tab * 100
        },
        |_, _, _, _| {},
        |_| {},
    );
    assert_eq!(*h.log.borrow(), vec!["read:10".to_string()]);
}

#[test]
fn unit_set_precedes_current_id() {
    // P4c: the map set happens BEFORE `this.#currentGlanceID =
    // glanceId` (:406 before :411 — the order witness).
    let h = Harness::default();
    register_glance(
        1,
        2,
        3,
        |t| t,
        |_, _, _, _| h.log.borrow_mut().push("set".to_string()),
        |_| h.log.borrow_mut().push("currentId".to_string()),
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["set".to_string(), "currentId".to_string()]
    );
}

#[test]
fn unit_current_id_is_glance_id() {
    // The current-id write receives EXACTLY the glanceId argument
    // (:411 — not a derived value).
    let h = Harness::default();
    let mut received = None;
    register_glance(7, 8, 42, |t| t, |_, _, _, _| {}, |id| received = Some(id));
    assert_eq!(received, Some(42));
    assert_eq!(h.log.borrow().len(), 0);
}

#[test]
fn unit_single_browser_read() {
    // The linked-browser property is read EXACTLY once (one entry
    // field, one read — no duplicate decomposition).
    let reads = std::cell::Cell::new(0_usize);
    register_glance(
        5,
        6,
        7,
        |tab| {
            reads.set(reads.get() + 1);
            tab
        },
        |_, _, _, _| {},
        |_| {},
    );
    assert_eq!(reads.get(), 1);
}

#[test]
fn family_registration_feeds_current_browser() {
    // P6a chain: registerGlance writes the entry whose `browser`
    // member IS `newTab.linkedBrowser` (:409) — and
    // `currentBrowser` (Q1214, :266-268) reads that member back.
    // End-to-end: register(10, 20, 30) with linkedBrowser(10)=11 →
    // the getter yields node(11).
    let h = Harness::default();
    register_glance(
        10,
        20,
        30,
        |new_tab| new_tab + 1,
        |id, tab, parent_tab, browser| {
            h.log.borrow_mut().push(format!(
                "entry:{id}:tab={tab}:parent={parent_tab}:browser={browser}"
            ))
        },
        |_| {},
    );
    // The entry the getter would read: { tab: 10, parentTab: 20,
    // browser: 11 }.
    let registered = GlanceEntry {
        tab: GlanceNode { identity: 10 },
        parent_tab: GlanceNode { identity: 20 },
        browser: GlanceNode { identity: 11 },
    };
    assert_eq!(
        current_browser(Some(registered)),
        Some(GlanceNode { identity: 11 })
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["entry:30:tab=10:parent=20:browser=11".to_string()]
    );
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 repeated registrations — identical logs.
    let h = Harness::default();
    for i in 0..1000 {
        register_glance(
            i,
            i + 1,
            i + 2,
            |t| t + 1,
            |id, tab, parent_tab, browser| {
                h.log
                    .borrow_mut()
                    .push(format!("set:{id}:{tab}/{parent_tab}/{browser}"))
            },
            |_| {},
        );
    }
    assert_eq!(h.log.borrow().len(), 1000);
    assert_eq!(h.log.borrow()[0], "set:2:0/1/1");
}

#[test]
fn security_no_surface() {
    // The domain is u64 handles + seams: hostile handles are inert
    // data; the registration is total; the browser read is a pure
    // function of newTab.
    let h = Harness::default();
    register_glance(
        u64::MAX,
        0,
        u64::MAX,
        |t| t.wrapping_add(1),
        |id, tab, parent_tab, browser| {
            h.log
                .borrow_mut()
                .push(format!("set:{id}:{tab}/{parent_tab}/{browser}"))
        },
        |_| {},
    );
    assert_eq!(
        *h.log.borrow(),
        vec!["set:18446744073709551615:18446744073709551615/0/0".to_string()]
    );
}

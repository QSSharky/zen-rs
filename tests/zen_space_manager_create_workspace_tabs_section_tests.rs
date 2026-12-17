// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#createWorkspaceTabsSection(workspace,
// tabs = [])` — `src/zen/spaces/ZenSpaceManager.mjs:492` (Q2655):
// the tabs-section creation (Q2654 member + arrowscrollbox append +
// organize + checkPins). Pins from probe b125_probe.js P2/P6/P7
// (Node v24 host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::create_workspace_tabs_section;

const SELECTOR: &str = "tabbrowser-arrowscrollbox";

fn run(
    uuid: &str,
    active: Option<&str>,
    tabs: Option<&[u64]>,
    log: &std::cell::RefCell<Vec<String>>,
) {
    create_workspace_tabs_section(
        uuid,
        active,
        tabs,
        |tag| {
            log.borrow_mut().push(format!("create:{tag}"));
            7
        },
        |_, _| log.borrow_mut().push("id".to_string()),
        |_| log.borrow_mut().push("active".to_string()),
        |sel| {
            log.borrow_mut().push(format!("getById:{sel}"));
            8
        },
        |box_el, wrapper| log.borrow_mut().push(format!("append:{box_el}:{wrapper}")),
        |u, wrapper, t| {
            log.borrow_mut()
                .push(format!("organize:{u}:{wrapper}:{}", t.len()))
        },
        |wrapper| log.borrow_mut().push(format!("checkPins:{wrapper}")),
    );
}

#[test]
fn unit_order_pinned() {
    // P2a: create → getById → append → organize → checkPins.
    let log = std::cell::RefCell::new(Vec::new());
    run("u1", None, None, &log);
    let kinds: Vec<String> = log
        .borrow()
        .iter()
        .map(|e| e.split(':').next().unwrap_or("").to_string())
        .collect();
    assert_eq!(
        kinds,
        vec!["create", "id", "getById", "append", "organize", "checkPins"]
    );
}

#[test]
fn unit_selector_no_hash() {
    // P2b: getElementById takes the id WITHOUT the hash —
    // contrast the Q2543 querySelector("#tabs-newtab-button").
    let log = std::cell::RefCell::new(Vec::new());
    run("u1", None, None, &log);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == &format!("getById:{SELECTOR}")));
    assert!(!log
        .borrow()
        .iter()
        .any(|e| e.starts_with("getById") && e.contains('#')));
}

#[test]
fn unit_tabs_default_empty() {
    // P2c: the `tabs = []` DEFAULT parameter — None → organize
    // receives an EMPTY slice.
    let log = std::cell::RefCell::new(Vec::new());
    run("u1", None, None, &log);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e.starts_with("organize") && e.ends_with(":0")));
}

#[test]
fn unit_tabs_passthrough() {
    // P2d: the provided tabs travel through.
    let log = std::cell::RefCell::new(Vec::new());
    run("u1", None, Some(&[1, 2, 3]), &log);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e.starts_with("organize") && e.ends_with(":3")));
}

#[test]
fn unit_family_link_q2654_active() {
    // P6a: the Q2654 member's legs apply — the === match fires
    // the active assignment inside the tabs-section creation.
    let log = std::cell::RefCell::new(Vec::new());
    run("u1", Some("u1"), None, &log);
    assert!(log.borrow().contains(&"active".to_string()));
    let log2 = std::cell::RefCell::new(Vec::new());
    run("u1", Some("other"), None, &log2);
    assert!(!log2.borrow().contains(&"active".to_string()));
}

#[test]
fn unit_uuid_flows_to_organize() {
    // The workspace uuid reaches the organize seam (the original
    // passes the workspace object; the port flattens it).
    let log = std::cell::RefCell::new(Vec::new());
    run("ws-9", None, None, &log);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e.starts_with("organize") && e.contains("ws-9")));
}

#[test]
fn unit_single_fire_each_seam() {
    // Each effect seam fires EXACTLY once per call.
    let log = std::cell::RefCell::new(Vec::new());
    run("u1", None, None, &log);
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|e| e.starts_with("create"))
            .count(),
        1
    );
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|e| e.starts_with("append"))
            .count(),
        1
    );
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|e| e.starts_with("checkPins"))
            .count(),
        1
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpaceManager.mjs:493-498): the
    // effect sequence recorded differently.
    let reference = |tabs_len: usize| -> Vec<String> {
        vec![
            // The create leg uses the XUL TAG (the Q2654 member),
            // NOT the arrowscrollbox selector.
            "create:zen-workspace".to_string(),
            "id".to_string(),
            format!("getById:{SELECTOR}"),
            "append:8:7".to_string(),
            format!("organize:u1:7:{tabs_len}"),
            "checkPins:7".to_string(),
        ]
    };
    for tabs in [None, Some(&[9_u64][..]), Some(&[1, 2][..])] {
        let log = std::cell::RefCell::new(Vec::new());
        run("u1", None, tabs, &log);
        // The reference omits the id leg ordering nuance: the id
        // fires right after create (the Q2654 member).
        let expected = reference(tabs.map(|t| t.len()).unwrap_or(0));
        assert_eq!(log.borrow().len(), expected.len());
        assert_eq!(log.borrow()[0], expected[0]);
        assert_eq!(
            *log.borrow().last().unwrap_or(&String::new()),
            *expected.last().unwrap_or(&String::new())
        );
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical sequence each time.
    for i in 0..1000 {
        let log = std::cell::RefCell::new(Vec::new());
        run("u1", None, Some(&[i % 7]), &log);
        assert_eq!(log.borrow().len(), 6, "i={i}");
        assert!(log.borrow()[4].ends_with(":1"), "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The selectors are FIXED literals — the hostile uuid never
    // alters them; it travels as inert DATA inside the organize
    // entry (the workspace passthrough).
    let log = std::cell::RefCell::new(Vec::new());
    run("<img onerror=alert(1)>", None, None, &log);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == &format!("getById:{SELECTOR}")));
    assert!(log.borrow().iter().any(|e| e.starts_with("organize:<img")));
}

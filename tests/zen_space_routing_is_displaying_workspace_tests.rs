// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room units under test: `#isDisplayingWorkspace()` —
// `src/zen/space-routing/ZenSpaceRoutingManager.sys.mjs:489-498`
// (Q2364): the SIX-operand `&&` chain over the window state. Pins
// from probe b315_probe.js (24/24 — Node v24 host-language
// reimplementation; pairs with `is_space_route`). The leading-`#`
// drops in the Rust name (the B171 / Q2757 precedent).
use rewritten_rust::zen::space_routing::is_displaying_workspace;
use std::cell::RefCell;

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_all_conditions_match_and_read_order() {
    // Q1 + Q11: every operand true and the id matches -> TRUE; the
    // read order mirrors the JS chain operand-for-operand:
    // closed -> toolbar -> gZenStartup -> gZenWorkspaces -> active.
    let calls = RefCell::new(Vec::<&'static str>::new());
    let r = is_displaying_workspace(
        Some(7),
        |_: u64| {
            calls.borrow_mut().push("closed");
            false
        },
        |_: u64| {
            calls.borrow_mut().push("toolbar");
            Some(true)
        },
        |_: u64| {
            calls.borrow_mut().push("startup");
            Some(true)
        },
        |_: u64| {
            calls.borrow_mut().push("enabled");
            Some(true)
        },
        |_: u64| {
            calls.borrow_mut().push("active");
            Some("ws1".to_string())
        },
        "ws1",
    );
    assert!(r);
    assert_eq!(
        calls.borrow().as_slice(),
        ["closed", "toolbar", "startup", "enabled", "active"]
    );
}

#[test]
fn unit_none_window_skips_every_read() {
    // Q2: a falsy window (!win) skips ALL reads — the seams never
    // run and the answer is false.
    let n = RefCell::new(0usize);
    let r = is_displaying_workspace(
        None,
        |_: u64| {
            *n.borrow_mut() += 1;
            true
        },
        |_: u64| {
            *n.borrow_mut() += 1;
            Some(true)
        },
        |_: u64| {
            *n.borrow_mut() += 1;
            Some(true)
        },
        |_: u64| {
            *n.borrow_mut() += 1;
            Some(true)
        },
        |_: u64| {
            *n.borrow_mut() += 1;
            Some("ws1".to_string())
        },
        "ws1",
    );
    assert!(!r);
    assert_eq!(*n.borrow(), 0, "falsy window skips ALL reads");
}

#[test]
fn unit_closed_window_stops_chain() {
    // Q3: win.closed true -> !win.closed false — the toolbar read
    // and everything after NEVER run.
    let n = RefCell::new(0usize);
    let r = is_displaying_workspace(
        Some(1),
        |_: u64| true,
        |_: u64| {
            *n.borrow_mut() += 1;
            Some(true)
        },
        |_: u64| {
            *n.borrow_mut() += 1;
            Some(true)
        },
        |_: u64| {
            *n.borrow_mut() += 1;
            Some(true)
        },
        |_: u64| {
            *n.borrow_mut() += 1;
            Some("ws1".to_string())
        },
        "ws1",
    );
    assert!(!r);
    assert_eq!(*n.borrow(), 0, "toolbar and later never read");
}

#[test]
fn unit_broken_toolbar_chain_stops() {
    // Q4: a null toolbar (the `?.` chain broken — None) answers
    // false and the startup/enabled/active reads NEVER run.
    let n = RefCell::new(0usize);
    let r = is_displaying_workspace(
        Some(1),
        |_: u64| false,
        |_: u64| None,
        |_: u64| {
            *n.borrow_mut() += 1;
            Some(true)
        },
        |_: u64| {
            *n.borrow_mut() += 1;
            Some(true)
        },
        |_: u64| {
            *n.borrow_mut() += 1;
            Some("ws1".to_string())
        },
        "ws1",
    );
    assert!(!r);
    assert_eq!(*n.borrow(), 0, "startup/enabled/active never read");
}

#[test]
fn unit_toolbar_not_visible_false() {
    // Q5: toolbar visible false -> !!false — the answer is false.
    let r = is_displaying_workspace(
        Some(1),
        |_: u64| false,
        |_: u64| Some(false),
        |_: u64| Some(true),
        |_: u64| Some(true),
        |_: u64| Some("ws1".to_string()),
        "ws1",
    );
    assert!(!r);
}

#[test]
fn unit_broken_startup_chain_stops() {
    // Q6: a null gZenStartup (the `?.` chain broken) answers false
    // and the enabled/active reads NEVER run.
    let n = RefCell::new(0usize);
    let r = is_displaying_workspace(
        Some(1),
        |_: u64| false,
        |_: u64| Some(true),
        |_: u64| None,
        |_: u64| {
            *n.borrow_mut() += 1;
            Some(true)
        },
        |_: u64| {
            *n.borrow_mut() += 1;
            Some("ws1".to_string())
        },
        "ws1",
    );
    assert!(!r);
    assert_eq!(*n.borrow(), 0, "enabled/active never read");
}

#[test]
fn unit_workspace_guard_protects_active_read() {
    // Q7 + Q8: the DIRECT activeWorkspace access is GUARDED by the
    // workspaceEnabled operand — with the chain broken (None) OR
    // workspaceEnabled false, the active read NEVER fires.
    let n1 = RefCell::new(0usize);
    let r1 = is_displaying_workspace(
        Some(1),
        |_: u64| false,
        |_: u64| Some(true),
        |_: u64| Some(true),
        |_: u64| None,
        |_: u64| {
            *n1.borrow_mut() += 1;
            Some("ws1".to_string())
        },
        "ws1",
    );
    assert!(!r1);
    assert_eq!(*n1.borrow(), 0, "broken chain -> active not read");

    let n2 = RefCell::new(0usize);
    let r2 = is_displaying_workspace(
        Some(1),
        |_: u64| false,
        |_: u64| Some(true),
        |_: u64| Some(true),
        |_: u64| Some(false),
        |_: u64| {
            *n2.borrow_mut() += 1;
            Some("ws1".to_string())
        },
        "ws1",
    );
    assert!(!r2);
    assert_eq!(*n2.borrow(), 0, "enabled false -> active NOT read");
}

#[test]
fn unit_active_mismatch_strict() {
    // Q9: the final comparison is STRICT === — a different id
    // answers false.
    let r = is_displaying_workspace(
        Some(1),
        |_: u64| false,
        |_: u64| Some(true),
        |_: u64| Some(true),
        |_: u64| Some(true),
        |_: u64| Some("ws2".to_string()),
        "ws1",
    );
    assert!(!r);
}

#[test]
fn unit_null_active_never_equals_string() {
    // Q10: a null activeWorkspace (None seam) NEVER equals the
    // string id — the strict comparison holds.
    let r = is_displaying_workspace(
        Some(1),
        |_: u64| false,
        |_: u64| Some(true),
        |_: u64| Some(true),
        |_: u64| Some(true),
        |_: u64| None,
        "ws1",
    );
    assert!(!r);
}

#[test]
fn unit_purity_x1000() {
    // Q12: the predicate is PURE — 1000 identical runs.
    for _ in 0..1000 {
        let r = is_displaying_workspace(
            Some(3),
            |_: u64| false,
            |_: u64| Some(true),
            |_: u64| Some(true),
            |_: u64| Some(true),
            |_: u64| Some("ws1".to_string()),
            "ws1",
        );
        assert!(r);
    }
}

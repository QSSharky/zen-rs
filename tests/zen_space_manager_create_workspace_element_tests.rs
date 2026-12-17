// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#createWorkspaceElement(workspace)`
// — `src/zen/spaces/ZenSpaceManager.mjs:483` (Q2654): the
// workspace element creation (XUL tag, id=uuid, active under the
// === match). Pins from probe b125_probe.js P1/P6/P7 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::create_workspace_element;

const TAG: &str = "zen-workspace";

#[test]
fn unit_tag_verbatim() {
    // P1a: the XUL tag "zen-workspace" — VERBATIM, reaches the
    // creation seam first.
    let mut seen = String::new();
    create_workspace_element(
        "u1",
        None,
        |tag| {
            seen = tag.to_string();
            7
        },
        |_, _| {},
        |_| {},
    );
    assert_eq!(seen, TAG);
    assert_eq!(seen, "zen-workspace");
}

#[test]
fn unit_id_set_to_uuid() {
    // P1a: workspaceWrapper.id = workspace.uuid — the uuid
    // passes through as the id.
    let mut id = String::new();
    create_workspace_element(
        "uuid-42",
        None,
        |_| 7,
        |_, got| id = got.to_string(),
        |_| {},
    );
    assert_eq!(id, "uuid-42");
}

#[test]
fn unit_match_sets_active() {
    // P1b: the === match — active = true assigned.
    let fired = std::cell::Cell::new(false);
    create_workspace_element("u1", Some("u1"), |_| 7, |_, _| {}, |_| fired.set(true));
    assert!(fired.get());
}

#[test]
fn unit_mismatch_no_active() {
    // P1c: the mismatch — NO active assignment (the attribute
    // stays ABSENT, not false).
    let fired = std::cell::Cell::new(false);
    create_workspace_element("u1", Some("other"), |_| 7, |_, _| {}, |_| fired.set(true));
    assert!(!fired.get());
}

#[test]
fn unit_null_active_no_match() {
    // P1d: the null/undefined active workspace — null === string
    // is false, no assignment.
    let fired = std::cell::Cell::new(false);
    create_workspace_element("u1", None, |_| 7, |_, _| {}, |_| fired.set(true));
    assert!(!fired.get());
}

#[test]
fn unit_empty_string_match() {
    // P1e: "" === "" IS a match — the comparison is strict but
    // NOT empty-guarded.
    let fired = std::cell::Cell::new(false);
    create_workspace_element("", Some(""), |_| 7, |_, _| {}, |_| fired.set(true));
    assert!(fired.get());
}

#[test]
fn unit_returns_the_created_element() {
    // The creation seam's handle returns from the port.
    let wrapper = create_workspace_element("u1", None, |_| 99, |_, _| {}, |_| {});
    assert_eq!(wrapper, 99);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpaceManager.mjs:484-489): the
    // record built with explicit string comparison.
    let reference = |uuid: &str, active: Option<&str>| -> Vec<(&'static str, String)> {
        let mut rec = vec![("create", TAG.to_string()), ("id", uuid.to_string())];
        if let Some(a) = active {
            if a == uuid {
                rec.push(("active", "true".to_string()));
            }
        }
        rec
    };
    for (uuid, active) in [
        ("u1", Some("u1")),
        ("u1", Some("x")),
        ("u1", None),
        ("", Some("")),
    ] {
        let got = std::cell::RefCell::new(Vec::new());
        create_workspace_element(
            uuid,
            active,
            |tag| {
                got.borrow_mut().push(("create", tag.to_string()));
                1
            },
            |_, v| got.borrow_mut().push(("id", v.to_string())),
            |_| {
                got.borrow_mut().push(("active", "true".to_string()));
            },
        );
        assert_eq!(
            *got.borrow(),
            reference(uuid, active),
            "uuid={uuid} active={active:?}"
        );
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical record each time.
    for i in 0..1000 {
        let uuid = if i % 2 == 0 { "u1" } else { "u2" };
        let active = if i % 3 == 0 { Some("u1") } else { None };
        let got = std::cell::RefCell::new(Vec::new());
        create_workspace_element(
            uuid,
            active,
            |_| 1,
            |_, v| got.borrow_mut().push(("id", v.to_string())),
            |_| {
                got.borrow_mut().push(("active", "true".to_string()));
            },
        );
        let expected_active = active == Some(uuid);
        assert_eq!(
            got.borrow().last().map(|(k, _)| *k == "active"),
            Some(expected_active),
            "i={i}"
        );
    }
}

#[test]
fn security_no_surface() {
    // The uuid is inert data (assigned as the id, never
    // interpreted); hostile strings travel untouched.
    let mut id = String::new();
    create_workspace_element(
        "<script>alert(1)</script>",
        None,
        |_| 1,
        |_, v| id = v.to_string(),
        |_| {},
    );
    assert_eq!(id, "<script>alert(1)</script>");
    assert!(!id.contains("//"));
}

#[test]
fn family_link_q2655() {
    // P6a: the Q2655 sibling consumes THIS port — the id/active
    // legs apply through the tabs-section creation.
    use rewritten_rust::zen::spaces::create_workspace_tabs_section;
    let active_fired = std::cell::Cell::new(false);
    create_workspace_tabs_section(
        "u1",
        Some("u1"),
        None,
        |_| 7,
        |_, _| {},
        |_| active_fired.set(true),
        |_| 8,
        |_, _| {},
        |_, _, _| {},
        |_| {},
    );
    assert!(active_fired.get());
}

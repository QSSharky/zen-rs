// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.

// Clean-room unit under test: `openThemePickerForWorkspace` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2422` (Q2506): the
// #editingWorkspaceId writer (:2423 — the B092 getter's pair), the
// onWorkspaceChange call, the panel attribute removal and the
// PanelMultiView popup — call ORDER state → change → removeAttribute →
// openPopup; the literals "hidepopovertail" / "bottomleft topleft"
// pass through the seam args verbatim. Probe pins
// (/tmp/opencode/b094_probe.js P1–P8, Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::{open_theme_picker_for_workspace, Workspace};

fn ws(uuid: &str) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: 0,
    }
}

#[test]
fn unit_state_write() {
    // Probe P1: the state takes the uuid verbatim (the field write at
    // :2423 — the editing_workspace_id getter reads it back).
    let mut state = None;
    open_theme_picker_for_workspace(&mut state, &ws("w-1"), &|_| {}, &|_| {}, &|_| {});
    assert_eq!(state, Some("w-1".to_string()));
}

#[test]
fn branch_call_order() {
    // Probe P5: the seam-call ORDER — change → removeAttribute →
    // openPopup (the state write precedes all seams — code structure +
    // probe P1: the state is set BEFORE onWorkspaceChange fires).
    let order = std::cell::RefCell::new(Vec::<&'static str>::new());
    let mut state = None;
    open_theme_picker_for_workspace(
        &mut state,
        &ws("w-1"),
        &|_| order.borrow_mut().push("change"),
        &|_| order.borrow_mut().push("removeAttr"),
        &|_| order.borrow_mut().push("popup"),
    );
    assert_eq!(*order.borrow(), vec!["change", "removeAttr", "popup"]);
    assert_eq!(state, Some("w-1".to_string()));
}

#[test]
fn branch_change_receives_workspace() {
    // Probe P2: onWorkspaceChange receives the SAME workspace value.
    let seen = std::cell::RefCell::new(None::<Workspace>);
    let target = ws("w-9");
    open_theme_picker_for_workspace(
        &mut None,
        &target,
        &|w| *seen.borrow_mut() = Some(w.clone()),
        &|_| {},
        &|_| {},
    );
    assert_eq!(*seen.borrow(), Some(target));
}

#[test]
fn branch_attribute_name_verbatim() {
    // Probe P3: the attribute name "hidepopovertail" passes through the
    // seam arg verbatim (the K_PANEL_OPEN_DELAY_MS literal-arg precedent).
    let seen = std::cell::RefCell::new(String::new());
    open_theme_picker_for_workspace(
        &mut None,
        &ws("w-1"),
        &|_| {},
        &|name| *seen.borrow_mut() = name.to_string(),
        &|_| {},
    );
    assert_eq!(*seen.borrow(), "hidepopovertail");
}

#[test]
fn branch_position_verbatim() {
    // Probe P4: the popup position "bottomleft topleft" passes through
    // the seam arg verbatim (the triggerEvent/anchor/panel handles are
    // caller-captured — the B089 opaque-handles convention).
    let seen = std::cell::RefCell::new(String::new());
    open_theme_picker_for_workspace(&mut None, &ws("w-1"), &|_| {}, &|_| {}, &|position| {
        *seen.borrow_mut() = position.to_string()
    });
    assert_eq!(*seen.borrow(), "bottomleft topleft");
}

#[test]
fn domain_overwrite_and_empty_uuid() {
    // Probe P6/P7: a second call OVERWRITES the state; an EMPTY uuid is
    // NOT filtered (Some("") — the B092 no-filter convention; a JS null
    // uuid is unrepresentable — Workspace.uuid: String, ambient contract).
    let mut state = None;
    open_theme_picker_for_workspace(&mut state, &ws("w-2"), &|_| {}, &|_| {}, &|_| {});
    open_theme_picker_for_workspace(&mut state, &ws("w-3"), &|_| {}, &|_| {}, &|_| {});
    assert_eq!(state, Some("w-3".to_string()));
    open_theme_picker_for_workspace(&mut state, &ws(""), &|_| {}, &|_| {}, &|_| {});
    assert_eq!(state, Some(String::new()));
}

#[test]
fn purity_determinism() {
    // Repeated identical setups → identical state + seam arguments.
    for _ in 0..3 {
        let mut state = None;
        let pos = std::cell::RefCell::new(String::new());
        open_theme_picker_for_workspace(&mut state, &ws("w-1"), &|_| {}, &|_| {}, &|p| {
            *pos.borrow_mut() = p.to_string()
        });
        assert_eq!(state, Some("w-1".to_string()));
        assert_eq!(*pos.borrow(), "bottomleft topleft");
    }
}

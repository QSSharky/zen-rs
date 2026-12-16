// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `handlePanelClose` —
// `src/zen/spaces/ZenGradientGenerator.mjs:2489` (Q2509): the panel-close
// handler (conditional update with the verbatim `false` literal, the
// unconditional uninit, the truthiness-guarded editing-workspace block
// with the null-write → setAttribute → getActiveWorkspace →
// onWorkspaceChange order). Probe pins (/tmp/opencode/b096_probe.js
// P1–P10, Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::spaces::{handle_panel_close, Workspace};
use std::cell::Cell;
use std::cell::RefCell;

fn ws(uuid: &str, tab: usize) -> Workspace {
    Workspace {
        uuid: uuid.to_string(),
        container_tab_id: tab,
    }
}

/// The call-log harness: every seam pushes its marker; the port sees
/// only the closures (the B089/B092 convention).
fn harness() -> RefCell<Vec<String>> {
    RefCell::new(Vec::new())
}

#[test]
fn unit_falsy_updated_skips_update() {
    // Probe P1/P2/P4/P9: `updated` falsy (undefined ≡ false in the Rust
    // bool model — the B088 falsy precedent) → the update seam is NEVER
    // called; `uninit` fires unconditionally; editing null → the block
    // is skipped. Purity: repeated calls are identical.
    for _ in 0..2 {
        let log = harness();
        let mut editing: Option<String> = None;
        handle_panel_close(
            false,
            &mut editing,
            &|skip: bool| log.borrow_mut().push(format!("update({skip})")),
            &|| log.borrow_mut().push("uninit".to_string()),
            &|name: &str, value: &str| {
                log.borrow_mut()
                    .push(format!("setAttribute({name}={value})"))
            },
            &|| {
                log.borrow_mut().push("getActiveWorkspace".to_string());
                ws("active-ws", 7)
            },
            &|w: &Workspace| log.borrow_mut().push(format!("change({})", w.uuid)),
        );
        assert_eq!(*log.borrow(), vec!["uninit".to_string()]);
        assert_eq!(editing, None);
    }
}

#[test]
fn unit_truthy_updated_passes_false_verbatim() {
    // Probe P3/P9: `updated` truthy → `update_current_workspace(false)`
    // — the `false` literal passes through the seam ARGS verbatim (the
    // B094 literal-arg precedent); the call lands BEFORE uninit.
    let log = harness();
    let mut editing: Option<String> = None;
    handle_panel_close(
        true,
        &mut editing,
        &|skip: bool| log.borrow_mut().push(format!("update({skip})")),
        &|| log.borrow_mut().push("uninit".to_string()),
        &|_name: &str, _value: &str| {},
        &|| ws("active-ws", 7),
        &|_w: &Workspace| {},
    );
    assert_eq!(
        *log.borrow(),
        vec!["update(false)".to_string(), "uninit".to_string()]
    );
}

#[test]
fn branch_combined_order_full_sequence() {
    // Probe P7: the combined path — update(false) → uninit →
    // setAttribute(hidepopovertail=true) → getActiveWorkspace →
    // change(active) — the exact JS order (:2490-2498).
    let log = harness();
    let mut editing = Some("uuid-2".to_string());
    handle_panel_close(
        true,
        &mut editing,
        &|skip: bool| log.borrow_mut().push(format!("update({skip})")),
        &|| log.borrow_mut().push("uninit".to_string()),
        &|name: &str, value: &str| {
            log.borrow_mut()
                .push(format!("setAttribute({name}={value})"))
        },
        &|| {
            log.borrow_mut().push("getActiveWorkspace".to_string());
            ws("active-ws", 7)
        },
        &|w: &Workspace| log.borrow_mut().push(format!("change({})", w.uuid)),
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "update(false)".to_string(),
            "uninit".to_string(),
            "setAttribute(hidepopovertail=true)".to_string(),
            "getActiveWorkspace".to_string(),
            "change(active-ws)".to_string(),
        ]
    );
    assert_eq!(editing, None);
}

#[test]
fn branch_editing_null_skips_block() {
    // Probe P4: editing null (the field's :2402 start) → the block is
    // SKIPPED (no setAttribute, no change); uninit still fires.
    let log = harness();
    let mut editing: Option<String> = None;
    handle_panel_close(
        false,
        &mut editing,
        &|_skip: bool| {},
        &|| log.borrow_mut().push("uninit".to_string()),
        &|_name: &str, _value: &str| log.borrow_mut().push("setAttribute".to_string()),
        &|| ws("active-ws", 7),
        &|_w: &Workspace| log.borrow_mut().push("change".to_string()),
    );
    assert_eq!(*log.borrow(), vec!["uninit".to_string()]);
}

#[test]
fn branch_editing_empty_string_falsy_quirk() {
    // Probe P5 — QUIRK PINNED: `#editingWorkspaceId = ""` is JS-FALSY →
    // the block is SKIPPED and the field is NOT overwritten (stays
    // Some("")). A naive `is_some()` guard would diverge (fire on "");
    // the B092 "JS falsiness lives at the CONSUMERS" contract — this
    // function is the consumer of the :2494 truthiness test.
    let log = harness();
    let mut editing = Some(String::new());
    handle_panel_close(
        false,
        &mut editing,
        &|_skip: bool| {},
        &|| log.borrow_mut().push("uninit".to_string()),
        &|_name: &str, _value: &str| log.borrow_mut().push("setAttribute".to_string()),
        &|| ws("active-ws", 7),
        &|_w: &Workspace| log.borrow_mut().push("change".to_string()),
    );
    assert_eq!(*log.borrow(), vec!["uninit".to_string()]);
    assert_eq!(editing, Some(String::new()));
}

#[test]
fn branch_editing_truthy_sequence_and_field_write() {
    // Probe P6: truthy editing → the block fires IN ORDER: the null
    // write (field → None, observed after the call) → setAttribute with
    // the verbatim literals → getActiveWorkspace → onWorkspaceChange
    // receiving the ACTIVE workspace (not the editing id).
    let log = harness();
    let mut editing = Some("uuid-1".to_string());
    handle_panel_close(
        false,
        &mut editing,
        &|_skip: bool| log.borrow_mut().push("update".to_string()),
        &|| log.borrow_mut().push("uninit".to_string()),
        &|name: &str, value: &str| {
            log.borrow_mut()
                .push(format!("setAttribute({name}={value})"))
        },
        &|| {
            log.borrow_mut().push("getActiveWorkspace".to_string());
            ws("active-ws", 7)
        },
        &|w: &Workspace| log.borrow_mut().push(format!("change({})", w.uuid)),
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "uninit".to_string(),
            "setAttribute(hidepopovertail=true)".to_string(),
            "getActiveWorkspace".to_string(),
            "change(active-ws)".to_string(),
        ]
    );
    assert_eq!(editing, None);
}

#[test]
fn purity_repeat_call_state_converges() {
    // Probe P8: the seam writes `updated` (:2433) and the block
    // null-writes the field — so a REPEAT call (caller re-reads the
    // state: updated=false via the seam's :2433 write, editing=None via
    // the port's null-write) fires only `uninit` again. Idempotent
    // convergence; no crash on the second pass.
    let log = harness();
    let updated_cell = Cell::new(true);
    let mut editing = Some("uuid-3".to_string());
    // FIRST call — the caller passes the current state (updated=true).
    handle_panel_close(
        updated_cell.get(),
        &mut editing,
        &|skip: bool| {
            // JS :2433 — the seam writes this.updated = skipSave (the
            // caller models the field write).
            updated_cell.set(skip);
            log.borrow_mut().push(format!("update({skip})"));
        },
        &|| log.borrow_mut().push("uninit".to_string()),
        &|name: &str, value: &str| {
            log.borrow_mut()
                .push(format!("setAttribute({name}={value})"))
        },
        &|| {
            log.borrow_mut().push("getActiveWorkspace".to_string());
            ws("active-ws", 7)
        },
        &|w: &Workspace| log.borrow_mut().push(format!("change({})", w.uuid)),
    );
    // SECOND call — the caller re-reads the state: the seam wrote
    // updated=false (:2433) on the first pass; the port's null-write
    // already emptied editing.
    handle_panel_close(
        updated_cell.get(),
        &mut editing,
        &|skip: bool| {
            updated_cell.set(skip);
            log.borrow_mut().push(format!("update({skip})"));
        },
        &|| log.borrow_mut().push("uninit".to_string()),
        &|name: &str, value: &str| {
            log.borrow_mut()
                .push(format!("setAttribute({name}={value})"))
        },
        &|| {
            log.borrow_mut().push("getActiveWorkspace".to_string());
            ws("active-ws", 7)
        },
        &|w: &Workspace| log.borrow_mut().push(format!("change({})", w.uuid)),
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "update(false)".to_string(),
            "uninit".to_string(),
            "setAttribute(hidepopovertail=true)".to_string(),
            "getActiveWorkspace".to_string(),
            "change(active-ws)".to_string(),
            "uninit".to_string(),
        ]
    );
    assert_eq!(editing, None);
}

#[test]
fn edge_whitespace_id_is_truthy() {
    // Probe P10: a whitespace-only id is a NON-EMPTY string → TRUTHY in
    // JS → the block fires (the emptiness test is `=== ""`, not a trim).
    let log = harness();
    let mut editing = Some(" ".to_string());
    handle_panel_close(
        false,
        &mut editing,
        &|_skip: bool| {},
        &|| log.borrow_mut().push("uninit".to_string()),
        &|name: &str, value: &str| {
            log.borrow_mut()
                .push(format!("setAttribute({name}={value})"))
        },
        &|| {
            log.borrow_mut().push("getActiveWorkspace".to_string());
            ws("active-ws", 7)
        },
        &|w: &Workspace| log.borrow_mut().push(format!("change({})", w.uuid)),
    );
    assert_eq!(
        *log.borrow(),
        vec![
            "uninit".to_string(),
            "setAttribute(hidepopovertail=true)".to_string(),
            "getActiveWorkspace".to_string(),
            "change(active-ws)".to_string(),
        ]
    );
    assert_eq!(editing, None);
}

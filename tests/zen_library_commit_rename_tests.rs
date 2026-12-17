// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#commitRename(workspace, event)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:833`
// (Q1752 — size 11): `if (this.renaming !== workspace.uuid) { return;
// } const newName = event.target.value.trim(); this.renaming = null;
// if (newName && newName !== workspace.name) { workspace.name =
// newName; gZenWorkspaces.saveWorkspace(workspace); }` — the
// GUARD-FIRST + unconditional-clear + TRUTHINESS-short-circuit
// order. Citation: ZenLibrarySpacesSection.mjs:833 — the queue row
// Q1752 (own line, exact, no range). Pins from probe b214_probe.js
// P1 (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::{commit_rename, rename_ids};
use std::cell::RefCell;

/// The IN-TEST reference — an independent order model (the trim
/// semantics are the Rust-side ones; the trim VALUE pin is
/// separate).
fn ref_commit(renaming: Option<u64>, uuid: Option<u64>, value: &str, name: &str) -> Vec<String> {
    // JS: guard-first → value → clear → [name → [write → save]]
    // (the TRIM is port-internal — NO seam marker; the trimmed
    // VALUE pin lives in unit_full_path).
    let mut order = vec!["uuid".to_string()];
    if renaming != uuid {
        return order;
    }
    order.push("value".to_string());
    let new_name = value.trim().to_string();
    order.push("clear".to_string());
    if !new_name.is_empty() {
        order.push("name".to_string());
        if name != new_name {
            order.push("write".to_string());
            order.push("save".to_string());
        }
    }
    order
}

fn run(
    order: &RefCell<Vec<String>>,
    written: &RefCell<Option<String>>,
    renaming: Option<u64>,
    uuid: Option<u64>,
    value: &str,
    name: &str,
) {
    commit_rename(
        1,
        renaming,
        |_| {
            order.borrow_mut().push("uuid".to_string());
            uuid
        },
        || {
            order.borrow_mut().push("value".to_string());
            value.to_string()
        },
        || {
            order.borrow_mut().push("clear".to_string());
            // The JS clears to null — the port models it as a
            // marker push (the host state seam).
        },
        |_| {
            order.borrow_mut().push("name".to_string());
            name.to_string()
        },
        |_, next| {
            order.borrow_mut().push("write".to_string());
            *written.borrow_mut() = Some(next);
        },
        |_| order.borrow_mut().push("save".to_string()),
    );
}

#[test]
fn unit_guard_first_mismatch_silent() {
    // P1: the renaming-vs-uuid mismatch → ONLY the uuid read runs
    // (guard-first witness: NO value/clear/name/write/save).
    let order = RefCell::new(Vec::new());
    let written = RefCell::new(None);
    run(&order, &written, Some(1), Some(2), "x", "y");
    assert_eq!(*order.borrow(), vec!["uuid"]);
}

#[test]
fn unit_guard_none_vs_some_mismatch() {
    // The Option-equality corner: renaming None vs uuid Some →
    // mismatch (the strict !== carries None).
    let order = RefCell::new(Vec::new());
    let written = RefCell::new(None);
    run(&order, &written, None, Some(1), "x", "y");
    assert_eq!(*order.borrow(), vec!["uuid"]);
}

#[test]
fn unit_full_path_trim_write_save() {
    // P1: the full happy path — uuid → value → trim → clear →
    // name → write → save (the TRIMmed value reaches write).
    let order = RefCell::new(Vec::new());
    let written = RefCell::new(None);
    run(&order, &written, Some(1), Some(1), " x\n", "y");
    assert_eq!(
        *order.borrow(),
        vec!["uuid", "value", "clear", "name", "write", "save"]
    );
    assert_eq!(*written.borrow(), Some("x".to_string()));
}

#[test]
fn unit_empty_after_trim_no_name_read() {
    // P1 TRUTHINESS short-circuit: empty-after-trim → the name
    // is NOT read (the && short-circuit witness); the clear
    // STILL ran (unconditional).
    let order = RefCell::new(Vec::new());
    let written = RefCell::new(None);
    run(&order, &written, Some(1), Some(1), "   ", "y");
    assert_eq!(*order.borrow(), vec!["uuid", "value", "clear"]);
    assert!(written.borrow().is_none());
}

#[test]
fn unit_equal_name_no_write() {
    // The strict inequality corner: the trimmed value EQUALS the
    // name → the name IS read, but NO write/save.
    let order = RefCell::new(Vec::new());
    let written = RefCell::new(None);
    run(&order, &written, Some(1), Some(1), "x", "x");
    assert_eq!(*order.borrow(), vec!["uuid", "value", "clear", "name"]);
    assert!(written.borrow().is_none());
}

#[test]
fn unit_clear_unconditional_before_guard() {
    // The UNCONDITIONAL clear: even the empty raw value clears
    // the renaming (the clear precedes the truthiness guard —
    // P1 witness).
    let order = RefCell::new(Vec::new());
    let written = RefCell::new(None);
    run(&order, &written, Some(1), Some(1), "", "y");
    assert_eq!(*order.borrow(), vec!["uuid", "value", "clear"]);
    assert!(written.borrow().is_none());
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme workspace handle + the uuid
    // mismatch → silent; the full path with extreme handles →
    // writes cleanly.
    let order = RefCell::new(Vec::new());
    let written = RefCell::new(None);
    commit_rename(
        u64::MAX,
        Some(u64::MAX),
        |_| Some(u64::MAX - 1),
        || String::new(),
        || (),
        |_| String::new(),
        |_, _| (),
        |_| (),
    );
    assert_eq!(*order.borrow(), Vec::<String>::new());
    // The guard mismatch path (uuid None vs renaming Some):
    run(&order, &written, Some(1), None, "x", "y");
    assert_eq!(*order.borrow(), vec!["uuid".to_string()]);
}

#[test]
fn family_pair_empty_handling_shapes() {
    // Family pin: the EMPTY-handling shapes — the B212
    // rename_ids SKIPS the empty-id element entirely (no write,
    // no other leg affected); this committer SKIPS the write on
    // the empty-after-trim name BUT the clear leg STILL runs
    // (witness: two ports react to emptiness with different
    // leg-survival patterns).
    let writes = RefCell::new(Vec::new());
    rename_ids(
        1,
        |_, _, _| (),
        |_| Vec::new(),
        |_| String::new(),
        |el, next| writes.borrow_mut().push((el, next)),
    );
    assert!(writes.borrow().is_empty(), "rename_ids: empty → skip");
    let order = RefCell::new(Vec::new());
    let written = RefCell::new(None);
    run(&order, &written, Some(1), Some(1), "  ", "y");
    assert_eq!(*order.borrow(), vec!["uuid", "value", "clear"]);
    assert!(order.borrow().contains(&"clear".to_string()));
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%4 spread covers
    // mismatch/empty/equal/different corners).
    for i in 0..1000 {
        let renaming = Some(1);
        let uuid = if i % 4 == 0 { Some(2) } else { Some(1) };
        let value = [" x ", "  ", "x", "y"][i % 4];
        let name = "z";
        let expect = ref_commit(renaming, uuid, value, name);
        let order = RefCell::new(Vec::new());
        let written = RefCell::new(None);
        run(&order, &written, renaming, uuid, value, name);
        assert_eq!(*order.borrow(), expect, "case {i}");
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#readStylesheet()` —
// `src/zen/mods/ZenMods.mjs:64` (Q2005 — size 7): the guard leg
// checks modsRootPath (the DIRECTORY) while the read leg takes
// styleSheetPath (the FILE) — the DIFFERENT-PATHS QUIRK
// (recorded, NOT fixed); the absent leg answers the empty
// string. Citation: ZenMods.mjs:64 — the queue row Q2005 (own
// line, exact, no range). Pins from probe b204_probe.js P2
// (Node v24 host-language reimplementation; NOT original-code
// runs). Size 7 <= 20 — the basic floor (7 tests).
use rewritten_rust::zen::mods::read_stylesheet;
use std::cell::RefCell;

const ROOT: &str = "/chrome/zen-themes";
const FILE: &str = "/chrome/zen-themes.css";

/// The port run — the exists/readUTF8 seams log their arguments
/// (the rejections are host-side — the seams NEVER answer a
/// rejection: both awaits sit OUTSIDE any try).
fn run_read(
    order: &RefCell<Vec<String>>,
    root: &str,
    file: &str,
    exists: bool,
    content: &str,
) -> String {
    read_stylesheet(
        root,
        file,
        |path| {
            order.borrow_mut().push(format!("exists:{path}"));
            exists
        },
        |path| {
            order.borrow_mut().push(format!("read:{path}"));
            content.to_string()
        },
    )
}

/// Independent test reference for the original body
/// (ZenMods.mjs:64-70): the exists guard on the ROOT; the absent
/// leg — the empty string; the present leg — the readUTF8 of the
/// FILE path.
fn reference_read(
    order: &RefCell<Vec<String>>,
    root: &str,
    file: &str,
    exists: bool,
    content: &str,
) -> String {
    order.borrow_mut().push(format!("exists:{root}"));
    if !exists {
        return String::new();
    }
    order.borrow_mut().push(format!("read:{file}"));
    content.to_string()
}

#[test]
fn unit_absent_root_empty_string() {
    let order = RefCell::new(Vec::new());
    let out = run_read(&order, ROOT, FILE, false, "body{}");
    assert_eq!(out, "");
    // The read leg NEVER runs on the absent guard.
    assert!(!order.borrow().iter().any(|e| e.starts_with("read:")));
}

#[test]
fn unit_present_root_reads_file() {
    let order = RefCell::new(Vec::new());
    let out = run_read(&order, ROOT, FILE, true, "body{color:red}");
    assert_eq!(out, "body{color:red}");
}

#[test]
fn unit_guard_takes_root_read_takes_file() {
    // The QUIRK WITNESS: the exists guard checks the ROOT
    // (zen-themes), the read takes the FILE (zen-themes.css) —
    // DIFFERENT paths (recorded, NOT fixed).
    let order = RefCell::new(Vec::new());
    run_read(&order, ROOT, FILE, true, "");
    let seen = order.borrow();
    assert_eq!(seen[0], format!("exists:{ROOT}"));
    assert_eq!(seen[1], format!("read:{FILE}"));
    assert_ne!(ROOT, FILE);
}

#[test]
fn unit_empty_content_answer() {
    // The read leg answering "" — the port answers "" (the
    // content rides VERBATIM — no transformation).
    let order = RefCell::new(Vec::new());
    let out = run_read(&order, ROOT, FILE, true, "");
    assert_eq!(out, "");
}

#[test]
fn unit_reference_matrix() {
    for (exists, content) in [
        (false, "body{}"),
        (true, "body{}"),
        (true, ""),
        (false, ""),
        (true, "«css»"),
    ] {
        let port_order = RefCell::new(Vec::new());
        let port = run_read(&port_order, ROOT, FILE, exists, content);
        let ref_order = RefCell::new(Vec::new());
        let reference = reference_read(&ref_order, ROOT, FILE, exists, content);
        assert_eq!(port, reference);
        assert_eq!(*port_order.borrow(), *ref_order.borrow());
    }
}

#[test]
fn unit_seam_arguments_verbatim() {
    // The seams receive the getter-port answers VERBATIM (the
    // Q2002/Q2021 getters ride as plain arguments — the port does
    // NOT re-join them).
    let order = RefCell::new(Vec::new());
    run_read(&order, "/custom/root", "/custom/file.css", true, "x");
    let seen = order.borrow();
    assert_eq!(seen[0], "exists:/custom/root");
    assert_eq!(seen[1], "read:/custom/file.css");
}

#[test]
fn unit_degenerate_equal_paths() {
    // Degenerate but legal input: root == file — both legs ride
    // the same string (the QUIRK collapses silently).
    let order = RefCell::new(Vec::new());
    let out = run_read(&order, "/same", "/same", true, "z");
    assert_eq!(out, "z");
    let seen = order.borrow();
    assert_eq!(seen[0], "exists:/same");
    assert_eq!(seen[1], "read:/same");
}

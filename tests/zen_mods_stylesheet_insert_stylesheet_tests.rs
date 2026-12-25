// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#insertStylesheet()` —
// `src/zen/mods/ZenMods.mjs:72` (Q2006 — size 8): the THREE legs
// inside ONE try (the readStylesheet await / the #modsBackend
// getter / the rebuildModsStyles call) — the SINGLE catch logs
// the VERBATIM template + the stringified detail. Citation:
// ZenMods.mjs:72 — the queue row Q2006 (own line, exact, no
// range). Pins from probe b204_probe.js P3 (Node v24
// host-language reimplementation; NOT original-code runs). Size
// 8 <= 20 — the basic floor (7 tests).
use rewritten_rust::zen::mods::insert_stylesheet;
use std::cell::RefCell;

const TEMPLATE: &str = "[ZenMods]: Error rebuilding mods styles:";

/// The port run — the three leg seams answer the given verdicts
/// (the B203 download guard-throw precedent: the seams carry the
/// stringified details).
fn run_insert(
    order: &RefCell<Vec<String>>,
    read: Result<String, String>,
    backend: Result<u64, String>,
    rebuild: Result<(), String>,
) {
    insert_stylesheet(
        || {
            order.borrow_mut().push("read".to_string());
            read
        },
        || {
            order.borrow_mut().push("backend".to_string());
            backend
        },
        |handle, content| {
            order
                .borrow_mut()
                .push(format!("rebuild:{handle}:{content}"));
            rebuild
        },
        |template, detail| {
            order.borrow_mut().push(format!("warn:{template}|{detail}"));
        },
    );
}

/// Independent test reference for the original body
/// (ZenMods.mjs:72-79): the try — read, then the getter, then the
/// rebuild call; the catch — the VERBATIM warn template + the
/// stringified detail (the FIRST failing leg owns the warn; the
/// later legs never run).
fn reference_insert(
    order: &RefCell<Vec<String>>,
    read: Result<String, String>,
    backend: Result<u64, String>,
    rebuild: Result<(), String>,
) {
    order.borrow_mut().push("read".to_string());
    let content = match read {
        Err(detail) => {
            order.borrow_mut().push(format!("warn:{TEMPLATE}|{detail}"));
            return;
        }
        Ok(content) => content,
    };
    order.borrow_mut().push("backend".to_string());
    let handle = match backend {
        Err(detail) => {
            order.borrow_mut().push(format!("warn:{TEMPLATE}|{detail}"));
            return;
        }
        Ok(handle) => handle,
    };
    order
        .borrow_mut()
        .push(format!("rebuild:{handle}:{content}"));
    if let Err(detail) = rebuild {
        order.borrow_mut().push(format!("warn:{TEMPLATE}|{detail}"));
    }
}

#[test]
fn unit_happy_no_warn() {
    let order = RefCell::new(Vec::new());
    run_insert(&order, Ok("css".to_string()), Ok(9), Ok(()));
    assert_eq!(*order.borrow(), vec!["read", "backend", "rebuild:9:css"]);
}

#[test]
fn unit_read_throw_warns() {
    let order = RefCell::new(Vec::new());
    run_insert(&order, Err("io-fail".to_string()), Ok(9), Ok(()));
    assert_eq!(
        *order.borrow(),
        vec!["read".to_string(), format!("warn:{TEMPLATE}|io-fail")]
    );
}

#[test]
fn unit_backend_throw_warns() {
    // The getter leg (Q2001 acquisition) — a getService throw
    // lands in the SAME catch.
    let order = RefCell::new(Vec::new());
    run_insert(
        &order,
        Ok("css".to_string()),
        Err("xpcom-fail".to_string()),
        Ok(()),
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "read".to_string(),
            "backend".to_string(),
            format!("warn:{TEMPLATE}|xpcom-fail"),
        ]
    );
}

#[test]
fn unit_rebuild_throw_warns() {
    let order = RefCell::new(Vec::new());
    run_insert(
        &order,
        Ok("css".to_string()),
        Ok(9),
        Err("ns-dead".to_string()),
    );
    assert_eq!(
        *order.borrow(),
        vec![
            "read".to_string(),
            "backend".to_string(),
            "rebuild:9:css".to_string(),
            format!("warn:{TEMPLATE}|ns-dead"),
        ]
    );
}

#[test]
fn unit_empty_content_still_rebuilds() {
    // The guard is the THROW, NOT the content — the empty read
    // still rebuilds.
    let order = RefCell::new(Vec::new());
    run_insert(&order, Ok(String::new()), Ok(9), Ok(()));
    assert_eq!(*order.borrow(), vec!["read", "backend", "rebuild:9:"]);
}

#[test]
fn unit_reference_matrix() {
    // The port order+warn equals the independent reference across
    // the leg-verdict matrix.
    let reads = [Ok("css".to_string()), Err("r-fail".to_string())];
    let backends = [Ok(9u64), Err("b-fail".to_string())];
    let rebuilds = [Ok(()), Err("w-fail".to_string())];
    for read in &reads {
        for backend in &backends {
            for rebuild in &rebuilds {
                let port_order = RefCell::new(Vec::new());
                run_insert(&port_order, read.clone(), backend.clone(), rebuild.clone());
                let ref_order = RefCell::new(Vec::new());
                reference_insert(&ref_order, read.clone(), backend.clone(), rebuild.clone());
                assert_eq!(*port_order.borrow(), *ref_order.borrow());
            }
        }
    }
}

#[test]
fn unit_warn_template_verbatim() {
    // The template rides VERBATIM (the trailing colon; the
    // stringified detail is the SECOND console.warn argument —
    // the port-owned template, the host owns the stringification).
    let order = RefCell::new(Vec::new());
    run_insert(&order, Err("detail-here".to_string()), Ok(9), Ok(()));
    let seen = order.borrow();
    assert_eq!(seen.len(), 2);
    assert!(seen[1].starts_with("warn:[ZenMods]: Error rebuilding mods styles:|"));
    assert!(seen[1].ends_with("|detail-here"));
}

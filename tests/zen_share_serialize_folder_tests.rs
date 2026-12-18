// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#serializeFolder(folder)` —
// `src/zen/share/ZenShareManager.mjs:233` (Q2314 — size 7 —
// PRIVATE): the VERBATIM «Folder» fallback (the JS truthiness
// `folder.label || "Folder"`) + the serializeItems delegation with
// the VERBATIM false literal (`{ pinned: false }`). Citation:
// ZenShareManager.mjs:233 — the queue row Q2314 (own line, exact,
// no range). Pins from probe b233_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::share::{serialize_folder, ShareItem};
use std::cell::RefCell;

fn run_sf(
    order: &RefCell<Vec<String>>,
    folder: u64,
    label: Option<String>,
) -> rewritten_rust::zen::share::SerializedFolder {
    serialize_folder(folder, label, |handle, pinned| {
        order
            .borrow_mut()
            .push(format!("serItems:{handle}:{pinned}"));
        vec![ShareItem::Tab(rewritten_rust::zen::share::SerializedTab {
            kind: "tab",
            url: "https://x".to_string(),
            label: None,
            image: None,
            is_pinned: false,
        })]
    })
}

fn reference_sf(
    order: &RefCell<Vec<String>>,
    folder: u64,
    label: Option<String>,
) -> (String, usize) {
    // Independent test reference for the original body
    // (ZenShareManager.mjs:233-239): name = label || "Folder" +
    // ONE serializeItems leg with pinned=false.
    order.borrow_mut().push(format!("serItems:{folder}:false"));
    let name = match label {
        Some(l) if !l.is_empty() => l,
        _ => "Folder".to_string(),
    };
    (name, 1)
}

#[test]
fn unit_reference_delegation() {
    // The port legs equal the independent reference (the single
    // delegation + the same name).
    let port_order = RefCell::new(Vec::new());
    let ref_order = RefCell::new(Vec::new());
    let port = run_sf(&port_order, 7, Some("My Folder".to_string()));
    let (name, _items) = reference_sf(&ref_order, 7, Some("My Folder".to_string()));
    assert_eq!(*port_order.borrow(), *ref_order.borrow());
    assert_eq!(port.name, name);
}

#[test]
fn order_exact_sequence() {
    // ONE leg in the EXACT position: the serializeItems
    // delegation (the probe P2 leg witness).
    let order = RefCell::new(Vec::new());
    run_sf(&order, 7, Some("L".to_string()));
    assert_eq!(*order.borrow(), vec!["serItems:7:false".to_string()]);
}

#[test]
fn verbatim_false_literal_pin() {
    // The VERBATIM false literal (`{ pinned: false }` content)
    // rides the seam leg (the port-side literal through the seam).
    let order = RefCell::new(Vec::new());
    run_sf(&order, 3, None);
    assert!(order.borrow()[0].ends_with(":false"));
    assert_eq!(order.borrow()[0], "serItems:3:false");
}

#[test]
fn name_flow() {
    // A non-empty label flows VERBATIM into the name field (the
    // probe P2 name witness).
    let folder = run_sf(&RefCell::new(Vec::new()), 7, Some("My Folder".to_string()));
    assert_eq!(folder.name, "My Folder");
    assert_eq!(folder.kind, "folder");
}

#[test]
fn empty_label_fallback() {
    // The TRUTHINESS fallback: «» → «Folder» (the probe P2
    // empty-fallback witness).
    let folder = run_sf(&RefCell::new(Vec::new()), 7, Some(String::new()));
    assert_eq!(folder.name, "Folder");
}

#[test]
fn null_label_fallback() {
    // The TRUTHINESS fallback: None (JS null/undefined) → «Folder»
    // (the probe P2 null-fallback witness).
    let folder = run_sf(&RefCell::new(Vec::new()), 7, None);
    assert_eq!(folder.name, "Folder");
}

#[test]
fn items_flow() {
    // The items array flows verbatim from the seam (the leg result
    // — one tab entry).
    let folder = run_sf(&RefCell::new(Vec::new()), 7, None);
    assert_eq!(folder.items.len(), 1);
    match &folder.items[0] {
        ShareItem::Tab(t) => assert_eq!(t.url, "https://x"),
        _ => assert!(false, "expected a tab item"),
    }
}

#[test]
fn purity_x1000() {
    // 1000 iterations — ALWAYS 1 leg; the name stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        let label = if i % 2 == 0 {
            Some(format!("L{i}"))
        } else {
            None
        };
        let folder = run_sf(&order, i, label.clone());
        assert_eq!(order.borrow().len(), 1, "iteration {i}");
        let expected = match label {
            Some(l) => l,
            None => "Folder".to_string(),
        };
        assert_eq!(folder.name, expected, "iteration {i}");
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handle + a 4096-char label flow verbatim.
    let long = "z".repeat(4096);
    let order = RefCell::new(Vec::new());
    let folder = run_sf(&order, u64::MAX, Some(long.clone()));
    assert_eq!(order.borrow()[0], format!("serItems:{}:false", u64::MAX));
    assert_eq!(folder.name, long);
}

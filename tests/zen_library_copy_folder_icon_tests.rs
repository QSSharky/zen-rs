// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#copyFolderIcon(copy)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:599`
// (Q1742 — size 11): the icon query, the OPTIONAL realElements
// chain (the get RUNS unconditionally; the ?.querySelector is the
// optional leg), the BOTH-icons guard, the children spread, the
// deep clone and the replaceChildren. Citation:
// ZenLibrarySpacesSection.mjs:599 — the queue row Q1742 (own
// line, exact, no range). Pins from probe b218_probe.js P3
// (Node v24 host-language reimplementation; NOT original-code
// runs).
use rewritten_rust::zen::library::copy_folder_icon;
use std::cell::RefCell;

/// The IN-TEST reference — the full-path leg sequence.
fn ref_cfi(copy: u64, icon: u64, real: u64, real_icon: u64, kids: &[u64]) -> Vec<String> {
    let mut legs = vec![
        format!("queryIcon:{copy}:.tab-group-folder-icon"),
        format!("realGet:{copy}"),
        format!("realQueryIcon:{real}:.tab-group-folder-icon"),
        format!("children:{real_icon}"),
    ];
    for kid in kids {
        legs.push(format!("clone:{kid}"));
    }
    legs.push(format!(
        "replaceChildren:{icon}:{}",
        kids.iter()
            .map(|k| k.to_string())
            .collect::<Vec<_>>()
            .join(",")
    ));
    legs
}

/// The harness — the icon/real/children fixtures + the order log.
fn run_cfi(
    order: &RefCell<Vec<String>>,
    copy: u64,
    icon: Option<u64>,
    real: Option<u64>,
    real_icon: Option<u64>,
    kids: Vec<u64>,
) {
    copy_folder_icon(
        copy,
        move |c, sel| {
            order.borrow_mut().push(format!("queryIcon:{c}:{sel}"));
            icon
        },
        move |c| {
            order.borrow_mut().push(format!("realGet:{c}"));
            real
        },
        move |r, sel| {
            order.borrow_mut().push(format!("realQueryIcon:{r}:{sel}"));
            real_icon
        },
        move |r| {
            order.borrow_mut().push(format!("children:{r}"));
            kids.clone()
        },
        |kid| {
            order.borrow_mut().push(format!("clone:{kid}"));
            kid
        },
        |icon_handle, clones| {
            order.borrow_mut().push(format!(
                "replaceChildren:{icon_handle}:{}",
                clones
                    .iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<_>>()
                    .join(",")
            ));
        },
    );
}

#[test]
fn unit_reference_full_path() {
    // P3: the reference full-path sequence matches.
    let expected = ref_cfi(11, 22, 33, 44, &[7, 8]);
    let order = RefCell::new(Vec::new());
    run_cfi(&order, 11, Some(22), Some(33), Some(44), vec![7, 8]);
    assert_eq!(*order.borrow(), expected);
    assert_eq!(expected.len(), 7);
}

#[test]
fn order_exact_sequence() {
    // P3: the EXACT order — queryIcon → realGet → realQueryIcon →
    // children → clone×N → replaceChildren.
    let order = RefCell::new(Vec::new());
    run_cfi(&order, 11, Some(22), Some(33), Some(44), vec![7, 8]);
    assert_eq!(
        *order.borrow(),
        vec![
            "queryIcon:11:.tab-group-folder-icon",
            "realGet:11",
            "realQueryIcon:33:.tab-group-folder-icon",
            "children:44",
            "clone:7",
            "clone:8",
            "replaceChildren:22:7,8",
        ]
    );
}

#[test]
fn verbatim_selector() {
    // P3: «.tab-group-folder-icon» is VERBATIM on BOTH query legs.
    let order = RefCell::new(Vec::new());
    run_cfi(&order, 1, Some(2), Some(3), Some(4), vec![]);
    let legs = order.borrow();
    assert!(legs.contains(&"queryIcon:1:.tab-group-folder-icon".to_string()));
    assert!(legs.contains(&"realQueryIcon:3:.tab-group-folder-icon".to_string()));
}

#[test]
fn icon_missing_real_legs_still_run() {
    // P3: the icon-None corner — the realGet + realQueryIcon STILL
    // run (the JS computes both BEFORE the guard) → 3 legs, NO
    // replaceChildren.
    let order = RefCell::new(Vec::new());
    run_cfi(&order, 1, None, Some(2), Some(3), vec![9]);
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert!(!legs.iter().any(|l| l.starts_with("replaceChildren")));
    assert!(!legs.iter().any(|l| l.starts_with("clone")));
}

#[test]
fn real_get_missing_query_never_called() {
    // P3: the realGet-None corner — the ?.querySelector is NEVER
    // called (the optional chain) → 2 legs.
    let order = RefCell::new(Vec::new());
    run_cfi(&order, 1, Some(2), None, None, vec![9]);
    let legs = order.borrow();
    assert_eq!(legs.len(), 2);
    assert!(!legs.iter().any(|l| l.starts_with("realQueryIcon")));
    assert!(!legs.iter().any(|l| l.starts_with("clone")));
}

#[test]
fn real_icon_missing_guard() {
    // P3: the realIcon-None corner — the realQueryIcon RUNS (get
    // present) → undefined → the guard → 3 legs, NO clones.
    let order = RefCell::new(Vec::new());
    run_cfi(&order, 1, Some(2), Some(3), None, vec![9]);
    let legs = order.borrow();
    assert_eq!(legs.len(), 3);
    assert!(!legs.iter().any(|l| l.starts_with("clone")));
}

#[test]
fn clone_spread_order() {
    // P3: the children order is PRESERVED through the clone spread
    // (the JS [...children].map(cloneNode) — the order in, the
    // order out).
    let order = RefCell::new(Vec::new());
    run_cfi(&order, 1, Some(2), Some(3), Some(4), vec![31, 32, 33]);
    let legs = order.borrow();
    assert_eq!(legs[4], "clone:31");
    assert_eq!(legs[5], "clone:32");
    assert_eq!(legs[6], "clone:33");
    assert_eq!(legs[7], "replaceChildren:2:31,32,33");
}

#[test]
fn purity_x1000() {
    // 1000 iterations — the full path with 1 child ALWAYS 6 legs
    // (queryIcon + realGet + realQueryIcon + children + clone +
    // replaceChildren); the literals stable (no drift).
    for i in 0..1000u64 {
        let order = RefCell::new(Vec::new());
        run_cfi(&order, i, Some(i + 1), Some(i + 2), Some(i + 3), vec![i]);
        let legs = order.borrow();
        assert_eq!(legs.len(), 6, "iteration {i}");
        assert_eq!(
            legs[0],
            format!("queryIcon:{i}:.tab-group-folder-icon"),
            "iteration {i}"
        );
        assert_eq!(
            legs[5],
            format!("replaceChildren:{}:{}", i + 1, i),
            "iteration {i}"
        );
    }
}

#[test]
fn security_extremes() {
    // u64::MAX handles + empty children (the replaceChildren with
    // the EMPTY clone list — the trailing colon, no payload).
    let order = RefCell::new(Vec::new());
    run_cfi(
        &order,
        u64::MAX,
        Some(u64::MAX),
        Some(u64::MAX),
        Some(u64::MAX),
        vec![],
    );
    let legs = order.borrow();
    assert_eq!(legs.len(), 5);
    assert_eq!(legs[4], format!("replaceChildren:{}:", u64::MAX));
    // Zero handles.
    let zero = RefCell::new(Vec::new());
    run_cfi(&zero, 0, Some(0), Some(0), Some(0), vec![0]);
    assert_eq!(zero.borrow()[4], "clone:0");
    assert_eq!(zero.borrow()[5], "replaceChildren:0:0");
}

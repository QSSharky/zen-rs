// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#renameIds(copy)` —
// `src/zen/library/sections/ZenLibrarySpacesSection.mjs:531`
// (Q1740 — size 8): `copy.setAttribute(lazy.LIBRARY_COPY_ATTRIBUTE,
// "true"); for (const element of [copy, ...copy.querySelectorAll
// ("[id]")]) { if (element.id) { element.id = `${element.id}-copy`; } }`
// — the FIRST setAttribute leg + the copy-first iteration + the
// empty-id skip. Citation: ZenLibrarySpacesSection.mjs:531 — the
// queue row Q1740 (own line, exact, no range). Pins from probe
// b212_probe.js P2 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::library::rename_ids;
use std::cell::RefCell;

/// The IN-TEST reference — an independent rename model.
fn ref_rename(copy: u64, found: &[u64], ids: &[(u64, String)]) -> Vec<(u64, String)> {
    // JS: setAttribute first (no write here — the attr leg is
    // separate); then [copy, ...found] with the empty-id skip.
    let mut writes = Vec::new();
    for element in std::iter::once(copy).chain(found.iter().copied()) {
        let id = ids
            .iter()
            .find(|&&(handle, _)| handle == element)
            .map(|&(_, ref text)| text.clone())
            .unwrap_or_default();
        if !id.is_empty() {
            writes.push((element, format!("{id}-copy")));
        }
    }
    writes
}

#[test]
fn unit_set_attribute_first_verbatim() {
    // P2: the setAttribute leg runs FIRST with the VERBATIM
    // resolved attribute name «zen-library-copy» (the lazy getter
    // value — ZenLibraryUtils.sys.mjs:63) + the value «true».
    let triple = RefCell::new((0u64, String::new(), String::new()));
    rename_ids(
        1,
        |el, attr, val| *triple.borrow_mut() = (el, attr.to_string(), val.to_string()),
        |_| Vec::new(),
        |_| String::new(),
        |_, _| (),
    );
    assert_eq!(
        *triple.borrow(),
        (1, "zen-library-copy".to_string(), "true".to_string())
    );
}

#[test]
fn unit_iteration_order_copy_first() {
    // P2 order witness: the COPY is renamed FIRST, then the found
    // elements in order (the [copy, ...found] list).
    let order = RefCell::new(Vec::new());
    rename_ids(
        1,
        |_, _, _| (),
        |_| vec![2, 3],
        |h| format!("id-{h}"),
        |el, next| order.borrow_mut().push((el, next)),
    );
    assert_eq!(
        *order.borrow(),
        vec![
            (1, "id-1-copy".to_string()),
            (2, "id-2-copy".to_string()),
            (3, "id-3-copy".to_string()),
        ]
    );
}

#[test]
fn unit_query_selector_verbatim() {
    // P2: the VERBATIM selector «[id]» reaches the querySelectorAll
    // seam (bracket attribute selector).
    let selector = RefCell::new(String::new());
    rename_ids(
        1,
        |_, _, _| (),
        |s| {
            *selector.borrow_mut() = s.to_string();
            Vec::new()
        },
        |_| String::new(),
        |_, _| (),
    );
    assert_eq!(*selector.borrow(), "[id]");
}

#[test]
fn unit_empty_id_skipped() {
    // P2: the EMPTY id is FALSY — NO write for that element (the
    // other elements still rename).
    let writes = RefCell::new(Vec::new());
    rename_ids(
        1,
        |_, _, _| (),
        |_| vec![2, 3],
        |h| {
            if h == 2 {
                String::new()
            } else {
                format!("id-{h}")
            }
        },
        |el, next| writes.borrow_mut().push((el, next)),
    );
    assert_eq!(
        *writes.borrow(),
        vec![(1, "id-1-copy".to_string()), (3, "id-3-copy".to_string()),]
    );
}

#[test]
fn unit_suffix_verbatim() {
    // P2: the «-copy» suffix is VERBATIM (hyphen + copy).
    let next = RefCell::new(String::new());
    rename_ids(
        1,
        |_, _, _| (),
        |_| Vec::new(),
        |_| "base".to_string(),
        |_, text| *next.borrow_mut() = text,
    );
    assert_eq!(*next.borrow(), "base-copy");
}

#[test]
fn unit_all_empty_no_writes() {
    // Every id empty → ZERO writes (the skip fires for all).
    let writes = RefCell::new(Vec::new());
    rename_ids(
        1,
        |_, _, _| (),
        |_| vec![2],
        |_| String::new(),
        |el, next| writes.borrow_mut().push((el, next)),
    );
    assert!(writes.borrow().is_empty());
}

#[test]
fn unit_security_extreme_handles_no_panic() {
    // Security pin: the extreme handles flow through the legs.
    let next = RefCell::new(String::new());
    rename_ids(
        u64::MAX,
        |_, _, _| (),
        |_| vec![u64::MAX],
        |_| "max".to_string(),
        |_, text| *next.borrow_mut() = text,
    );
    // The LAST write is the found element's (copy first).
    assert_eq!(*next.borrow(), "max-copy");
}

#[test]
fn family_pair_falsy_empty_skip() {
    // Family pin: the FALSY-empty family — the B208 preview_url
    // guard trips on the EMPTY path (falsy); the B209 insert_code
    // normalizes the falsy code to ""; this renamer SKIPS the
    // empty-id element entirely (witness: three ports branch on
    // empty-string falsiness with three different reactions —
    // guard / normalize / skip).
    let writes = RefCell::new(Vec::new());
    rename_ids(
        1,
        |_, _, _| (),
        |_| Vec::new(),
        |_| String::new(),
        |el, next| writes.borrow_mut().push((el, next)),
    );
    assert!(writes.borrow().is_empty(), "empty id → skip");
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every invocation matches the independent
    // reference — stable answers, no drift (the i%3 spread covers
    // all/some/none-empty id shapes).
    for i in 0..1000 {
        let found = vec![i as u64 + 1, i as u64 + 2];
        let ids: Vec<(u64, String)> = vec![
            (i as u64, format!("id-{i}")),
            (
                i as u64 + 1,
                if i % 3 == 0 {
                    String::new()
                } else {
                    format!("id-{}", i + 1)
                },
            ),
            (i as u64 + 2, format!("id-{}", i + 2)),
        ];
        let expect = ref_rename(i as u64, &found, &ids);
        let writes = RefCell::new(Vec::new());
        rename_ids(
            i as u64,
            |_, _, _| (),
            |_| found.clone(),
            |h| {
                ids.iter()
                    .find(|&&(handle, _)| handle == h)
                    .map(|&(_, ref text)| text.clone())
                    .unwrap_or_default()
            },
            |el, next| writes.borrow_mut().push((el, next)),
        );
        assert_eq!(*writes.borrow(), expect, "case {i}");
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#bookmarkChildrenToItems(children,
// depth)` — the leading-`#` private convention DROPPED (B171) —
// `src/zen/migration/ZenMigrationUtils.sys.mjs:543-568` (Q1979 —
// size 26): the recursive PlacesUtils-insertTree walker. Citation:
// ZenMigrationUtils.sys.mjs:543 — the queue row Q1979 (own line,
// exact, no range). Pins from probe b397_probe.js BC1-BC11 (Node v24
// host-language reimplementation; NOT original-code runs). The
// Gecko TYPE_FOLDER/TYPE_BOOKMARK values are host-extract
// parameters (decision B6) — the tests use ARBITRARY constants
// (TF=2/TB=1); the port treats them as opaque. Import: the FULL
// module path (the B397 mod.rs NOTE).
use rewritten_rust::zen::migration::utils::{
    bookmark_children_to_items, BookmarkChild, BookmarkItem,
};

const TF: i64 = 2; // arbitrary — the host owns the Gecko value
const TB: i64 = 1;

// --- harness ---------------------------------------------------------------

/// The fake WHATWG parse seam (the normalize_url B395 contract).
fn parse_seam(s: &str) -> Option<(String, String)> {
    let idx = s.find("://")?;
    Some((format!("{}:", &s[..idx]), s.to_string()))
}

fn tab_child(child_type: Option<i64>, title: &str, url: Option<&str>) -> BookmarkChild {
    BookmarkChild {
        child_type,
        title: title.to_string(),
        url: url.map(String::from),
        children: Vec::new(),
    }
}

fn folder_child(title: &str, children: Vec<BookmarkChild>) -> BookmarkChild {
    BookmarkChild {
        child_type: Some(TF),
        title: title.to_string(),
        url: None,
        children,
    }
}

fn run(children: &[BookmarkChild], depth: usize) -> Vec<BookmarkItem> {
    bookmark_children_to_items(children, depth, TF, TB, &parse_seam)
}

/// The IN-TEST reference — an independent recursive model.
fn ref_bcm(children: &[BookmarkChild], depth: usize) -> Vec<BookmarkItem> {
    if depth > 32 {
        return Vec::new();
    }
    let mut result: Vec<BookmarkItem> = Vec::new();
    for child in children {
        if child.child_type == Some(TF) {
            let items = ref_bcm(&child.children, depth + 1);
            if !items.is_empty() {
                result.push(BookmarkItem::Folder {
                    title: child.title.clone(),
                    items,
                });
            }
        } else if child.child_type.is_none() || child.child_type == Some(TB) {
            let url = rewritten_rust::zen::migration::utils::normalize_url(
                child.url.as_deref(),
                parse_seam,
            )
            .filter(|u| !u.is_empty());
            if let Some(url) = url {
                result.push(BookmarkItem::Tab {
                    url,
                    title: child.title.clone(),
                });
            }
        }
    }
    result
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_depth_guard() {
    // BC1: depth 33 > 32 — the EMPTY result (the guard BEFORE the
    // loop — the convert twin).
    let tree = [tab_child(Some(TB), "T", Some("https://e.com/x"))];
    assert!(run(&tree, 33).is_empty());
    // depth 32 PROCESSES (the strict > — the convert CV2 twin).
    assert_eq!(run(&tree, 32).len(), 1);
}

#[test]
fn unit_folder_branch_length_guard() {
    // BC4: type === TYPE_FOLDER — a NON-EMPTY recursion pushes the
    // folder (title `|| ""`); an EMPTY recursion pushes NOTHING.
    let r1 = run(
        &[folder_child(
            "F",
            vec![tab_child(Some(TB), "T", Some("https://e.com/x"))],
        )],
        0,
    );
    let r2 = run(&[folder_child("F", Vec::new())], 0);
    assert_eq!(r1.len(), 1);
    match &r1[0] {
        BookmarkItem::Folder { title, items } => {
            assert_eq!(title, "F");
            assert_eq!(items.len(), 1);
        }
        _ => panic!("expected a folder entry"),
    }
    assert!(r2.is_empty());
}

#[test]
fn unit_tab_branches_undefined_and_bookmark() {
    // BC5/BC6: type undefined (None) OR type === TYPE_BOOKMARK ->
    // the tab leg.
    let a = run(&[tab_child(None, "T", Some("https://e.com/x"))], 0);
    let b = run(&[tab_child(Some(TB), "T", Some("https://e.com/x"))], 0);
    assert_eq!(a.len(), 1);
    assert_eq!(b.len(), 1);
    assert!(matches!(&a[0], BookmarkItem::Tab { title, .. } if title == "T"));
}

#[test]
fn unit_type_other_skips() {
    // BC7: ANY other type value -> SKIP, no leg (no push).
    let out = run(&[tab_child(Some(99), "T", Some("https://e.com/x"))], 0);
    assert!(out.is_empty());
}

#[test]
fn unit_url_null_no_push() {
    // BC9: the normalize-null leg — a non-string url (host None)
    // AND the degenerate empty url (the parse throws -> None) BOTH
    // push NOTHING.
    let a = run(&[tab_child(Some(TB), "T", None)], 0);
    let b = run(&[tab_child(Some(TB), "T", Some(""))], 0);
    assert!(a.is_empty());
    assert!(b.is_empty());
}

#[test]
fn unit_title_empty_fallback() {
    // BC10: the title `|| ""` — undefined -> ""; "X" -> "X";
    // "" -> "" (the String-domain identity).
    let a = run(&[tab_child(Some(TB), "", Some("https://e.com/x"))], 0);
    let b = run(&[tab_child(Some(TB), "X", Some("https://e.com/x"))], 0);
    match (&a[0], &b[0]) {
        (BookmarkItem::Tab { title: ta, .. }, BookmarkItem::Tab { title: tb, .. }) => {
            assert_eq!(ta, "");
            assert_eq!(tb, "X");
        }
        _ => panic!("expected tab entries"),
    }
}

#[test]
fn unit_nested_recursion() {
    // The recursion: folder > folder > tab — the depth+1 chain;
    // the inner folders push ONLY when non-empty.
    let tree = [folder_child(
        "outer",
        vec![
            folder_child(
                "inner",
                vec![tab_child(Some(TB), "T", Some("https://e.com/x"))],
            ),
            folder_child("empty-inner", Vec::new()),
        ],
    )];
    let out = run(&tree, 0);
    assert_eq!(out.len(), 1);
    match &out[0] {
        BookmarkItem::Folder { title, items } => {
            assert_eq!(title, "outer");
            assert_eq!(items.len(), 1); // the empty inner dropped
            match &items[0] {
                BookmarkItem::Folder {
                    title: t2,
                    items: i2,
                } => {
                    assert_eq!(t2, "inner");
                    assert_eq!(i2.len(), 1);
                }
                _ => panic!("expected the inner folder"),
            }
        }
        _ => panic!("expected the outer folder"),
    }
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input combination matches the independent
    // reference — stable answers, no drift (the i%2/i%3/i%7 spread
    // covers the branches + the depth boundary).
    for i in 0..1000 {
        let depth = if i % 7 == 0 {
            32
        } else if i % 11 == 0 {
            33
        } else {
            0
        };
        let tree = vec![folder_child(
            "F",
            vec![
                if i % 2 == 0 {
                    tab_child(
                        if i % 3 == 0 { None } else { Some(TB) },
                        if i % 5 == 0 { "" } else { "T" },
                        Some("https://e.com/x"),
                    )
                } else {
                    tab_child(Some(99), "T", Some("https://e.com/x"))
                },
                folder_child("empty", Vec::new()),
            ],
        )];
        let expect = ref_bcm(&tree, depth);
        let actual = run(&tree, depth);
        assert_eq!(actual, expect, "case {i}");
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `convert` — the CLOSURE inside
// parseArcSidebar Q1970 — `src/zen/migration/ZenMigrationUtils.sys.
// mjs:330-364` (Q1972 — size 35): the recursive Arc-sidebar tree
// converter. Citation: ZenMigrationUtils.sys.mjs:330 — the queue
// row Q1972 (own line, exact, no range). Pins from probe
// b397_probe.js CV1-CV12 (Node v24 host-language reimplementation;
// NOT original-code runs). Import: the FULL module path (the
// migration family is module-path — the B397 mod.rs NOTE).
use rewritten_rust::zen::migration::utils::{convert, ConvertEntry, ConvertItem};
use std::cell::Cell;

// --- harness ---------------------------------------------------------------

/// The fake WHATWG parse seam (the normalize_url B395 contract:
/// (protocol, href) or None = the throw leg) — a scheme-before-`://`
/// extractor (the importable-scheme check inside normalize_url then
/// filters http:/https:/file:/ftp:).
fn parse_seam(s: &str) -> Option<(String, String)> {
    let idx = s.find("://")?;
    Some((format!("{}:", &s[..idx]), s.to_string()))
}

/// A TAB item (data.tab with the two sub-members).
fn tab_item(
    id: &str,
    title: &str,
    saved_url: Option<&str>,
    saved_title: Option<&str>,
) -> ConvertItem {
    ConvertItem {
        id: id.to_string(),
        title: title.to_string(),
        data_tab: true,
        data_tab_saved_url: saved_url.map(String::from),
        data_tab_saved_title: saved_title.map(String::from),
        data_list: false,
        data_split_view: false,
    }
}

/// A LIST item (data.list).
fn list_item(id: &str, title: &str) -> ConvertItem {
    ConvertItem {
        id: id.to_string(),
        title: title.to_string(),
        data_tab: false,
        data_tab_saved_url: None,
        data_tab_saved_title: None,
        data_list: true,
        data_split_view: false,
    }
}

/// A SPLITVIEW item (data.splitView).
fn split_item(id: &str, title: &str) -> ConvertItem {
    ConvertItem {
        id: id.to_string(),
        title: title.to_string(),
        data_tab: false,
        data_tab_saved_url: None,
        data_tab_saved_title: None,
        data_list: false,
        data_split_view: true,
    }
}

/// The childrenOf SEAM harness (decision B6 — the items-Map +
/// parentID-fallback traversal is host-side): the rows carry the
/// parentID OUTSIDE the ConvertItem (the port never reads it).
fn run(rows: &[(&str, ConvertItem)], parent_id: &str, depth: usize) -> Vec<ConvertEntry> {
    let owned: Vec<(String, ConvertItem)> = rows
        .iter()
        .map(|(p, i)| (p.to_string(), i.clone()))
        .collect();
    let children_of = |pid: &str| {
        owned
            .iter()
            .filter(|(p, _)| p == pid)
            .map(|(_, i)| i.clone())
            .collect::<Vec<ConvertItem>>()
    };
    convert(parent_id, depth, &children_of, &parse_seam)
}

/// The IN-TEST reference — an independent recursive model (the JS
/// branch order and guards re-written HERE).
fn ref_convert(rows: &[(String, ConvertItem)], parent_id: &str, depth: usize) -> Vec<ConvertEntry> {
    if depth > 32 {
        return Vec::new();
    }
    let mut result: Vec<ConvertEntry> = Vec::new();
    for (_, item) in rows.iter().filter(|(p, _)| p == parent_id) {
        if item.data_tab {
            let url = rewritten_rust::zen::migration::utils::normalize_url(
                item.data_tab_saved_url.as_deref(),
                parse_seam,
            )
            .filter(|u| !u.is_empty());
            if let Some(url) = url {
                let saved = item.data_tab_saved_title.clone().unwrap_or_default();
                let title = if item.title.is_empty() {
                    saved.clone()
                } else {
                    item.title.clone()
                };
                let renamed = !item.title.is_empty() && item.title != saved;
                result.push(ConvertEntry::Tab {
                    url,
                    title,
                    renamed,
                });
            }
        } else if item.data_list {
            let owned: Vec<(String, ConvertItem)> = rows.to_vec();
            let kids = ref_convert(&owned, &item.id, depth + 1);
            if !kids.is_empty() {
                result.push(ConvertEntry::Folder {
                    title: item.title.clone(),
                    items: kids,
                });
            }
        } else if item.data_split_view {
            let owned: Vec<(String, ConvertItem)> = rows.to_vec();
            result.extend(ref_convert(&owned, &item.id, depth + 1));
        }
    }
    result
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_depth_guard_before_seam() {
    // CV1: depth 33 > 32 — the EMPTY result; the childrenOf seam is
    // NEVER consulted (the guard fires BEFORE the loop).
    let calls = Cell::new(0);
    let owned: Vec<(String, ConvertItem)> = vec![(
        "root".to_string(),
        tab_item("a", "T", Some("https://e.com/x"), None),
    )];
    let children_of = |pid: &str| {
        calls.set(calls.get() + 1);
        owned
            .iter()
            .filter(|(p, _)| p == pid)
            .map(|(_, i)| i.clone())
            .collect::<Vec<ConvertItem>>()
    };
    let out = convert("root", 33, &children_of, &parse_seam);
    assert!(out.is_empty());
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_depth_32_processes() {
    // CV2: depth 32 — the guard is STRICT (> — 32 does NOT guard);
    // the tab item processes.
    let rows = [("root", tab_item("a", "T", Some("https://e.com/x"), None))];
    let out = run(&rows, "root", 32);
    assert_eq!(out.len(), 1);
    assert!(matches!(&out[0], ConvertEntry::Tab { renamed: true, .. }));
}

#[test]
fn unit_tab_entry_construction() {
    // CV3: the tab entry — url from normalizeUrl, title from the
    // chain (item.title "" -> savedTitle "S"), NO renamed key (the
    // falsy item.title short-circuits the guard).
    let rows = [(
        "root",
        tab_item("a", "", Some("https://e.com/x"), Some("S")),
    )];
    let out = run(&rows, "root", 0);
    assert_eq!(
        out[0],
        ConvertEntry::Tab {
            url: "https://e.com/x".to_string(),
            title: "S".to_string(),
            renamed: false
        }
    );
}

#[test]
fn unit_title_chain_three_cases() {
    // CV4: item.title truthy -> it; else savedTitle truthy -> it;
    // else "".
    let title_of = |entries: Vec<ConvertEntry>| -> String {
        match entries.into_iter().next() {
            Some(ConvertEntry::Tab { title, .. }) => title,
            _ => panic!("expected a tab entry"),
        }
    };
    let rows_x = [(
        "root",
        tab_item("a", "X", Some("https://e.com/x"), Some("S")),
    )];
    let rows_s = [(
        "root",
        tab_item("a", "", Some("https://e.com/x"), Some("S")),
    )];
    let rows_e = [("root", tab_item("a", "", Some("https://e.com/x"), Some("")))];
    let rows_n = [("root", tab_item("a", "", Some("https://e.com/x"), None))];
    assert_eq!(title_of(run(&rows_x, "root", 0)), "X");
    assert_eq!(title_of(run(&rows_s, "root", 0)), "S");
    assert_eq!(title_of(run(&rows_e, "root", 0)), "");
    assert_eq!(title_of(run(&rows_n, "root", 0)), "");
}

#[test]
fn unit_renamed_key_semantics() {
    // CV5: renamed = item.title truthy && item.title !== savedTitle
    // — the key appears ONLY as true; equal OR empty -> ABSENT
    // (the bool false); savedTitle None + truthy title -> TRUE.
    let rows = [
        (
            "root",
            tab_item("a", "X", Some("https://e.com/x"), Some("S")),
        ),
        (
            "root2",
            tab_item("b", "S", Some("https://e.com/x"), Some("S")),
        ),
        (
            "root3",
            tab_item("c", "", Some("https://e.com/x"), Some("S")),
        ),
        ("root4", tab_item("d", "X", Some("https://e.com/x"), None)),
    ];
    let renamed_of = |pid: &str| match run(&rows, pid, 0).into_iter().next() {
        Some(ConvertEntry::Tab { renamed, .. }) => renamed,
        _ => panic!("expected a tab entry"),
    };
    assert!(renamed_of("root"));
    assert!(!renamed_of("root2"));
    assert!(!renamed_of("root3"));
    assert!(renamed_of("root4"));
}

#[test]
fn unit_url_null_no_push() {
    // CV6: savedURL None (non-string host map) — normalize_url None
    // — NO entry (and the parse seam NEVER runs — the B395 P7b
    // count witness: the None input never reaches the seam).
    let rows = [("root", tab_item("a", "T", None, Some("S")))];
    let out = run(&rows, "root", 0);
    assert!(out.is_empty());
}

#[test]
fn unit_list_branch_length_guard() {
    // CV7: the list branch — a NON-EMPTY recursion pushes the
    // folder; an EMPTY recursion pushes NOTHING.
    let rows = [
        ("root", list_item("f", "F")),
        ("f", tab_item("a", "T", Some("https://e.com/x"), None)),
        ("root2", list_item("empty", "E")),
    ];
    let r1 = run(&rows, "root", 0);
    let r2 = run(&rows, "root2", 0);
    assert_eq!(r1.len(), 1);
    match &r1[0] {
        ConvertEntry::Folder { title, items } => {
            assert_eq!(title, "F");
            assert_eq!(items.len(), 1);
        }
        _ => panic!("expected a folder entry"),
    }
    assert!(r2.is_empty());
}

#[test]
fn unit_splitview_extend_no_guard() {
    // CV8: the splitView branch — the SPREAD-EXTEND WITHOUT a
    // length-guard: non-empty recursion -> entries INLINE; empty
    // recursion -> nothing (observationally equal to the list leg
    // on empty — the code differential RECORDED).
    let rows = [
        ("root", split_item("s", "S")),
        ("s", tab_item("a", "T", Some("https://e.com/x"), None)),
        ("root2", split_item("empty", "E")),
    ];
    let r1 = run(&rows, "root", 0);
    let r2 = run(&rows, "root2", 0);
    assert_eq!(r1.len(), 1);
    assert!(matches!(&r1[0], ConvertEntry::Tab { .. }));
    assert!(r2.is_empty());
}

#[test]
fn unit_branch_priority_tab_first() {
    // CV9: the else-if PRIORITY — data.tab + data.list BOTH -> the
    // tab leg ONLY (the list leg never runs).
    let both = ConvertItem {
        data_list: true,
        ..tab_item("a", "T", Some("https://e.com/x"), None)
    };
    let rows = [("root", both)];
    let out = run(&rows, "root", 0);
    assert_eq!(out.len(), 1);
    assert!(matches!(&out[0], ConvertEntry::Tab { .. }));
}

#[test]
fn unit_data_absent_skips() {
    // CV10: an absent data (host: all three flags false — the
    // `item.data ?? {}` fold) -> NO branch -> skip.
    let bare = ConvertItem {
        id: "a".to_string(),
        title: "T".to_string(),
        data_tab: false,
        data_tab_saved_url: None,
        data_tab_saved_title: None,
        data_list: false,
        data_split_view: false,
    };
    let rows = [("root", bare)];
    let out = run(&rows, "root", 0);
    assert!(out.is_empty());
}

#[test]
fn unit_recursion_depth_boundary() {
    // CV11: a list at 31 -> the children process at 32 (folder
    // pushed); a list at 32 -> the recursion at 33 -> the guard ->
    // empty folder -> NO push.
    let rows = [
        ("r31", list_item("f31", "F")),
        ("f31", tab_item("a31", "T", Some("https://e.com/x"), None)),
        ("r32", list_item("f32", "F")),
        ("f32", tab_item("a32", "T", Some("https://e.com/x"), None)),
    ];
    assert_eq!(run(&rows, "r31", 31).len(), 1);
    assert!(run(&rows, "r32", 32).is_empty());
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input combination matches the independent
    // reference — stable answers, no drift (the i%3/i%5 spread
    // covers the branches + the depth boundary).
    for i in 0..1000 {
        let depth = if i % 7 == 0 {
            32
        } else if i % 11 == 0 {
            33
        } else {
            0
        };
        let rows_owned: Vec<(String, ConvertItem)> = vec![
            ("root".to_string(), list_item("f", "F")),
            (
                "f".to_string(),
                if i % 2 == 0 {
                    tab_item(
                        "a",
                        if i % 3 == 0 { "T" } else { "" },
                        Some("https://e.com/x"),
                        Some("S"),
                    )
                } else {
                    split_item("a2", "T2")
                },
            ),
            (
                "f".to_string(),
                tab_item("b", "B", Some("https://e.com/x"), None),
            ),
        ];
        let expect = ref_convert(&rows_owned, "root", depth);
        let actual = run(
            &rows_owned
                .iter()
                .map(|(p, it)| (p.as_str(), it.clone()))
                .collect::<Vec<_>>(),
            "root",
            depth,
        );
        assert_eq!(actual, expect, "case {i}");
    }
}

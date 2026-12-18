// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#writeToDisk()` —
// `src/zen/boosts/ZenBoostsManager.sys.mjs:614` (Q0557 — size 21,
// SYNC): the two-level disk writer — the clone/delete/writeCSS
// per-entry chain + the unconditional file-data/saveSoon tail.
// Pins from probe b265_probe.js W1–W7 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::boosts::{write_to_disk, WriteToDiskBoostEntry, WriteToDiskDomain};
use std::cell::RefCell;

fn entry(css: Option<&str>) -> WriteToDiskDomain {
    WriteToDiskDomain {
        active_boost_id: None,
        boost_entries: vec![(
            "b1".to_string(),
            WriteToDiskBoostEntry {
                custom_css: css.map(|s| s.to_string()),
            },
        )],
    }
}

fn run(
    map: &[(String, WriteToDiskDomain)],
    log: &RefCell<Vec<String>>,
    disk: &RefCell<Vec<(String, WriteToDiskDomain)>>,
) {
    write_to_disk(
        map,
        |e| WriteToDiskBoostEntry {
            custom_css: e.custom_css.clone(),
        },
        |id, css| {
            log.borrow_mut()
                .push(format!("writeCSS:{id}:{}", css.unwrap_or("null")));
        },
        |obj| {
            log.borrow_mut().push(format!("fileData:{}", obj.len()));
            disk.borrow_mut().extend(obj);
        },
        || log.borrow_mut().push("saveSoon".to_string()),
    );
}

#[test]
fn unit_full_chain_two_boosts() {
    // W1: one domain, two boosts — the per-entry chain (clone →
    // delete → writeCSS with the ORIGINAL) ×2, then the disk
    // object + the unconditional tail.
    let log = RefCell::new(Vec::<String>::new());
    let disk = RefCell::new(Vec::<(String, WriteToDiskDomain)>::new());
    let map = vec![(
        "d1".to_string(),
        WriteToDiskDomain {
            active_boost_id: None,
            boost_entries: vec![
                (
                    "b1".to_string(),
                    WriteToDiskBoostEntry {
                        custom_css: Some("c1".to_string()),
                    },
                ),
                ("b2".to_string(), WriteToDiskBoostEntry { custom_css: None }),
            ],
        },
    )];
    run(&map, &log, &disk);
    assert_eq!(
        *log.borrow(),
        vec![
            "writeCSS:b1:c1".to_string(),
            "writeCSS:b2:null".to_string(),
            "fileData:1".to_string(),
            "saveSoon".to_string(),
        ]
    );
    // the disk object: one domain, two entries — BOTH css-free.
    let d = disk.borrow();
    assert_eq!(d.len(), 1);
    assert_eq!(d[0].0, "d1");
    assert_eq!(d[0].1.boost_entries.len(), 2);
    assert!(d[0]
        .1
        .boost_entries
        .iter()
        .all(|(_, e)| e.custom_css.is_none()));
}

#[test]
fn unit_clone_delete_witness() {
    // W2: the delete leg — the DISK copy loses the member (the
    // carrier's custom_css = None) even though the original had
    // Some("c1").
    let log = RefCell::new(Vec::<String>::new());
    let disk = RefCell::new(Vec::<(String, WriteToDiskDomain)>::new());
    run(&[("d1".to_string(), entry(Some("c1")))], &log, &disk);
    let d = disk.borrow();
    assert!(d[0].1.boost_entries[0].1.custom_css.is_none());
    // the ORIGINAL css flowed to the writeCSS leg:
    assert_eq!(log.borrow()[0], "writeCSS:b1:c1");
}

#[test]
fn unit_active_boost_id_identity() {
    // W3: the `?? null` nullish is the IDENTITY mapping — None
    // stays None; Some("b9") stays Some("b9").
    let log = RefCell::new(Vec::<String>::new());
    let disk = RefCell::new(Vec::<(String, WriteToDiskDomain)>::new());
    run(&[("d1".to_string(), entry(None))], &log, &disk);
    assert!(disk.borrow()[0].1.active_boost_id.is_none());
    let log2 = RefCell::new(Vec::<String>::new());
    let disk2 = RefCell::new(Vec::<(String, WriteToDiskDomain)>::new());
    let mut e = entry(None);
    e.active_boost_id = Some("b9".to_string());
    run(&[("d1".to_string(), e)], &log2, &disk2);
    assert_eq!(disk2.borrow()[0].1.active_boost_id, Some("b9".to_string()));
}

#[test]
fn unit_insertion_order() {
    // W4: the Vec-of-pairs carrier preserves the Map insertion
    // order — domains AND boost entries (the DomainBoostsEntry
    // precedent).
    let log = RefCell::new(Vec::<String>::new());
    let disk = RefCell::new(Vec::<(String, WriteToDiskDomain)>::new());
    let map = vec![
        (
            "z".to_string(),
            WriteToDiskDomain {
                active_boost_id: None,
                boost_entries: vec![
                    ("b2".to_string(), WriteToDiskBoostEntry { custom_css: None }),
                    ("b1".to_string(), WriteToDiskBoostEntry { custom_css: None }),
                ],
            },
        ),
        ("a".to_string(), entry(None)),
    ];
    run(&map, &log, &disk);
    let d = disk.borrow();
    assert_eq!(d[0].0, "z");
    assert_eq!(d[1].0, "a");
    assert_eq!(d[0].1.boost_entries[0].0, "b2");
    assert_eq!(d[0].1.boost_entries[1].0, "b1");
    assert_eq!(
        log.borrow()[0],
        "writeCSS:b2:null",
        "the writeCSS legs follow the entry order"
    );
}

#[test]
fn behavioral_empty_map_unconditional_tail() {
    // W5: the empty map — NO per-entry legs, but the file-data
    // write (an EMPTY object) + saveSoon STILL fire (the
    // unconditional tail — probe W5).
    let log = RefCell::new(Vec::<String>::new());
    let disk = RefCell::new(Vec::<(String, WriteToDiskDomain)>::new());
    run(&[], &log, &disk);
    assert_eq!(
        *log.borrow(),
        vec!["fileData:0".to_string(), "saveSoon".to_string()]
    );
    assert!(disk.borrow().is_empty());
}

#[test]
fn unit_write_css_receives_original() {
    // W6: the writeCSS leg receives the ORIGINAL css — NOT the
    // deleted clone's (the witness: the clone is a separate
    // object; the original survives the delete).
    let log = RefCell::new(Vec::<String>::new());
    let disk = RefCell::new(Vec::<(String, WriteToDiskDomain)>::new());
    run(&[("d1".to_string(), entry(Some("keep-me")))], &log, &disk);
    assert_eq!(log.borrow()[0], "writeCSS:b1:keep-me");
}

#[test]
fn purity_1000_map_matrix() {
    // W7: the map matrix ×1000 against the INDEPENDENT reference
    // (the per-entry chain + the tail spelled out).
    for i in 0..1000usize {
        let with_css = i % 2 == 0;
        let map = if with_css {
            vec![("d1".to_string(), entry(Some("c")))]
        } else {
            vec![(
                "d1".to_string(),
                WriteToDiskDomain {
                    active_boost_id: Some("b9".to_string()),
                    boost_entries: vec![],
                },
            )]
        };
        let log = RefCell::new(Vec::<String>::new());
        let disk = RefCell::new(Vec::<(String, WriteToDiskDomain)>::new());
        run(&map, &log, &disk);
        // Independent reference:
        let mut want_log: Vec<String> = Vec::new();
        if with_css {
            want_log.push("writeCSS:b1:c".to_string());
        }
        want_log.push("fileData:1".to_string());
        want_log.push("saveSoon".to_string());
        assert_eq!(*log.borrow(), want_log, "log case {i}");
        let d = disk.borrow();
        assert_eq!(d.len(), 1, "disk case {i}");
        assert_eq!(d[0].1.active_boost_id.is_some(), !with_css, "id case {i}");
        assert_eq!(
            d[0].1.boost_entries.len(),
            if with_css { 1 } else { 0 },
            "entries case {i}"
        );
        if with_css {
            assert!(
                d[0].1.boost_entries[0].1.custom_css.is_none(),
                "delete case {i}"
            );
        }
    }
}

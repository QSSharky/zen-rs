// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Canonical path — flat re-export (B264: unique repo-wide, the B328
// precedent). Citations: `ZenSessionManager.sys.mjs:138-156` (Q2062
// getBackupRecoveryOrder). Goldens: probe b264_probe.js (23/23).
use rewritten_rust::zen::sessionstore::{get_backup_recovery_order, BackupFolderReadError};
use std::cell::RefCell;
use std::rc::Rc;

fn join(a: &str, b: &str) -> String {
    format!("{}/{}", a, b)
}

#[test]
fn base_files_exact_order() {
    // :139-142 — the two base files FIRST, fixed order (clean.jsonlz4,
    // recovery.baklz4); probe `backup:base-order`.
    let r = get_backup_recovery_order("B", join, |_| Ok(vec![]));
    assert_eq!(
        r,
        vec![
            "B/clean.jsonlz4".to_string(),
            "B/recovery.baklz4".to_string()
        ]
    );
}

#[test]
fn prefix_filter_full_paths() {
    // :143/:147 — the prefix is join(folder, "zen-sessions-") = a FULL
    // path, and IOUtils.getChildren answers FULL paths — the comparison
    // is full-vs-full (probe discovery); probe `backup:prefix-filter`.
    let children = vec![
        "B/zen-sessions-1.jsonlz4".to_string(),
        "B/other.jsonlz4".to_string(),
        "B/zen-sessions-2.jsonlz4".to_string(),
    ];
    let r = get_backup_recovery_order("B", join, move |_| Ok(children.clone()));
    assert_eq!(
        r,
        vec![
            "B/clean.jsonlz4".to_string(),
            "B/recovery.baklz4".to_string(),
            "B/zen-sessions-2.jsonlz4".to_string(),
            "B/zen-sessions-1.jsonlz4".to_string(),
        ]
    );
}

#[test]
fn matched_reverse_lexicographic() {
    // :148-149 — filter().sort().reverse(): ascending then IN PLACE
    // reverse = descending among the matches; probe `backup:reverse-lex`.
    let children = vec![
        "B/zen-sessions-a".to_string(),
        "B/zen-sessions-c".to_string(),
        "B/zen-sessions-b".to_string(),
    ];
    let r = get_backup_recovery_order("B", join, move |_| Ok(children.clone()));
    assert_eq!(
        r,
        vec![
            "B/clean.jsonlz4".to_string(),
            "B/recovery.baklz4".to_string(),
            "B/zen-sessions-c".to_string(),
            "B/zen-sessions-b".to_string(),
            "B/zen-sessions-a".to_string(),
        ]
    );
}

#[test]
fn matched_after_base() {
    // :150 — push(...files) APPENDS: matches come after the base two;
    // probe `backup:matched-after-base`.
    let r = get_backup_recovery_order("B", join, |_| Ok(vec!["B/zen-sessions-z".to_string()]));
    assert_eq!(r.len(), 3);
    assert_eq!(r[2], "B/zen-sessions-z");
}

#[test]
fn error_leg_base_only() {
    // :151-153 — the catch SWALLOWS any throw (the comment "ignore errors
    // reading backup folder"): base list only, no panic; probe
    // `backup:error-swallows`.
    let r = get_backup_recovery_order("B", join, |_| Err(BackupFolderReadError));
    assert_eq!(
        r,
        vec![
            "B/clean.jsonlz4".to_string(),
            "B/recovery.baklz4".to_string()
        ]
    );
}

#[test]
fn empty_children_not_error() {
    // :145 — an EMPTY children array is NOT the error leg: Ok(vec![])
    // answers the base list (the two legs differ); probe
    // `backup:base-order` (Ok-empty shape).
    let r = get_backup_recovery_order("B", join, |_| Ok(vec![]));
    assert_eq!(r.len(), 2);
}

#[test]
fn join_calls_verbatim() {
    // :140-143 — three join calls, VERBATIM literals: "clean.jsonlz4"
    // (:140), "recovery.baklz4" (:141), "zen-sessions-" (:143 — DASH,
    // distinct from FILE_NAME "zen-sessions.jsonlz4" :49 with the DOT);
    // probe `backup:join-calls`.
    let calls = Rc::new(RefCell::new(Vec::<(String, String)>::new()));
    let recorder = Rc::clone(&calls);
    let join_rec = move |a: &str, b: &str| {
        recorder.borrow_mut().push((a.to_string(), b.to_string()));
        format!("{}/{}", a, b)
    };
    get_backup_recovery_order("B", join_rec, |_| Ok(vec![]));
    assert_eq!(
        *calls.borrow(),
        vec![
            ("B".to_string(), "clean.jsonlz4".to_string()),
            ("B".to_string(), "recovery.baklz4".to_string()),
            ("B".to_string(), "zen-sessions-".to_string()),
        ]
    );
}

#[test]
fn dot_file_not_dash_prefix() {
    // :143/:147 — "B/zen-sessions.jsonlz4" does NOT match the prefix
    // "B/zen-sessions-" (the 12th char "." vs "-"); probe
    // `backup:dot-not-dash`.
    let r = get_backup_recovery_order("B", join, |_| {
        Ok(vec!["B/zen-sessions.jsonlz4".to_string()])
    });
    assert_eq!(
        r,
        vec![
            "B/clean.jsonlz4".to_string(),
            "B/recovery.baklz4".to_string()
        ]
    );
}

#[test]
fn children_receives_folder() {
    // :145 — IOUtils.getChildren(this.#backupFolderPath): the seam
    // receives the backup-folder argument; probe `backup:children-arg`.
    let seen = Rc::new(RefCell::new(String::new()));
    let marker = Rc::clone(&seen);
    let r = get_backup_recovery_order("FOLDER", join, move |f| {
        *marker.borrow_mut() = f.to_string();
        Ok(vec![])
    });
    assert_eq!(*seen.borrow(), "FOLDER");
    assert_eq!(r.len(), 2);
}

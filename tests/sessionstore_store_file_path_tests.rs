// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::sessionstore::{backup_folder_path, store_file_path};

/// Run the unit with a recording `PathUtils.join` seam; returns the
/// received pair (profile dir, file name) and the call count.
fn run(profile_dir: &str) -> ((String, String), u64) {
    let mut seen: Option<(String, String)> = None;
    let mut fired: u64 = 0;
    let result = store_file_path(profile_dir, |dir, filename| {
        seen = Some((dir.to_string(), filename.to_string()));
        fired += 1;
        format!("{dir}/{filename}")
    });
    let _ = result;
    (seen.unwrap_or_default(), fired)
}

#[test]
fn unit_joins_profile_dir_with_file_name() {
    // Observed contract (`ZenSessionManager.sys.mjs:130-132`): the
    // injected `PathUtils.join` receives the profile directory first
    // and the constant `FILE_NAME` ("zen-sessions.jsonlz4", `:49`)
    // second, exactly once.
    let ((dir, filename), fired) = run("/profile");
    assert_eq!(dir, "/profile");
    assert_eq!(filename, "zen-sessions.jsonlz4");
    assert_eq!(fired, 1);
}

#[test]
fn file_name_pinned_exactly() {
    // The pinned file name, witnessed two ways: direct comparison and
    // char-count/extension witnesses (distinct from string equality).
    // The ".jsonlz4" extension distinguishes it from the backup-folder
    // literal (family pin below).
    assert_eq!("zen-sessions.jsonlz4".chars().count(), 20);
    assert!("zen-sessions.jsonlz4".ends_with(".jsonlz4"));
    let ((_, filename), _) = run("any");
    assert_eq!(filename, "zen-sessions.jsonlz4");
}

#[test]
fn edge_empty_profile_dir_adds_nothing() {
    // The unit injects no separator of its own: an empty profile dir
    // goes to the seam as the empty string; whatever `PathUtils.join`
    // makes of it is host-side (recorded).
    let ((dir, filename), fired) = run("");
    assert_eq!(dir, "");
    assert_eq!(filename, "zen-sessions.jsonlz4");
    assert_eq!(fired, 1);
}

#[test]
fn argument_order_dir_first_filename_second() {
    // Distinct dir values: the seam must see each one in the first
    // slot and the pinned file name in the second — no swap, no
    // caching.
    let ((left_dir, left_file), _) = run("/left");
    let ((right_dir, right_file), _) = run("/right");
    assert_eq!(left_dir, "/left");
    assert_eq!(right_dir, "/right");
    assert_eq!(left_file, "zen-sessions.jsonlz4");
    assert_eq!(right_file, "zen-sessions.jsonlz4");
}

#[test]
fn behavioral_result_is_the_seam_output() {
    // Independent witness (distinct code path): the unit's return value
    // is exactly the seam's output — here a composed `dir/filename`
    // string, not the components themselves.
    let result = store_file_path("/profile", |dir, filename| format!("{dir}/{filename}"));
    assert_eq!(result, "/profile/zen-sessions.jsonlz4");
}

#[test]
fn family_pin_backup_folder_literal_distinct() {
    // Family pin (same carrier): the store-file literal differs from
    // the backup-folder literal, and both are two-component joins.
    // The shared "zen-sessions-" prefix (13 chars) is pinned too; the
    // store file carries the ".jsonlz4" extension, the backup folder
    // carries none.
    let store = store_file_path("/p", |a: &str, b: &str| format!("{a}/{b}"));
    let backup = backup_folder_path("/p", |a: &str, b: &str| format!("{a}/{b}"));
    assert_eq!(store, "/p/zen-sessions.jsonlz4");
    assert_eq!(backup, "/p/zen-sessions-backup");
    assert_eq!("zen-sessions.jsonlz4".len(), 20);
    assert_eq!("zen-sessions-backup".len(), 19);
    assert_eq!("zen-sessions-".len(), 13);
    assert!(store.ends_with(".jsonlz4"));
    assert!(!backup.contains('.'));
}

#[test]
fn adversarial_profile_dirs_no_panic_passthrough() {
    // Security: adversarial dir values pass through to the seam
    // unchanged — NUL byte, traversal segments, slash runs, unicode,
    // very long string — and the unit performs no interpretation, no
    // I/O, no panic.
    let long = "x".repeat(10_000);
    let cases: [&str; 7] = ["a\0b", "..", "/", "//", "", "профиль", long.as_str()];
    for case in cases {
        let ((dir, _), fired) = run(case);
        assert_eq!(dir, case);
        assert_eq!(fired, 1);
    }
}

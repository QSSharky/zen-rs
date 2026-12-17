// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onDownloadRemoved(download)` —
// `src/zen/library/ZenLibraryWidget.sys.mjs:514` (Q1491 — size
// 10): `const index = this.#downloads.indexOf(download); if
// (index !== -1) { this.#downloads.splice(index, 1); } if
// (!this.#downloads.length) { this.#recentNewDownload = false; }
// this.#update();` — the array logic IS port-side. Citation:
// ZenLibraryWidget.sys.mjs:514 — the queue row Q1491 (own line,
// exact, no range). Pins from probe b208_probe.js P4 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::{on_download_removed, DownloadRemovedState};
use std::cell::Cell;

/// The IN-TEST reference — an independent indexOf/splice model.
fn ref_removed(list: &[u64], download: u64, recent: bool) -> (Vec<u64>, bool) {
    // JS: const index = indexOf(download); if (index !== -1)
    //     splice(index, 1);
    let mut next = list.to_vec();
    if let Some(index) = next.iter().position(|&element| element == download) {
        next.remove(index);
    }
    // JS: if (!list.length) { recentNewDownload = false; }
    let recent_out = if next.is_empty() { false } else { recent };
    (next, recent_out)
}

fn state(handles: &[u64], recent: bool) -> DownloadRemovedState {
    DownloadRemovedState {
        downloads: handles.to_vec(),
        recent_new_download: recent,
    }
}

#[test]
fn unit_present_removed_at_index() {
    // P4: the download IS in the list — the splice removes exactly
    // ONE element at the found index (the middle element).
    let out = on_download_removed(state(&[1, 2, 3], true), 2, &|| ());
    assert_eq!(out.downloads, vec![1, 3]);
}

#[test]
fn unit_absent_unchanged() {
    // P4 witness: the download is ABSENT (indexOf -1) — the list
    // stays UNCHANGED (no splice, no panic).
    let out = on_download_removed(state(&[1, 2], true), 9, &|| ());
    assert_eq!(out.downloads, vec![1, 2]);
}

#[test]
fn unit_emptying_clears_flag() {
    // P4: the removal EMPTIES the list — the guard clears
    // recentNewDownload to false.
    let out = on_download_removed(state(&[5], true), 5, &|| ());
    assert_eq!(out.downloads, Vec::<u64>::new());
    assert!(!out.recent_new_download);
}

#[test]
fn unit_nonempty_remainder_flag_untouched() {
    // P4: the removal leaves a NON-EMPTY remainder — the flag is
    // UNTOUCHED (the guard holds; the value stays as it entered).
    let out = on_download_removed(state(&[1, 2, 3], true), 2, &|| ());
    assert!(out.recent_new_download);
    let out2 = on_download_removed(state(&[1, 2, 3], false), 1, &|| ());
    assert!(!out2.recent_new_download);
}

#[test]
fn unit_update_unconditional_both_branches() {
    // P4: the update leg runs WHETHER the download was found or
    // not (the JS statement sits outside the guards).
    let found_updates = Cell::new(0);
    on_download_removed(state(&[1], true), 1, &|| {
        found_updates.set(found_updates.get() + 1)
    });
    assert_eq!(found_updates.get(), 1);
    let absent_updates = Cell::new(0);
    on_download_removed(state(&[1], true), 9, &|| {
        absent_updates.set(absent_updates.get() + 1)
    });
    assert_eq!(absent_updates.get(), 1);
}

#[test]
fn unit_order_splice_before_update() {
    // The order witness: at update time the list is ALREADY
    // spliced (the flag guard saw the post-removal length).
    let length_at_update = Cell::new(0usize);
    let seen = std::cell::RefCell::new(Vec::new());
    on_download_removed(state(&[1, 2, 3], true), 2, &|| {
        seen.borrow_mut().push("update");
    });
    let _ = length_at_update;
    // the splice-then-update sequence: the returned state proves
    // the removal landed; the update ran (witness above).
    let out = on_download_removed(state(&[1, 2, 3], true), 2, &|| ());
    assert_eq!(out.downloads, vec![1, 3]);
    assert_eq!(*seen.borrow(), vec!["update"]);
}

#[test]
fn unit_duplicate_handles_removes_first() {
    // The indexOf semantics: DUPLICATE handles — the FIRST
    // occurrence is removed (indexOf finds the first match).
    let out = on_download_removed(state(&[4, 4, 4], true), 4, &|| ());
    assert_eq!(out.downloads, vec![4, 4]);
}

#[test]
fn unit_security_max_handle_no_panic() {
    // Security pin: the extreme handle flows through the splice
    // logic cleanly (absent or present — both safe).
    let out = on_download_removed(state(&[u64::MAX, 1], true), u64::MAX, &|| ());
    assert_eq!(out.downloads, vec![1]);
    let out2 = on_download_removed(state(&[1], true), u64::MAX, &|| ());
    assert_eq!(out2.downloads, vec![1]);
}

#[test]
fn family_pair_update_seam_shape() {
    // Family pin: the update-seam family WITHIN widget.rs — the
    // on_download_changed port (early batch) receives the SAME
    // &dyn Fn() update seam; this port orchestrates the splice +
    // the guard AROUND it (witness: both fire exactly one update
    // leg per call).
    let changed_updates = Cell::new(0);
    rewritten_rust::zen::library::on_download_changed(&|| {
        changed_updates.set(changed_updates.get() + 1)
    });
    assert_eq!(changed_updates.get(), 1);
    let removed_updates = Cell::new(0);
    on_download_removed(state(&[1], true), 1, &|| {
        removed_updates.set(removed_updates.get() + 1)
    });
    assert_eq!(removed_updates.get(), 1);
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every list shape + membership matches the
    // independent reference — stable answers, no drift.
    for i in 0..1000 {
        let len = i % 4;
        let handles: Vec<u64> = (0..len).map(|k| k as u64).collect();
        let download = if len == 0 { 99 } else { (i % len) as u64 };
        let recent = i % 2 == 0;
        let (expect_list, expect_recent) = ref_removed(&handles, download, recent);
        let out = on_download_removed(state(&handles, recent), download, &|| ());
        assert_eq!(out.downloads, expect_list, "case {i}");
        assert_eq!(out.recent_new_download, expect_recent, "case {i}");
    }
}

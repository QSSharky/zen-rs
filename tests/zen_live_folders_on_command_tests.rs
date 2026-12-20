// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]
//! B401 tests — `on_command` (Q1844, ZenLiveFoldersManager-триаж).
//! JS ground truth: probe b401_probe.js 43/43 (OC1–OC9).
//! Flat-путь (имя уникально repo-wide).

use std::cell::RefCell;

use rewritten_rust::zen::live_folders::on_command;

fn call(target_id: &str, l10n_id: Option<&str>) -> RefCell<Vec<String>> {
    let log = RefCell::new(Vec::new());
    {
        let log_ref = &log;
        on_command(target_id, l10n_id, move |t| {
            log_ref.borrow_mut().push(t.to_string());
        });
    }
    log
}

#[test]
fn oc1_pull_requests_maps_to_github_pull_requests() {
    // JS :141-143 — VERBATIM-литералы обеих сторон.
    let log = call(
        "cmd_zenNewLiveFolder",
        Some("zen-live-folder-github-pull-requests"),
    );
    assert_eq!(log.borrow().as_slice(), ["github:pull-requests"]);
}

#[test]
fn oc2_issues_maps_to_github_issues() {
    // JS :145-147.
    let log = call(
        "cmd_zenNewLiveFolder",
        Some("zen-live-folder-github-issues"),
    );
    assert_eq!(log.borrow().as_slice(), ["github:issues"]);
}

#[test]
fn oc3_rss_maps_to_rss() {
    // JS :149-151.
    let log = call("cmd_zenNewLiveFolder", Some("zen-live-folder-type-rss"));
    assert_eq!(log.borrow().as_slice(), ["rss"]);
}

#[test]
fn oc4_null_l10n_id_is_silently_ignored() {
    // JS :140 — getAttribute null → None → switch(null) без case
    // (OC4): createFolder ×0.
    let log = call("cmd_zenNewLiveFolder", None);
    assert!(log.borrow().is_empty());
}

#[test]
fn oc5_unknown_l10n_id_is_silently_ignored() {
    // NO DEFAULT (внутренний switch) — неизвестный l10n-id (OC5).
    let log = call("cmd_zenNewLiveFolder", Some("zen-live-folder-other"));
    assert!(log.borrow().is_empty());
}

#[test]
fn oc6_empty_l10n_id_is_silently_ignored() {
    // Пустая строка — ни один case не матчит (OC6).
    let log = call("cmd_zenNewLiveFolder", Some(""));
    assert!(log.borrow().is_empty());
}

#[test]
fn oc7_other_target_id_is_silently_ignored() {
    // NO DEFAULT (внешний switch) — другой target.id (OC7).
    let log = call("cmd_other", Some("zen-live-folder-github-issues"));
    assert!(log.borrow().is_empty());
}

#[test]
fn oc8_empty_target_id_is_silently_ignored() {
    // Пустой target.id (OC8).
    let log = call("", Some("zen-live-folder-type-rss"));
    assert!(log.borrow().is_empty());
}

#[test]
fn oc9_verbatim_trio_in_order_exactly_once_each() {
    // OC9: три вызова — VERBATIM-тройка в порядке, по разу.
    let log = RefCell::new(Vec::new());
    {
        let log_ref = &log;
        for (target, l10n) in [
            (
                "cmd_zenNewLiveFolder",
                Some("zen-live-folder-github-pull-requests"),
            ),
            (
                "cmd_zenNewLiveFolder",
                Some("zen-live-folder-github-issues"),
            ),
            ("cmd_zenNewLiveFolder", Some("zen-live-folder-type-rss")),
        ] {
            on_command(target, l10n, move |t| {
                log_ref.borrow_mut().push(t.to_string());
            });
        }
    }
    assert_eq!(
        log.borrow().as_slice(),
        ["github:pull-requests", "github:issues", "rss"]
    );
}

#[test]
fn oc10_single_call_fires_create_folder_once() {
    // Ровно один вызов шва на один совпавший case.
    let log = call("cmd_zenNewLiveFolder", Some("zen-live-folder-type-rss"));
    assert_eq!(log.borrow().len(), 1);
}

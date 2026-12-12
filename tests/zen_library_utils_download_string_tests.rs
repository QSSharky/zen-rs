// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;

use rewritten_rust::zen::library::{download_string, DownloadStringArgs};

/// Fake l10n target: builds the label from the pair it received.
fn format_label(id: &str, args: Option<DownloadStringArgs>) -> String {
    match args {
        None => format!("l10n:{id}"),
        Some(DownloadStringArgs(tag)) => format!("l10n:{id}:{tag}"),
    }
}

#[test]
fn unit_download_string_delegates() {
    // The pure delegation (`:209-211`): the observed call site with one
    // id and no args (`ZenLibraryDownloadsSection.mjs:368`).
    assert_eq!(
        download_string(&format_label, "downloads-file-deleted", None),
        "l10n:downloads-file-deleted"
    );
}

#[test]
fn unit_download_string_passes_args() {
    // The args ride through untouched: the sole observed args site is
    // `joinDownloadStatus` (`:223`, the `{ start, end }` shape — the
    // handle stays opaque, its construction a separate position).
    let seen: Cell<Option<(String, Option<DownloadStringArgs>)>> = Cell::new(None);
    download_string(
        &|id, args| {
            seen.set(Some((id.to_string(), args)));
            String::from("label")
        },
        "downloads-status-separator",
        Some(DownloadStringArgs(7)),
    );
    assert_eq!(
        seen.replace(None),
        Some((
            String::from("downloads-status-separator"),
            Some(DownloadStringArgs(7))
        ))
    );
}

#[test]
fn edge_download_string_empty_id() {
    // The empty id passes through as data — no interpretation, no
    // defaulting at this position.
    assert_eq!(download_string(&format_label, "", None), "l10n:");
}

#[test]
fn edge_download_string_args_omitted() {
    // The majority of observed call sites omit args (`:192-198`,
    // `ZenLibraryDownloadsSection.mjs:368-383`) — the target sees
    // `None`, not an empty object.
    let seen: Cell<Option<(String, Option<DownloadStringArgs>)>> = Cell::new(None);
    download_string(
        &|id, args| {
            seen.set(Some((id.to_string(), args)));
            String::from("label")
        },
        "downloads-file-deleted",
        None,
    );
    assert_eq!(
        seen.replace(None),
        Some((String::from("downloads-file-deleted"), None))
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The reference mechanism: a recording closure reconstructs the
    // expected label from the pair it saw; the delegation must preserve
    // both the output and the pair.
    let seen: Cell<Option<(String, Option<DownloadStringArgs>)>> = Cell::new(None);
    for id in [
        "",
        "downloads-status-separator",
        "downloads-blocked-malware",
    ] {
        for args in [
            None,
            Some(DownloadStringArgs(0)),
            Some(DownloadStringArgs(u64::MAX)),
        ] {
            seen.set(None);
            let out = download_string(
                &|got_id, got_args| {
                    seen.set(Some((got_id.to_string(), got_args)));
                    format_label(got_id, got_args)
                },
                id,
                args,
            );
            assert_eq!(out, format_label(id, args));
            assert_eq!(seen.replace(None), Some((id.to_string(), args)));
        }
    }
}

#[test]
fn security_inert_payloads_have_no_surface() {
    // Inert payloads labeled: `<script>alert(1)</script>`, `javascript:`,
    // `; rm -rf /` — ids are plain data through the delegation, never
    // interpreted; the target's formatting is host-side. No DOM, no FFI,
    // no command execution, no panic.
    for id in [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
    ] {
        let out = download_string(&|passed, _| String::from(passed), id, None);
        assert_eq!(out, id);
    }
}

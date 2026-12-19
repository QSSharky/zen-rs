// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#fileName()` — the leading-`#`
// private convention DROPPED (B171) —
// `src/zen/library/ZenLibraryWidget.sys.mjs:570-574` (Q1496 — size
// 5): the download-row display name — WIDGET-SIDE BYTE-IDENTICAL
// TWIN of the section-side Q1545 port (sections/downloads.rs:489 —
// its doc promises this twin; decision 2026-12-20 A2). Citation:
// ZenLibraryWidget.sys.mjs:570 — the queue row Q1496 (own line,
// exact, no range). Pins from probe b396_probe.js FN1-FN8 (Node v24
// host-language reimplementation; NOT original-code runs).
// Import: the FULL module path (the B179 precedent — the canonical
// name collides with the section-side port; the parent level does
// NOT re-export either twin).
use rewritten_rust::zen::library::sections::downloads::{
    file_name as section_file_name, DownloadNameRow, DownloadSourceState, DownloadTargetPath,
};
use rewritten_rust::zen::library::widget::file_name;
use std::cell::Cell;

/// The IN-TEST reference — an independent ternary model (the JS
/// truthiness rule is written HERE: non-empty → truthy).
fn ref_name(path: &str, url: &str, seam_calls: &Cell<usize>) -> String {
    if !path.is_empty() {
        seam_calls.set(seam_calls.get() + 1);
        format!("F:{path}")
    } else {
        url.to_string()
    }
}

fn widget_call(path: &str, url: &str) -> (String, usize) {
    let calls = Cell::new(0);
    let out = file_name(
        |p| {
            calls.set(calls.get() + 1);
            format!("F:{p}")
        },
        path,
        url,
    );
    (out, calls.get())
}

// --- >= 7 tests --------------------------------------------------------------

#[test]
fn unit_path_branch_verbatim() {
    // FN1: a non-empty path takes the FFI branch — the seam receives
    // the path VERBATIM and its answer passes through.
    let (out, calls) = widget_call("/home/x/Downloads/report.pdf", "https://e.com/r.pdf");
    assert_eq!(out, "F:/home/x/Downloads/report.pdf");
    assert_eq!(calls, 1);
}

#[test]
fn unit_empty_path_falls_to_url() {
    // FN2/FN3: the EMPTY path is FALSY (the host maps null/undefined
    // onto the EMPTY &str — both falsy, the Q1497 widget precedent)
    // — the source.url member VERBATIM, the seam NEVER called.
    let (out, calls) = widget_call("", "https://e.com/page");
    assert_eq!(out, "https://e.com/page");
    assert_eq!(calls, 0);
}

#[test]
fn unit_space_path_truthy() {
    // FN4: the whitespace path " " is TRUTHY (JS: non-empty) — the
    // seam runs and receives " " VERBATIM.
    let (out, calls) = widget_call(" ", "https://e.com");
    assert_eq!(out, "F: ");
    assert_eq!(calls, 1);
}

#[test]
fn unit_path_verbatim_exotic() {
    // FN5: the path reaches the seam WITHOUT normalization, trimming
    // or case change (spaces, ampersands, backslashes included).
    let seen = std::cell::RefCell::new(String::new());
    let exotic = " /tmp/A b&C?d=e#f\\g.txt ";
    file_name(
        |p| {
            *seen.borrow_mut() = p.to_string();
            "R".to_string()
        },
        exotic,
        "u",
    );
    assert_eq!(*seen.borrow(), exotic);
}

#[test]
fn unit_both_empty_returns_empty() {
    // FN6: an empty path (falsy) + an empty url — the answer is the
    // EMPTY string (both JS values are "").
    let (out, calls) = widget_call("", "");
    assert_eq!(out, "");
    assert_eq!(calls, 0);
}

#[test]
fn unit_seam_receives_path_only() {
    // FN7: the seam receives the path member ONLY — never the url
    // member (the JS ternary picks exactly one operand).
    let seen = std::cell::RefCell::new(String::new());
    file_name(
        |p| {
            *seen.borrow_mut() = p.to_string();
            "R".to_string()
        },
        "p",
        "https://e.com/u",
    );
    assert_eq!(*seen.borrow(), "p");
}

#[test]
fn unit_seam_exactly_once_per_truthy_branch() {
    // FN1 witness (count): ONE truthy call — EXACTLY ONE seam call
    // (no duplication, no retry); the falsy call — ZERO.
    let (_, truthy_calls) = widget_call("/a/b.txt", "u");
    let (_, falsy_calls) = widget_call("", "u");
    assert_eq!(truthy_calls, 1);
    assert_eq!(falsy_calls, 0);
}

#[test]
fn family_twin_byte_identical_answers() {
    // Family pin (the B169 twin lesson): the widget-side twin and
    // the section-side Q1545 port answer IDENTICALLY on the same
    // logical input (the JS bodies are byte-identical) — the
    // DIFFERENTIAL is the carrier form ONLY (DownloadNameRow vs
    // the host-extract pair).
    for (path, url) in [
        ("/home/x/report.pdf", "https://e.com/r.pdf"),
        ("", "https://e.com/page"),
        (" ", "u"),
        ("", ""),
        ("/файл.txt", "u2"),
    ] {
        let row = DownloadNameRow {
            target: DownloadTargetPath {
                path: path.to_string(),
            },
            source: DownloadSourceState {
                url: url.to_string(),
            },
        };
        let seam = |p: &str| format!("F:{p}");
        let section_out = section_file_name(seam, row);
        let widget_out = file_name(seam, path, url);
        assert_eq!(section_out, widget_out, "case path={path:?} url={url:?}");
    }
}

#[test]
fn purity_1000_against_reference() {
    // Purity x1000: every input combination matches the independent
    // reference — stable answers, no drift (the i%2/i%3 spread
    // covers BOTH branches).
    for i in 0..1000 {
        let path = if i % 3 == 0 { "" } else { "/p" };
        let url = if i % 2 == 0 { "https://e.com/u" } else { "" };
        let ref_calls = Cell::new(0);
        let expect = ref_name(path, url, &ref_calls);
        let actual = file_name(|p| format!("F:{p}"), path, url);
        assert_eq!(actual, expect, "case {i}");
    }
}

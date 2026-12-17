// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#fileName()` —
// `src/zen/library/sections/ZenLibraryDownloadsSection.mjs:207`
// (Q1545 — size 5): the download-row display name — a NON-EMPTY
// `target.path` takes the FFI branch (`PathUtils.filename` — the
// ambient global, injected as the seam), an EMPTY path falls through
// to `source.url` VERBATIM. Citation: ZenLibraryDownloadsSection.mjs:
// 207 — the queue row Q1545 (own line, exact, no range). Sibling
// (name-only — the B169 audit lesson): the widget-side
// byte-identical twin (Q1496 — its own binary); the `#file` handle
// constructor (Q1547 — same file, carrier-reuse pin below). Pins
// from probe b190_probe.js P3/Purity (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::library::sections::downloads::{
    file_name, DownloadNameRow, DownloadPathRow, DownloadSourceState, DownloadTargetPath,
};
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

fn row(path: &str, url: &str) -> DownloadNameRow {
    DownloadNameRow {
        target: DownloadTargetPath {
            path: path.to_string(),
        },
        source: DownloadSourceState {
            url: url.to_string(),
        },
    }
}

#[test]
fn unit_path_branch_verbatim() {
    // P3: a non-empty path takes the FFI branch — the seam receives
    // the path VERBATIM and its answer passes through.
    let calls = Cell::new(0usize);
    let out = file_name(
        |p| {
            calls.set(calls.get() + 1);
            format!("F:{p}")
        },
        row("a/b/c.txt", "https://x/y"),
    );
    assert_eq!(out, "F:a/b/c.txt");
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_empty_path_falls_to_url() {
    // P3: an EMPTY path is falsy — the seam is NOT called, the
    // `source.url` member passes through VERBATIM.
    let calls = Cell::new(0usize);
    let out = file_name(
        |p| {
            calls.set(calls.get() + 1);
            format!("F:{p}")
        },
        row("", "https://x/y"),
    );
    assert_eq!(out, "https://x/y");
    assert_eq!(calls.get(), 0);
}

#[test]
fn unit_space_path_truthy() {
    // P3: JS truthiness — " " (a space) is TRUTHY: the FFI branch
    // takes it (only "" is falsy).
    let calls = Cell::new(0usize);
    let out = file_name(
        |p| {
            calls.set(calls.get() + 1);
            format!("F:{p}")
        },
        row(" ", "u"),
    );
    assert_eq!(out, "F: ");
    assert_eq!(calls.get(), 1);
}

#[test]
fn unit_odd_characters_verbatim() {
    // P3: NUL, CJK and punctuation pass VERBATIM (no encoding
    // normalization at this position).
    let odd = "\u{0000}odd?\u{4e2d}";
    let out = file_name(|p| format!("F:{p}"), row(odd, "u"));
    assert_eq!(out, format!("F:{odd}"));
}

#[test]
fn unit_url_passthrough_verbatim() {
    // P3: the falsy branch returns the url VERBATIM — empty url
    // included (no fallback fabrication).
    let out = file_name(|p| format!("F:{p}"), row("", ""));
    assert_eq!(out, "");
}

#[test]
fn unit_seam_called_exactly_once() {
    // P3: EXACTLY ONE seam call per truthy branch; the falsy branch
    // calls NOTHING (the counter model below tracks both).
    let port_calls = Cell::new(0usize);
    let ref_calls = Cell::new(0usize);
    for (path, url) in [("p", "u"), ("", "u"), (" ", "u"), ("", "")] {
        let _ = file_name(
            |p| {
                port_calls.set(port_calls.get() + 1);
                format!("F:{p}")
            },
            row(path, url),
        );
        let _ = ref_name(path, url, &ref_calls);
    }
    assert_eq!(port_calls.get(), ref_calls.get());
    assert_eq!(port_calls.get(), 2, "two truthy paths");
}

#[test]
fn unit_reference_equivalence() {
    // The port's branch + answer equal the IN-TEST reference's.
    let port_calls = Cell::new(0usize);
    let ref_calls = Cell::new(0usize);
    for (path, url) in [("a/b", "u"), ("", "v"), (" ", "w"), ("x", "")] {
        let out = file_name(
            |p| {
                port_calls.set(port_calls.get() + 1);
                format!("F:{p}")
            },
            row(path, url),
        );
        assert_eq!(out, ref_name(path, url, &ref_calls));
    }
    assert_eq!(port_calls.get(), ref_calls.get());
}

#[test]
fn unit_family_carrier_reuse_q1547() {
    // Family: the Q1547 `#file` sibling REUSES the same
    // `DownloadTargetPath` carrier (the member-selection surface is
    // shared — :218 vs :208-209); both ports read `target.path`
    // VERBATIM from it.
    let target = DownloadTargetPath {
        path: "p".to_string(),
    };
    let name_row = DownloadNameRow {
        target: target.clone(),
        source: DownloadSourceState {
            url: "u".to_string(),
        },
    };
    let handle = rewritten_rust::zen::library::sections::downloads::file(
        |p| format!("H:{p}"),
        DownloadPathRow { target },
    );
    assert_eq!(handle, "H:p");
    assert_eq!(file_name(|p| format!("F:{p}"), name_row), "F:p");
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the branch and the seam count are exact
    // every round (the port holds no state).
    let calls = Cell::new(0usize);
    for i in 0..1000 {
        let path = if i % 2 == 0 { "p" } else { "" };
        let out = file_name(
            |p| {
                calls.set(calls.get() + 1);
                format!("F:{p}")
            },
            row(path, "u"),
        );
        if i % 2 == 0 {
            assert_eq!(out, "F:p");
            assert_eq!(calls.get() as usize, i / 2 + 1);
        } else {
            assert_eq!(out, "u");
            assert_eq!(calls.get() as usize, i / 2 + 1);
        }
    }
    assert_eq!(calls.get(), 500);
}

#[test]
fn security_no_normalization() {
    // SECURITY: the seam receives the path BYTE-FOR-BYTE — no
    // trimming, no case change, no normalization (the Q1547 D3
    // precedent). The falsy branch exposes ONLY the url member — no
    // data path beyond the two carried members, no panic.
    let weird = "  A/B/../C?x=1\u{4e2d}  ";
    let seen = std::cell::RefCell::new(String::new());
    let out = file_name(
        |p| {
            seen.replace(p.to_string());
            "F".to_string()
        },
        row(weird, "u"),
    );
    assert_eq!(out, "F");
    assert_eq!(*seen.borrow(), weird, "verbatim");
}

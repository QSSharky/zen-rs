// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of the getter `releaseNotesURL` (Q0404). Original
// `src/zen/about/zen-about.js:134-143` (no JSDoc): pref
// "app.releaseNotesURL.aboutDialog"; getPrefType(pref) != PREF_INVALID ->
// formatURLPref(pref); url != "about:blank" -> url; else "". Consumer:
// #initLinks :154-160 (family init_links B068): truthy -> href = url;
// "" (falsy) -> releaseNotes.remove(). The FFI reads are seams; PREF_INVALID
// is a host-side value (house style B071 is64Bit). There is NO try/catch in
// the original — a throwing seam propagates (contrast manualUpdateURL B072).
use rewritten_rust::zen::about::release_notes_url;

const PREF: &str = "app.releaseNotesURL.aboutDialog";

fn reference_notes(pref_type: u32, pref_invalid: u32, url: &str) -> String {
    // Independent reference mirroring :136-142: exact pref-type comparison,
    // exact "about:blank" filter, "" fallback.
    if pref_type != pref_invalid {
        if url != "about:blank" {
            return url.to_string();
        }
    }
    String::new()
}

struct Seams {
    type_calls: Rc<Cell<usize>>,
    url_calls: Rc<Cell<usize>>,
    prefs: Rc<RefCell<Vec<String>>>,
}

fn seams() -> Seams {
    Seams {
        type_calls: Rc::new(Cell::new(0)),
        url_calls: Rc::new(Cell::new(0)),
        prefs: Rc::new(RefCell::new(Vec::<String>::new())),
    }
}

fn get_pref_type(seams: &Seams, value: u32) -> impl FnOnce(&str) -> u32 {
    // Witness seam: records the pref verbatim, counts reads, returns value.
    let type_calls = seams.type_calls.clone();
    let prefs = seams.prefs.clone();
    move |pref: &str| {
        type_calls.set(type_calls.get() + 1);
        prefs.borrow_mut().push(pref.to_string());
        value
    }
}

fn format_url_pref(seams: &Seams, url: &str) -> impl FnOnce(&str) -> String {
    // Witness seam: records the pref verbatim, counts reads, returns url.
    let url_calls = seams.url_calls.clone();
    let prefs = seams.prefs.clone();
    let url = url.to_string();
    move |pref: &str| {
        url_calls.set(url_calls.get() + 1);
        prefs.borrow_mut().push(pref.to_string());
        url.clone()
    }
}

#[test]
fn unit_valid_pref_type_returns_url() {
    // :136-139: a valid pref type leads to formatURLPref; the url returns
    // verbatim; both seams receive the pref id verbatim, each exactly once.
    let s = seams();
    let result = release_notes_url(
        get_pref_type(&s, 64),
        0,
        format_url_pref(&s, "https://www.zenbrowser.net/releases"),
    );
    assert_eq!(result, "https://www.zenbrowser.net/releases");
    assert_eq!(s.type_calls.get(), 1);
    assert_eq!(s.url_calls.get(), 1);
    assert_eq!(*s.prefs.borrow(), vec![PREF.to_string(), PREF.to_string()]);
}

#[test]
fn unit_invalid_pref_type_short_circuits() {
    // :136/:142: pref type == PREF_INVALID -> "" WITHOUT calling
    // formatURLPref at all (short-circuit: the seam never fires).
    let s = seams();
    let result = release_notes_url(get_pref_type(&s, 0), 0, format_url_pref(&s, "u"));
    assert_eq!(result, "");
    assert_eq!(s.type_calls.get(), 1);
    assert_eq!(s.url_calls.get(), 0);
    assert_eq!(*s.prefs.borrow(), vec![PREF.to_string()]);
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pinned: the pref literal is verbatim in BOTH seams; PREF_INVALID is
    // the host-supplied value (NOT hardcoded 0: invalid=7 matches 7, not 8);
    // the "about:blank" filter is exact; the fallback is "".
    let s = seams();
    let result = release_notes_url(get_pref_type(&s, 8), 7, format_url_pref(&s, "u"));
    assert_eq!(result, "u");
    // invalid=7 vs type=7 -> short-circuit even though 0 would be "valid".
    let s2 = seams();
    let result2 = release_notes_url(get_pref_type(&s2, 7), 7, format_url_pref(&s2, "u"));
    assert_eq!(result2, "");
    assert_eq!(s2.url_calls.get(), 0);
    // "about:blank" exact -> filtered; near-misses pass.
    let s3 = seams();
    let result3 = release_notes_url(
        get_pref_type(&s3, 1),
        0,
        format_url_pref(&s3, "about:blank"),
    );
    assert_eq!(result3, "");
    assert_eq!(s3.url_calls.get(), 1);
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain: pref-type values around the boundary x url values (empties,
    // exact "about:blank", near-misses, case traps, unicode, injection,
    // huge) vs the independent reference; the filter is an EXACT match.
    let url_values: Vec<String> = vec![
        "".to_string(),
        "about:blank".to_string(),
        "about:blank ".to_string(),
        " about:blank".to_string(),
        "About:Blank".to_string(),
        "ABOUT:BLANK".to_string(),
        "about:blank\n".to_string(),
        "https://example.org/x?y=1#z".to_string(),
        "zen://notes".to_string(),
        "привет-ünïcödé".to_string(),
        "\u{1F600}".to_string(),
        "<script>alert(1)</script>".to_string(),
        "x".repeat(10_000),
    ];
    let type_values = [0u32, 1, 2, 63, 64, 65, u32::MAX];
    let invalid_values = [0u32, 1, 64, 65];
    for invalid in invalid_values {
        for pref_type in type_values {
            for url in &url_values {
                let s = seams();
                let mine = release_notes_url(
                    get_pref_type(&s, pref_type),
                    invalid,
                    format_url_pref(&s, url),
                );
                let expected = reference_notes(pref_type, invalid, url);
                assert_eq!(
                    mine, expected,
                    "invalid={invalid} type={pref_type} url={url:?}"
                );
                // The short-circuit invariant holds in every combination.
                if pref_type == invalid {
                    assert_eq!(s.url_calls.get(), 0);
                } else {
                    assert_eq!(s.url_calls.get(), 1);
                }
            }
        }
    }
}

#[test]
fn no_state_deterministic() {
    // The getter keeps no state: 50 independent reads give the same result;
    // each read fires both seams exactly once.
    let mut results = Vec::new();
    for _ in 0..50 {
        let s = seams();
        results.push(release_notes_url(
            get_pref_type(&s, 64),
            0,
            format_url_pref(&s, "stable-url"),
        ));
        assert_eq!(s.type_calls.get(), 1);
        assert_eq!(s.url_calls.get(), 1);
    }
    assert!(results.iter().all(|r| r == "stable-url"));
}

#[test]
fn behavioral_consumers_family_witness() {
    // Consumer #initLinks :154-160 (family init_links B068): truthy url ->
    // releaseNotes.href = url; "" (falsy in JS) -> releaseNotes.remove().
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let link = |log: &Rc<RefCell<Vec<String>>>, url: &str| {
        if !url.is_empty() {
            log.borrow_mut().push(format!("href:{url}"));
        } else {
            log.borrow_mut().push("remove".to_string());
        }
    };
    let s = seams();
    let url = release_notes_url(
        get_pref_type(&s, 64),
        0,
        format_url_pref(&s, "https://notes.example/v142"),
    );
    link(&log, &url);
    // Invalid pref type -> "" -> remove branch.
    let s2 = seams();
    let empty = release_notes_url(get_pref_type(&s2, 0), 0, format_url_pref(&s2, "u"));
    link(&log, &empty);
    // "about:blank" -> "" -> remove branch.
    let s3 = seams();
    let blank = release_notes_url(
        get_pref_type(&s3, 64),
        0,
        format_url_pref(&s3, "about:blank"),
    );
    link(&log, &blank);
    assert_eq!(
        *log.borrow(),
        vec![
            "href:https://notes.example/v142".to_string(),
            "remove".to_string(),
            "remove".to_string(),
        ]
    );
}

#[test]
fn adversarial_payloads_and_panic_contract() {
    // Injection-style/unicode/huge urls pass through verbatim (they are not
    // "about:blank"); a PANICKING seam propagates — the original has NO
    // try/catch at :134-143 (contrast manualUpdateURL B072: catch -> "").
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let payloads: Vec<String> = vec![
        "<script>alert(1)</script>".to_string(),
        "0;--;DROP".to_string(),
        "quote'\"`\\".to_string(),
        "java\nscript:notes".to_string(),
        "\u{0000}\u{1F600}".to_string(),
        "x".repeat(10_000),
    ];
    for payload in &payloads {
        let owned = payload.clone();
        let s = seams();
        let result = release_notes_url(get_pref_type(&s, 64), 0, format_url_pref(&s, &owned));
        assert_eq!(result, *payload);
    }
    let throwing_type = |_: &str| -> u32 {
        panic!("prefs.getPrefType threw");
    };
    let caught = catch_unwind(AssertUnwindSafe(move || {
        release_notes_url(throwing_type, 0, |_| String::new())
    }));
    assert!(caught.is_err());
    let throwing_url = |_: &str| -> String {
        panic!("urlFormatter threw");
    };
    let caught2 = catch_unwind(AssertUnwindSafe(move || {
        release_notes_url(|_| 64, 0, throwing_url)
    }));
    assert!(caught2.is_err());
}

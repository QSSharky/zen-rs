// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of `openLink` (Q0407). Original
// `src/zen/about/zen-about.js:173-178`: falsy guard `if (!url) return;`
// (:174-176), then `window.openTrustedLinkIn(url, "tab")` (:177). Consumers:
// :169 (initLinks click), :331/:345/:352 (manualUpdateURL), :361 (detailsURL).
// String falsy domain = empty string only (JS strings "0"/"false" are truthy);
// window.openTrustedLinkIn is an unported DOM dependency -> seam.
use rewritten_rust::zen::about::open_link;

fn reference_opens(url: Option<&str>) -> usize {
    // Independent reference: JS truthiness for strings — only "" is falsy.
    match url {
        Some(value) if !value.is_empty() => 1,
        _ => 0,
    }
}

fn witness() -> (Rc<RefCell<Vec<String>>>, Rc<Cell<usize>>) {
    let log = Rc::new(RefCell::new(Vec::<String>::new()));
    let calls = Rc::new(Cell::new(0usize));
    (log, calls)
}

fn seam(log: &Rc<RefCell<Vec<String>>>, calls: &Rc<Cell<usize>>) -> impl Fn(&str, &str) {
    let log = log.clone();
    let calls = calls.clone();
    move |url: &str, target: &str| {
        calls.set(calls.get() + 1);
        log.borrow_mut().push(format!("open:{target}:{url}"));
    }
}

#[test]
fn unit_nonempty_url_opens_in_tab() {
    let (log, calls) = witness();
    let open = seam(&log, &calls);
    open_link(Some("https://www.zenbrowser.net/releases"), &open);
    assert_eq!(calls.get(), 1);
    assert_eq!(
        *log.borrow(),
        vec!["open:tab:https://www.zenbrowser.net/releases".to_string()]
    );
}

#[test]
fn unit_empty_url_guard_returns() {
    let (log, calls) = witness();
    let open = seam(&log, &calls);
    // Falsy guard (:174-176): the empty string never reaches the window call.
    open_link(Some(""), &open);
    assert_eq!(calls.get(), 0);
    assert!(log.borrow().is_empty());
}

#[test]
fn unit_none_url_guard_returns() {
    let (log, calls) = witness();
    let open = seam(&log, &calls);
    // Nullish url (undefined/null callers) is falsy too.
    open_link(None, &open);
    assert_eq!(calls.get(), 0);
    assert!(log.borrow().is_empty());
}

#[test]
fn contract_pinned_literals_and_order() {
    // Pinned: target literal "tab" verbatim (:177); argument order (url,
    // target); exactly one call per open; the guard precedes the call.
    let (log, calls) = witness();
    let open = seam(&log, &calls);
    open_link(Some("about:blank"), &open);
    assert_eq!(calls.get(), 1);
    assert_eq!(*log.borrow(), vec!["open:tab:about:blank".to_string()]);
    open_link(Some(""), &open);
    assert_eq!(calls.get(), 1); // guard: no second call
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain includes JS string-truthiness traps: "0"/"false" are TRUTHY
    // strings (only "" is falsy); unicode/long/spaced urls pass verbatim.
    let long_url = "u".repeat(4096);
    let urls: Vec<Option<&str>> = vec![
        None,
        Some(""),
        Some("0"),
        Some("false"),
        Some("a"),
        Some("about:blank"),
        Some("zen://release-notes"),
        Some("https://example.org/x?y=1#z"),
        Some("привет-ünïcödé"),
        Some(&long_url),
        Some(" true"),
        Some("0.0"),
        Some("\u{1F600}"),
    ];
    for url in urls {
        let (log, calls) = witness();
        let open = seam(&log, &calls);
        open_link(url, &open);
        let expected = reference_opens(url);
        assert_eq!(calls.get(), expected, "url {url:?}");
        if expected == 1 {
            let target_url = url.expect("non-empty url");
            assert_eq!(
                *log.borrow(),
                vec![format!("open:tab:{target_url}")],
                "url {url:?}"
            );
        } else {
            assert!(log.borrow().is_empty(), "url {url:?}");
        }
    }
}

#[test]
fn no_state_deterministic() {
    // Repeated calls with the same input give the same sequence; the function
    // keeps no state and the seam count tracks calls exactly.
    let (log, calls) = witness();
    let open = seam(&log, &calls);
    for _ in 0..20 {
        open_link(Some("zen://x"), &open);
    }
    open_link(None, &open);
    open_link(Some(""), &open);
    assert_eq!(calls.get(), 20);
    assert!(log.borrow().iter().all(|entry| entry == "open:tab:zen://x"));
    assert_eq!(log.borrow().len(), 20);
}

#[test]
fn adversarial_payloads_verbatim_no_panic() {
    // Injection-style and unicode payloads pass through verbatim (the port
    // adds no sanitizing/escaping — host responsibility); no panics.
    let (log, calls) = witness();
    let open = seam(&log, &calls);
    let long_payload = "x".repeat(10_000);
    let payloads: Vec<&str> = vec![
        "<script>alert(1)</script>",
        "0;--;DROP",
        "quote'\"`\\",
        "newline\n\ttab",
        "java\nscript:X",
        "\u{0000}\u{1F600}",
        &long_payload,
    ];
    for (i, payload) in payloads.iter().enumerate() {
        open_link(Some(payload), &open);
        assert_eq!(calls.get(), i + 1);
        assert!(log.borrow()[i] == format!("open:tab:{payload}"));
    }
}

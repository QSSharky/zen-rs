// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

// Clean-room port of the getter `manualUpdateURL` (Q0405). Original
// `src/zen/about/zen-about.js:145-151`: try { Services.urlFormatter.
// formatURLPref("app.update.url.manual") } catch (e) { return ""; } — the
// catch payload `e` is unused. Consumers: :331 (DOWNLOAD_FAILED), :345
// (INTERNAL_ERROR), :352 (MANUAL_UPDATE) — all `openLink(this.manualUpdateURL)`
// (family open_link B068: "" is falsy -> the window call is blocked). The
// FFI call is modelled as a Result seam (host maps throws to Err); a panicking
// seam propagates (the port does not catch_unwind — seam contract).
use rewritten_rust::zen::about::{manual_update_url, open_link};

fn reference_url(result: Result<String, ()>) -> String {
    // Independent reference mirroring :146-150: Ok -> verbatim, Err -> "".
    match result {
        Ok(url) => url,
        Err(()) => String::new(),
    }
}

fn open_witness() -> (Rc<RefCell<Vec<String>>>, Rc<Cell<usize>>) {
    (
        Rc::new(RefCell::new(Vec::<String>::new())),
        Rc::new(Cell::new(0usize)),
    )
}

fn open_seam(log: &Rc<RefCell<Vec<String>>>, calls: &Rc<Cell<usize>>) -> impl Fn(&str, &str) {
    let log = log.clone();
    let calls = calls.clone();
    move |url: &str, target: &str| {
        calls.set(calls.get() + 1);
        log.borrow_mut().push(format!("open:{target}:{url}"));
    }
}

#[test]
fn unit_ok_url_verbatim_and_pref_pinned() {
    // :147: the pref id "app.update.url.manual" is passed verbatim to the
    // FFI seam; the Ok value returns unchanged.
    let received = Rc::new(RefCell::new(String::new()));
    let r1 = received.clone();
    let result = manual_update_url::<()>(move |pref: &str| {
        *r1.borrow_mut() = pref.to_string();
        Ok("https://www.zenbrowser.net/manual-update".to_string())
    });
    assert_eq!(*received.borrow(), "app.update.url.manual");
    assert_eq!(result, "https://www.zenbrowser.net/manual-update");
}

#[test]
fn unit_err_maps_to_empty() {
    // :148-150: any fallible result maps to "" — the error payload is
    // irrelevant (JS catch(e) never uses e); E is payload-agnostic.
    struct Custom;
    let cases: Vec<String> = vec![
        manual_update_url(|_: &str| -> Result<String, ()> { Err(()) }),
        manual_update_url(|_: &str| -> Result<String, String> { Err("boom".to_string()) }),
        manual_update_url(|_: &str| -> Result<String, u32> { Err(42) }),
        manual_update_url(|_: &str| -> Result<String, Custom> { Err(Custom) }),
    ];
    for result in cases {
        assert_eq!(result, "");
    }
}

#[test]
fn contract_pinned_pref_literal_and_order() {
    // Pinned: the seam fires exactly once per call; the pref literal is
    // verbatim; the Ok path returns before any catch interference.
    let calls = Rc::new(Cell::new(0usize));
    let received = Rc::new(RefCell::new(Vec::<String>::new()));
    let c1 = calls.clone();
    let r1 = received.clone();
    let result = manual_update_url::<()>(move |pref: &str| {
        c1.set(c1.get() + 1);
        r1.borrow_mut().push(pref.to_string());
        Ok("u".to_string())
    });
    assert_eq!(calls.get(), 1);
    assert_eq!(
        *received.borrow(),
        vec!["app.update.url.manual".to_string()]
    );
    assert_eq!(result, "u");
    // A second independent call repeats the whole sequence.
    let c2 = calls.clone();
    let r2 = received.clone();
    let result2 = manual_update_url::<()>(move |pref: &str| {
        c2.set(c2.get() + 1);
        r2.borrow_mut().push(pref.to_string());
        Ok("v".to_string())
    });
    assert_eq!(calls.get(), 2);
    assert_eq!(received.borrow().len(), 2);
    assert_eq!(result2, "v");
}

#[test]
fn edge_case_domain_vs_reference() {
    // Domain: Ok values pass through verbatim — INCLUDING "" (the catch path
    // is NOT taken) and "about:blank" (no filtering here: that guard belongs
    // to releaseNotesURL, Q0404); Err maps to "" regardless of payload.
    let ok_values: Vec<String> = vec![
        "".to_string(),
        "about:blank".to_string(),
        "0".to_string(),
        "https://example.org/x?y=1#z".to_string(),
        "zen://manual".to_string(),
        "привет-ünïcödé".to_string(),
        "\u{1F600}".to_string(),
        "x".repeat(10_000),
    ];
    for value in &ok_values {
        let owned = value.clone();
        let result = manual_update_url::<()>(move |_| Ok(owned));
        assert_eq!(result, reference_url(Ok(value.clone())), "value {value:?}");
        assert_eq!(result, *value);
    }
    let err_results: Vec<String> = vec![
        manual_update_url::<()>(|_| Err(())),
        manual_update_url::<()>(|_| Err(())),
    ];
    for result in err_results {
        assert_eq!(result, reference_url(Err(())));
    }
}

#[test]
fn no_state_deterministic() {
    // The getter keeps no state: 50 independent reads give the same result;
    // the seam fires exactly once per read.
    let calls = Rc::new(Cell::new(0usize));
    let mut results = Vec::new();
    for _ in 0..50 {
        let c = calls.clone();
        results.push(manual_update_url::<()>(move |_| {
            c.set(c.get() + 1);
            Ok("stable-url".to_string())
        }));
    }
    assert!(results.iter().all(|r| r == "stable-url"));
    assert_eq!(calls.get(), 50);
}

#[test]
fn behavioral_consumers_family_witness() {
    // Consumers :331/:345/:352: action = () => openLink(this.manualUpdateURL).
    // Family pin (open_link B068): an Ok url opens in "tab"; the catch-path
    // "" is falsy — open_link's guard blocks the window call (no witness).
    let (log, calls) = open_witness();
    let open = open_seam(&log, &calls);
    let url = manual_update_url::<()>(|_| Ok("https://manual.example/update".to_string()));
    open_link(Some(&url), &open);
    assert_eq!(calls.get(), 1);
    assert_eq!(
        *log.borrow(),
        vec!["open:tab:https://manual.example/update".to_string()]
    );
    // Catch path: "" -> open_link guard -> no second open.
    let empty = manual_update_url::<()>(|_| Err(()));
    assert_eq!(empty, "");
    open_link(Some(&empty), &open);
    assert_eq!(calls.get(), 1);
    assert_eq!(log.borrow().len(), 1);
}

#[test]
fn adversarial_payloads_and_panic_contract() {
    // Injection-style/unicode/huge URLs pass through verbatim on the Ok path;
    // a PANICKING seam propagates — the port does not catch_unwind: mapping
    // FFI throws to Err is the seam contract (JS catch(e) never uses e).
    use std::panic::{catch_unwind, AssertUnwindSafe};

    let payloads: Vec<String> = vec![
        "<script>alert(1)</script>".to_string(),
        "0;--;DROP".to_string(),
        "quote'\"`\\".to_string(),
        "newline\n\ttab".to_string(),
        "java\nscript:manual".to_string(),
        "\u{0000}\u{1F600}".to_string(),
    ];
    for payload in &payloads {
        let owned = payload.clone();
        let result = manual_update_url::<()>(move |_| Ok(owned));
        assert_eq!(result, *payload);
    }
    let throwing = |_: &str| -> Result<String, ()> {
        panic!("urlFormatter threw");
    };
    let caught = catch_unwind(AssertUnwindSafe(move || manual_update_url::<()>(throwing)));
    assert!(caught.is_err());
}

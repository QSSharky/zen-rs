// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `get iconURL()` —
// `src/zen/folders/ZenFolder.mjs:220` (Q1100 — size 3): the
// icon-URL getter (the optional chaining + the || "" fallbacks
// on null AND empty). Pins from probe b154_probe.js P20–P24,
// P25 (Node v24 host-language reimplementation; NOT
// original-code runs). Citation: ZenFolder.mjs:220 — the queue
// row Q1100 (exact line, no ranges).
use std::cell::RefCell;
use std::rc::Rc;

use rewritten_rust::zen::folders::icon_url;

/// The scenario — the image presence + the href attribute.
#[derive(Debug)]
struct Scen {
    image: Option<u64>,
    href: Option<String>,
}

fn run(s: &Scen, icon: u64, log: &Rc<RefCell<Vec<String>>>) -> String {
    let l1 = Rc::clone(log);
    let l2 = Rc::clone(log);
    icon_url(
        icon,
        move |i, sel| {
            l1.borrow_mut().push(format!("qs:{i}:{sel}"));
            s.image
        },
        move |img, attr| {
            l2.borrow_mut().push(format!("attr:{img}:{attr}"));
            s.href.clone()
        },
    )
}

/// Independent reference — a different shape (match chains).
fn reference(s: &Scen) -> String {
    match s.image {
        None => String::new(),
        Some(_) => match &s.href {
            // (the JS || on the falsy "": null AND "" → "".)
            Some(h) if !h.is_empty() => h.clone(),
            _ => String::new(),
        },
    }
}

#[test]
fn unit_image_href_value() {
    // P20: the image + the href → the value passes through.
    let s = Scen {
        image: Some(60),
        href: Some("https://x/icon.svg".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 50, &log);
    assert_eq!(got, "https://x/icon.svg");
}

#[test]
fn unit_no_image_fallback_attribute_never_read() {
    // P21: the MISSING image → the "" fallback (the optional
    // chaining) — the attribute seam NEVER fires.
    let s = Scen {
        image: None,
        href: Some("v".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 50, &log);
    assert_eq!(got, String::new());
    assert!(
        !log.borrow().iter().any(|e| e.starts_with("attr:")),
        "log={:?}",
        log.borrow()
    );
}

#[test]
fn unit_null_href_fallback() {
    // P22: the href attribute NULL (absent) → the "" fallback
    // (the JS null || "").
    let s = Scen {
        image: Some(60),
        href: None,
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 50, &log);
    assert_eq!(got, String::new());
}

#[test]
fn unit_empty_href_falsy_fallback() {
    // P23: the EMPTY href → the "" fallback (the JS || on the
    // falsy "" — the value passes through only when NON-empty).
    let s = Scen {
        image: Some(60),
        href: Some(String::new()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, 50, &log);
    assert_eq!(got, String::new());
}

#[test]
fn unit_literals_verbatim() {
    // P24: the «image» selector + the «href» attribute travel
    // VERBATIM through the seams.
    let s = Scen {
        image: Some(60),
        href: Some("v".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    run(&s, 50, &log);
    let rec = log.borrow().clone();
    assert!(rec.contains(&"qs:50:image".to_string()), "rec={rec:?}");
    assert!(rec.contains(&"attr:60:href".to_string()), "rec={rec:?}");
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // The matrix (image × href shapes) against the independent
    // reference.
    let images = [None, Some(60)];
    let hrefs = [
        None,
        Some(String::new()),
        Some("v".to_string()),
        Some("https://x".to_string()),
    ];
    for image in images {
        for href in &hrefs {
            let s = Scen {
                image,
                href: href.clone(),
            };
            let log = Rc::new(RefCell::new(Vec::new()));
            let got = run(&s, 50, &log);
            assert_eq!(got, reference(&s), "image={image:?} href={href:?}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // 1000 calls — the identical result each time.
    let s = Scen {
        image: Some(60),
        href: Some("u".to_string()),
    };
    let want = reference(&s);
    for i in 0..1000 {
        let log = Rc::new(RefCell::new(Vec::new()));
        let got = run(&s, 50, &log);
        assert_eq!(got, want, "i={i}");
    }
}

#[test]
fn security_opaque_handles_verbatim() {
    // The handles are OPAQUE — u64::MAX icon/image travel
    // verbatim (identities, never arithmetic).
    let s = Scen {
        image: Some(u64::MAX),
        href: Some("max".to_string()),
    };
    let log = Rc::new(RefCell::new(Vec::new()));
    let got = run(&s, u64::MAX, &log);
    assert_eq!(got, "max");
    let rec = log.borrow().clone();
    assert!(
        rec.contains(&format!("qs:{}:image", u64::MAX)),
        "rec={rec:?}"
    );
    assert!(
        rec.contains(&format!("attr:{}:href", u64::MAX)),
        "rec={rec:?}"
    );
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#offerNewTabPasteAndSearch(shouldOffer)`
// — `src/zen/spaces/ZenSpace.mjs:665` (Q2559): the paste-and-search
// offer (ternary clipboard + !!-reassignment + strict-equality
// early return + the two legs). Pins from probe b126_probe.js
// P4/P6/P7 (Node v24 host-language reimplementation; NOT
// original-code runs).
use rewritten_rust::zen::spaces::offer_new_tab_paste_and_search;

type Log = std::cell::RefCell<Vec<String>>;

fn run(should_offer: bool, clipboard: &str, has_attr: bool, log: &Log) {
    offer_new_tab_paste_and_search(
        should_offer,
        || {
            log.borrow_mut().push("clipboard".to_string());
            clipboard.to_string()
        },
        || 7,
        |_, _| {
            log.borrow_mut().push("hasAttr".to_string());
            has_attr
        },
        |_, sel| {
            log.borrow_mut().push(format!("query:{sel}"));
            8
        },
        |_, val| log.borrow_mut().push(format!("sublabel:{val}")),
        |_, name, val| log.borrow_mut().push(format!("setAttribute:{name}={val}")),
        |_, name| log.borrow_mut().push(format!("removeAttribute:{name}")),
        |_, id| log.borrow_mut().push(format!("l10n:{id}")),
    );
}

fn effects(log: &Log) -> Vec<String> {
    log.borrow()
        .iter()
        .filter(|e| !e.starts_with("hasAttr"))
        .cloned()
        .collect()
}

#[test]
fn unit_clipboard_only_when_should_offer() {
    // P4b: the ternary — the ambient clipboard seam fires ONLY
    // under should_offer=true.
    let log = Log::new(Vec::new());
    run(false, "x", true, &log);
    assert!(!log.borrow().iter().any(|e| e == "clipboard"));
    let log2 = Log::new(Vec::new());
    run(true, "x", true, &log2);
    assert!(log2.borrow().iter().any(|e| e == "clipboard"));
}

#[test]
fn unit_empty_clipboard_flips_off_no_attr() {
    // P4e QUIRK: should_offer=true but the clipboard is EMPTY —
    // !!"" flips the offer OFF; false === hasAttr(false) → EARLY
    // return (nothing fires beyond the clipboard read).
    let log = Log::new(Vec::new());
    run(true, "", false, &log);
    assert_eq!(effects(&log), vec!["clipboard".to_string()]);
}

#[test]
fn unit_empty_clipboard_flips_off_with_attr() {
    // P4e variant: the flipped-off state !== the attribute →
    // the REMOVE leg (the attribute comes off).
    let log = Log::new(Vec::new());
    run(true, "", true, &log);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == "removeAttribute:zen-paste-and-search"));
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == "l10n:tabs-toolbar-new-tab"));
}

#[test]
fn unit_early_return_same_state() {
    // P4f/P4i: the STRICT equality early return — no change →
    // silence; no double-set.
    let log = Log::new(Vec::new());
    run(false, "x", false, &log);
    assert!(effects(&log).is_empty());
    let log2 = Log::new(Vec::new());
    run(true, "x", true, &log2);
    assert!(!log2.borrow().iter().any(|e| e.starts_with("setAttribute")));
}

#[test]
fn unit_remove_leg() {
    // P4g: false + attribute present → the remove leg.
    let log = Log::new(Vec::new());
    run(false, "x", true, &log);
    assert_eq!(
        effects(&log),
        vec![
            "removeAttribute:zen-paste-and-search".to_string(),
            "l10n:tabs-toolbar-new-tab".to_string()
        ]
    );
}

#[test]
fn unit_offer_leg() {
    // P4a/P4c/P4d: the offer leg — sublabel preview, the STRING
    // "true" attribute value, the offer l10n id.
    let log = Log::new(Vec::new());
    run(true, "clip", false, &log);
    assert!(log.borrow().iter().any(|e| e == "sublabel:clip"));
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == "setAttribute:zen-paste-and-search=true"));
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == "l10n:zen-tabs-newtab-paste-and-search"));
}

#[test]
fn unit_literals_verbatim() {
    // P4h: ALL literals exact — attribute, both l10n ids, the
    // sublabel selector.
    let log = Log::new(Vec::new());
    run(true, "clip", false, &log);
    assert!(log.borrow().iter().any(|e| e == "query:.zen-tab-sublabel"));
    let log2 = Log::new(Vec::new());
    run(false, "x", true, &log2);
    assert!(log2
        .borrow()
        .iter()
        .any(|e| e == "removeAttribute:zen-paste-and-search"));
}

#[test]
fn unit_preview_collapses_whitespace() {
    // P6c: the Q2560 preview call — the sublabel value is the
    // COLLAPSED clipboard (runs → single space).
    let log = Log::new(Vec::new());
    run(true, "https://example.com  \t x", false, &log);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == "sublabel:https://example.com x"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:667-687): the decision
    // table built with explicit booleans.
    let reference = |should_offer_in: bool, clipboard: &str, has_attr: bool| -> Vec<String> {
        let effective = if should_offer_in { clipboard } else { "" };
        let should_offer = !effective.is_empty();
        if should_offer == has_attr {
            return Vec::new();
        }
        if should_offer {
            vec![
                "sublabel".to_string(),
                "setAttribute".to_string(),
                "l10n-offer".to_string(),
            ]
        } else {
            vec!["removeAttribute".to_string(), "l10n-remove".to_string()]
        }
    };
    for (so, clip, attr) in [
        (true, "x", false),
        (true, "", false),
        (true, "", true),
        (true, "x", true),
        (false, "x", false),
        (false, "x", true),
        (false, "", false),
    ] {
        let log = Log::new(Vec::new());
        run(so, clip, attr, &log);
        let got_kinds: Vec<String> = log
            .borrow()
            .iter()
            .filter_map(|e| e.split(':').next().map(|s| s.to_string()))
            .filter(|k| k != &"hasAttr" && k != &"clipboard" && k != &"query")
            .collect();
        // The reference groups sublabel/setAttribute/l10n legs.
        let expected = reference(so, clip, attr);
        assert_eq!(
            got_kinds.len(),
            expected.len(),
            "so={so} clip={clip} attr={attr}"
        );
        for (g, e) in got_kinds.iter().zip(expected.iter()) {
            assert!(g.starts_with(&e[..e.len().min(4)]), "got={g} expected={e}");
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical effect per input triple.
    for i in 0..1000 {
        let so = i % 2 == 0;
        let clip = if i % 3 == 0 { "" } else { "c" };
        let attr = i % 5 == 0;
        let log = Log::new(Vec::new());
        run(so, clip, attr, &log);
        let log2 = Log::new(Vec::new());
        run(so, clip, attr, &log2);
        assert_eq!(*log.borrow(), *log2.borrow(), "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The clipboard text is inert DATA (previewed into the
    // sublabel, never interpreted); the literals are FIXED.
    let log = Log::new(Vec::new());
    run(true, "<script>alert(1)</script>", false, &log);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == "sublabel:<script>alert(1)</script>"));
    assert!(log.borrow().iter().all(|e| e == "clipboard"
        || e.starts_with("sublabel:")
        || e.starts_with("setAttribute:")
        || e.starts_with("l10n:")
        || e.starts_with("query:")
        || e == "hasAttr"));
}

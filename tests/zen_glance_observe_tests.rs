// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `observe(subject, topic)` —
// `src/zen/glance/ZenGlanceManager.mjs:308` (Q1218): the
// application-observer adapter with the strict topic comparison.
// Pins from probe b117_probe.js P3/P7 (Node v24 host-language
// reimplementation with recording harness; NOT original-code runs).
// QUIRK (recorded, not fixed): the `subject` parameter is DEAD —
// never read in the original (:308-312); the port drops it (the
// decomposition convention for dead params). Canonical path import:
// the flat re-export is deliberately withheld (mods-collision, B089
// precedent — see `src/zen/glance/mod.rs`).
use rewritten_rust::zen::glance::manager_lifecycle::observe;
use std::cell::RefCell;

#[derive(Default)]
struct Harness {
    log: RefCell<Vec<String>>,
}

#[test]
fn unit_quit_topic_fires_onunload() {
    // P3a: the exact topic fires the onUnload leg.
    let h = Harness::default();
    observe("quit-application-requested", || {
        h.log.borrow_mut().push("onUnload".to_string())
    });
    assert_eq!(*h.log.borrow(), vec!["onUnload".to_string()]);
}

#[test]
fn unit_other_topic_silent() {
    // P3b: any other topic — the leg stays silent.
    let h = Harness::default();
    observe("something-else", || {
        h.log.borrow_mut().push("onUnload".to_string())
    });
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_empty_topic_silent() {
    // P3c: the empty string is just another non-matching topic.
    let h = Harness::default();
    observe("", || h.log.borrow_mut().push("onUnload".to_string()));
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_strict_equality_case_sensitive() {
    // P3d: the comparison is `===` — case-sensitive; a case variant
    // does NOT fire.
    let h = Harness::default();
    observe("Quit-Application-Requested", || {
        h.log.borrow_mut().push("onUnload".to_string())
    });
    observe("QUIT-APPLICATION-REQUESTED", || {
        h.log.borrow_mut().push("onUnload".to_string())
    });
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_near_miss_variants_silent() {
    // The near-miss witnesses: trailing/leading whitespace, prefix
    // and suffix variants — all silent (exact string equality, no
    // trimming, no substring matching).
    let h = Harness::default();
    for topic in [
        "quit-application-requested ",
        " quit-application-requested",
        "xquit-application-requested",
        "quit-application-requestedx",
        "quit_application_requested",
        "quit-app-requested",
    ] {
        observe(topic, || h.log.borrow_mut().push("onUnload".to_string()));
    }
    assert!(h.log.borrow().is_empty());
}

#[test]
fn unit_exactly_once_per_matching_call() {
    // The leg fires EXACTLY once per matching call — never twice,
    // never zero (no internal dedup).
    let fires = std::cell::Cell::new(0_usize);
    observe("quit-application-requested", || fires.set(fires.get() + 1));
    observe("quit-application-requested", || fires.set(fires.get() + 1));
    observe("other", || fires.set(fires.get() + 1));
    assert_eq!(fires.get(), 2);
}

#[test]
fn family_onunload_leg_is_q1219() {
    // The family pin: the gated leg IS `onUnload` (Q1219) — the
    // observer adapter is the ONLY entry point of that handler
    // among the observer topics.
    let h = Harness::default();
    observe("quit-application-requested", || {
        h.log.borrow_mut().push("Q1219-body".to_string())
    });
    assert_eq!(*h.log.borrow(), vec!["Q1219-body".to_string()]);
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 repeated calls — identical outcome (the comparison is
    // a pure string equality).
    let h = Harness::default();
    for _ in 0..1000 {
        observe("quit-application-requested", || {
            h.log.borrow_mut().push("u".to_string())
        });
        observe("x", || h.log.borrow_mut().push("u".to_string()));
    }
    assert_eq!(h.log.borrow().len(), 1000);
}

#[test]
fn security_no_surface() {
    // The domain is &str + one zero-arg seam: hostile topics are
    // inert data — only the EXACT literal fires; the comparison is
    // total and side-effect-free.
    let h = Harness::default();
    observe("quit-application-requested\u{0}", || {
        h.log.borrow_mut().push("u".to_string())
    });
    observe("quit-application-requested\n", || {
        h.log.borrow_mut().push("u".to_string())
    });
    assert!(h.log.borrow().is_empty());
    observe("quit-application-requested", || {
        h.log.borrow_mut().push("u".to_string())
    });
    assert_eq!(h.log.borrow().len(), 1);
}

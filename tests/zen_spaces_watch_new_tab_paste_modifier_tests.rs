// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#watchNewTabPasteModifier(enterEvent)`
// — `src/zen/spaces/ZenSpace.mjs:636` (Q2556): the paste-watch
// setup (offer-first quirk + abort guard + three window
// registrations). Pins from probe b127_probe.js P1/P4/P5/P6
// (Node v24 host-language reimplementation; NOT original-code
// runs). size 22 > 20 — per-branch tests.
use rewritten_rust::zen::spaces::{watch_new_tab_paste_modifier, NewTabWatchListener};

type Log = std::cell::RefCell<Vec<String>>;

fn run(has_abort: bool, log: &Log) {
    watch_new_tab_paste_modifier(
        |key| {
            log.borrow_mut().push(format!("modifier:{key}"));
            true
        },
        |v| log.borrow_mut().push(format!("offer:{v}")),
        has_abort.then(|| 77_u64),
        || {
            log.borrow_mut().push("controller".to_string());
            88
        },
        |ctrl, ty, listener| {
            log.borrow_mut()
                .push(format!("listener:{ctrl}:{ty}:{listener:?}"))
        },
    );
}

#[test]
fn unit_offer_fires_first_accel_literal() {
    // P1a/P1g: the enter-leg offer fires BEFORE the abort guard;
    // the "Accel" literal is VERBATIM.
    let log = Log::new(Vec::new());
    run(false, &log);
    assert_eq!(log.borrow()[0], "modifier:Accel");
    assert_eq!(log.borrow()[1], "offer:true");
}

#[test]
fn branch_existing_abort_early_return() {
    // P1f QUIRK: an existing abort — the offer STILL fires first,
    // then the early return: NO controller, NO listeners.
    let log = Log::new(Vec::new());
    run(true, &log);
    assert_eq!(*log.borrow(), vec!["modifier:Accel", "offer:true"]);
}

#[test]
fn branch_fresh_watch_full_sequence() {
    // P1a/P1d: no abort — controller + THREE listeners in the
    // pinned order.
    let log = Log::new(Vec::new());
    run(false, &log);
    assert_eq!(
        *log.borrow(),
        vec![
            "modifier:Accel",
            "offer:true",
            "controller",
            "listener:88:keydown:OnKey",
            "listener:88:keyup:OnKey",
            "listener:88:blur:BlurOfferFalse",
        ]
    );
}

#[test]
fn unit_literals_verbatim() {
    // P1d: the event-type literals — VERBATIM keydown/keyup/blur.
    let log = Log::new(Vec::new());
    run(false, &log);
    let types: Vec<String> = log
        .borrow()
        .iter()
        .filter_map(|e| e.split(':').nth(2).map(|s| s.to_string()))
        .collect();
    assert_eq!(types, vec!["keydown", "keyup", "blur"]);
}

#[test]
fn unit_keydown_keyup_share_onkey_identity() {
    // P1b/P4c: the JS `onKey` is ONE function object registered
    // TWICE — the port pins the shared OnKey variant.
    let log = Log::new(Vec::new());
    run(false, &log);
    let identities: Vec<String> = log
        .borrow()
        .iter()
        .filter_map(|e| e.split(':').nth(3).map(|s| s.to_string()))
        .collect();
    assert_eq!(identities[0], "OnKey");
    assert_eq!(identities[1], "OnKey");
    assert_eq!(identities[0], identities[1]);
}

#[test]
fn unit_blur_has_own_identity() {
    // P1c: the blur lambda is a DIFFERENT object — BlurOfferFalse.
    let log = Log::new(Vec::new());
    run(false, &log);
    let identities: Vec<String> = log
        .borrow()
        .iter()
        .filter_map(|e| e.split(':').nth(3).map(|s| s.to_string()))
        .collect();
    assert_eq!(identities[2], "BlurOfferFalse");
    assert_ne!(identities[2], identities[0]);
}

#[test]
fn unit_controller_handle_flows() {
    // P1e: the controller handle (carrying options.signal) reaches
    // EVERY registration.
    let log = Log::new(Vec::new());
    run(false, &log);
    let listeners: Vec<String> = log
        .borrow()
        .iter()
        .filter(|e| e.starts_with("listener:"))
        .cloned()
        .collect();
    assert_eq!(listeners.len(), 3);
    for l in &listeners {
        assert!(l.starts_with("listener:88:"), "l={l}");
    }
}

#[test]
fn unit_single_fire_each_seam() {
    // Each seam fires EXACTLY once (fresh path).
    let log = Log::new(Vec::new());
    run(false, &log);
    assert_eq!(
        log.borrow().iter().filter(|e| *e == "controller").count(),
        1
    );
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|e| e.starts_with("listener:"))
            .count(),
        3
    );
    assert_eq!(
        log.borrow()
            .iter()
            .filter(|e| e.starts_with("offer:"))
            .count(),
        1
    );
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:638-656): the record
    // built with an explicit branch.
    let reference = |has_abort: bool| -> Vec<String> {
        let mut rec = vec!["modifier:Accel".to_string(), "offer:true".to_string()];
        if !has_abort {
            rec.push("controller".to_string());
            rec.push("listener:keydown".to_string());
            rec.push("listener:keyup".to_string());
            rec.push("listener:blur".to_string());
        }
        rec
    };
    for has_abort in [false, true] {
        let log = Log::new(Vec::new());
        run(has_abort, &log);
        let got_kinds: Vec<String> = log
            .borrow()
            .iter()
            .map(|e| e.split(':').next().unwrap_or_default().to_string())
            .collect();
        let expected_kinds: Vec<String> = reference(has_abort)
            .iter()
            .map(|e| e.split(':').next().unwrap_or_default().to_string())
            .collect();
        assert_eq!(got_kinds, expected_kinds, "has_abort={has_abort}");
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical record per abort state.
    for i in 0..1000 {
        let has_abort = i % 2 == 0;
        let log1 = Log::new(Vec::new());
        let log2 = Log::new(Vec::new());
        run(has_abort, &log1);
        run(has_abort, &log2);
        assert_eq!(*log1.borrow(), *log2.borrow(), "i={i}");
    }
}

#[test]
fn security_no_surface() {
    // The literals are FIXED in the port; the handles are inert
    // data — no interpretation surface.
    let log = Log::new(Vec::new());
    run(false, &log);
    for e in log.borrow().iter() {
        assert!(!e.contains('<'));
        assert!(!e.contains(';'));
    }
}

#[test]
fn family_link_q2557_q2559() {
    // P4c/P4d: the OnKey identity IS the Q2557 on_key port (the
    // host wires it for keydown+keyup); the offer seam IS the
    // Q2559 offer port; the abort field pairs with the Q2558
    // unwatch teardown.
    let log = Log::new(Vec::new());
    run(false, &log);
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == "listener:88:keydown:OnKey"));
    assert!(log
        .borrow()
        .iter()
        .any(|e| e == "listener:88:blur:BlurOfferFalse"));
    // The enum itself: exactly the two identities.
    assert_ne!(
        NewTabWatchListener::OnKey,
        NewTabWatchListener::BlurOfferFalse
    );
}

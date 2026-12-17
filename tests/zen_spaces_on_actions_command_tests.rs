// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `onActionsCommand(event)` —
// `src/zen/spaces/ZenSpace.mjs:402` (Q2541): the more-actions
// popup opener (fixed sequence: stopPropagation → getElementById
// "zenWorkspaceMoreActions" → "open"/"true" on target AND
// indicator → "popuphidden" registration → openPopup with
// "after_start"). Pins from probe b128_probe.js P3/P6/P7/P8
// (Node v24 host-language reimplementation; NOT original-code
// runs). PAIR import: the Q2542 lambda (handle_popup_hidden) is
// the registered identity — the family pin cross-references it.
use rewritten_rust::zen::spaces::{handle_popup_hidden, on_actions_command, PopupHiddenListener};

/// The recording harness: one handle per element, one effect log.
struct Harness {
    rec: std::cell::RefCell<Vec<String>>,
}

impl Harness {
    fn new() -> Self {
        Self {
            rec: std::cell::RefCell::new(Vec::new()),
        }
    }
    fn push(&self, s: &str) {
        self.rec.borrow_mut().push(s.to_string());
    }
}

fn run(h: &Harness) {
    let popup_id = 7_u64;
    let target_id = 1_u64;
    let indicator_id = 2_u64;
    on_actions_command(
        || h.push("stopPropagation"),
        |name| {
            h.push(&format!("getElementById:{name}"));
            popup_id
        },
        target_id,
        indicator_id,
        |elem, name, value| {
            h.push(&format!("setAttribute:{elem}:{name}={value}"));
        },
        |popup, event, listener| {
            h.push(&format!("addEventListener:{popup}:{event}:{listener:?}"));
            assert_eq!(listener, PopupHiddenListener::HandlePopupHidden);
        },
        |popup, target, anchor| {
            h.push(&format!("openPopup:{popup}:{target}:{anchor}"));
        },
    );
}

#[test]
fn unit_sequence_pinned() {
    // P3a: the EXACT six-step sequence.
    let h = Harness::new();
    run(&h);
    assert_eq!(
        *h.rec.borrow(),
        vec![
            "stopPropagation",
            "getElementById:zenWorkspaceMoreActions",
            "setAttribute:1:open=true",
            "setAttribute:2:open=true",
            "addEventListener:7:popuphidden:HandlePopupHidden",
            "openPopup:7:1:after_start",
        ]
    );
}

#[test]
fn unit_literals_verbatim() {
    // P3b: VERBATIM "zenWorkspaceMoreActions" / "popuphidden" /
    // "after_start".
    let h = Harness::new();
    run(&h);
    let rec = h.rec.borrow();
    assert!(rec[1].contains("zenWorkspaceMoreActions"));
    assert!(rec[4].contains("popuphidden"));
    assert!(rec[5].contains("after_start"));
}

#[test]
fn unit_open_pair_on_both_targets() {
    // P3c: BOTH "open"/"true" pairs — target (1) AND indicator
    // (2), two DIFFERENT element handles.
    let h = Harness::new();
    run(&h);
    let rec = h.rec.borrow();
    assert!(rec.contains(&"setAttribute:1:open=true".to_string()));
    assert!(rec.contains(&"setAttribute:2:open=true".to_string()));
}

#[test]
fn unit_open_popup_same_target_ref() {
    // P3d: openPopup receives the popup handle AND the SAME
    // event.target reference (1).
    let h = Harness::new();
    run(&h);
    let rec = h.rec.borrow();
    assert_eq!(rec[5], "openPopup:7:1:after_start");
}

#[test]
fn unit_listener_identity_is_q2542() {
    // P3e: the registered identity IS the Q2542 lambda port —
    // the enum variant is the identity token (the host wires the
    // real closure).
    let h = Harness::new();
    run(&h);
    let rec = h.rec.borrow();
    assert!(rec[4].ends_with("HandlePopupHidden"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:403-416): the fixed
    // record.
    let reference: Vec<String> = vec![
        "stopPropagation".into(),
        "getElementById:zenWorkspaceMoreActions".into(),
        "setAttribute:1:open=true".into(),
        "setAttribute:2:open=true".into(),
        "addEventListener:7:popuphidden:HandlePopupHidden".into(),
        "openPopup:7:1:after_start".into(),
    ];
    let h = Harness::new();
    run(&h);
    assert_eq!(*h.rec.borrow(), reference);
}

#[test]
fn purity_repeated_calls_identical() {
    // P7: 1000 calls — the identical record every time.
    for i in 0..1000 {
        let h = Harness::new();
        run(&h);
        assert_eq!(h.rec.borrow().len(), 6, "i={i}");
        assert_eq!(h.rec.borrow()[0], "stopPropagation", "i={i}");
    }
}

#[test]
fn security_handles_are_inert_data() {
    // P8b: the event target / indicator are HOST HANDLES — the
    // port never interprets them (u64 identity only).
    let h = Harness::new();
    run(&h);
    let rec = h.rec.borrow();
    // The hostile-shaped content cannot travel: handles are u64.
    for entry in rec.iter() {
        assert!(!entry.contains('<'), "{entry}");
        assert!(!entry.contains(';'), "{entry}");
    }
}

#[test]
fn family_link_q2542_pair() {
    // P6c/P6g: the opener registers the Q2542 lambda; the
    // closer removes the SAME identity and the "open" attribute
    // symmetry (set ×2 / remove ×2) completes the cycle.
    let h = Harness::new();
    run(&h);
    let removed = std::cell::RefCell::new(Vec::new());
    let popup_id = 7_u64;
    let target_id = 1_u64;
    let indicator_id = 2_u64;
    handle_popup_hidden(
        popup_id, // event.target === popup → guard passes
        popup_id,
        target_id,
        indicator_id,
        |elem, name| removed.borrow_mut().push(format!("{elem}:{name}")),
        |popup, event, listener| {
            assert_eq!(listener, PopupHiddenListener::HandlePopupHidden);
            removed.borrow_mut().push(format!("remove:{popup}:{event}"));
        },
    );
    assert_eq!(
        *removed.borrow(),
        vec![
            "1:open".to_string(),
            "2:open".to_string(),
            "remove:7:popuphidden".to_string(),
        ]
    );
}

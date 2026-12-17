// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `#canOfferScrollToTab(tab)` —
// `src/zen/spaces/ZenSpace.mjs:497` (Q2550): the offer guard —
// SIX-condition conjunction; the owner resolution fires FIRST
// and UNCONDITIONALLY; short-circuit in order; the `this.active`
// leg chains the B121 `active` port directly. Pins from probe
// b129_probe.js P1/P4/P5/P6 (Node v24 host-language
// reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::can_offer_scroll_to_tab;

/// The recording harness: owner handle = Some(7) or None.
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

/// Run the port with the given field/owner configuration.
fn run(
    h: &Harness,
    show: bool,
    has_attr: bool,
    owner: Option<u64>,
    hidden: bool,
    wsid: Option<&str>,
    can_scroll: bool,
) -> bool {
    can_offer_scroll_to_tab(
        1, // tab handle
        show,
        "ws-1", // this.id
        |name| {
            h.push(&format!("hasAttribute:{name}"));
            has_attr
        },
        |_| {
            h.push("resolveOwner");
            owner
        },
        |_| {
            h.push("ownerHidden");
            hidden
        },
        |_, name| {
            h.push(&format!("getAttribute:{name}"));
            wsid.map(|s| s.to_string())
        },
        |_| {
            h.push("canScroll");
            can_scroll
        },
    )
}

#[test]
fn unit_all_true() {
    // P1a: the full conjunction.
    let h = Harness::new();
    let out = run(&h, true, true, Some(7), false, Some("ws-1"), true);
    assert!(out);
    assert_eq!(
        *h.rec.borrow(),
        vec![
            "resolveOwner",
            "hasAttribute:active",
            "ownerHidden",
            "getAttribute:zen-workspace-id",
            "canScroll",
        ]
    );
}

#[test]
fn unit_owner_resolve_unconditional() {
    // P1b QUIRK: the owner resolution fires EVEN when the first
    // field is false.
    let h = Harness::new();
    let out = run(&h, false, true, Some(7), false, Some("ws-1"), true);
    assert!(!out);
    assert_eq!(h.rec.borrow()[0], "resolveOwner");
    // the field legs never ran
    assert!(!h.rec.borrow().iter().any(|e| e == "ownerHidden"));
}

#[test]
fn unit_short_circuit_before_owner_legs() {
    // P1c/P1d + P1i: show=false stops AFTER the resolution;
    // active=false stops before the owner legs.
    let h = Harness::new();
    run(&h, false, true, Some(7), false, Some("ws-1"), true);
    assert_eq!(*h.rec.borrow(), vec!["resolveOwner"]);
    let h2 = Harness::new();
    run(&h2, true, false, Some(7), false, Some("ws-1"), true);
    assert_eq!(
        *h2.rec.borrow(),
        vec!["resolveOwner", "hasAttribute:active"]
    );
}

#[test]
fn unit_owner_nullish_false() {
    // P1e: the `!!owner` leg — None → false, the `.hidden` seam
    // is NOT reached.
    let h = Harness::new();
    let out = run(&h, true, true, None, false, Some("ws-1"), true);
    assert!(!out);
    assert!(!h.rec.borrow().iter().any(|e| e == "ownerHidden"));
}

#[test]
fn unit_owner_hidden_false() {
    // P1f: the hidden owner kills the offer.
    let h = Harness::new();
    let out = run(&h, true, true, Some(7), true, Some("ws-1"), true);
    assert!(!out);
    // the id compare and the scrollbox seam are NOT reached
    assert!(!h.rec.borrow().iter().any(|e| e.starts_with("getAttribute")));
}

#[test]
fn unit_wsid_strict_compare() {
    // P1g/P1h: mismatch AND absent (null) both → false; the
    // scrollbox seam is skipped (P1i).
    let h = Harness::new();
    let out = run(&h, true, true, Some(7), false, Some("ws-2"), true);
    assert!(!out);
    assert!(!h.rec.borrow().iter().any(|e| e == "canScroll"));
    let h2 = Harness::new();
    let out2 = run(&h2, true, true, Some(7), false, None, true);
    assert!(!out2);
    assert!(!h2.rec.borrow().iter().any(|e| e == "canScroll"));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // Independent reference (ZenSpace.mjs:501-508): the
    // conjunction over the same semantics.
    let reference = |show: bool,
                     has_attr: bool,
                     owner: Option<bool>,
                     hidden: bool,
                     wsid: Option<&str>,
                     can_scroll: bool|
     -> bool {
        show && has_attr && owner.is_some() && !hidden && wsid == Some("ws-1") && can_scroll
    };
    for show in [true, false] {
        for has_attr in [true, false] {
            for owner in [Some(false), None] {
                for hidden in [true, false] {
                    for wsid in [Some("ws-1"), Some("ws-2"), None] {
                        for can_scroll in [true, false] {
                            let h = Harness::new();
                            let got = run(
                                &h,
                                show,
                                has_attr,
                                owner.map(|_| 7),
                                hidden,
                                wsid,
                                can_scroll,
                            );
                            assert_eq!(
                                got,
                                reference(show, has_attr, owner, hidden, wsid, can_scroll),
                                "show={show} has={has_attr} owner={owner:?} hidden={hidden} wsid={wsid:?} scroll={can_scroll}"
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn purity_repeated_calls_identical() {
    // P5: 1000 calls — the identical verdict.
    for i in 0..1000 {
        let h = Harness::new();
        let out = run(&h, true, true, Some(7), false, Some("ws-1"), true);
        assert!(out, "i={i}");
        let h2 = Harness::new();
        let out2 = run(&h2, i % 2 == 0, true, None, false, Some("ws-1"), true);
        assert!(!out2, "i={i}");
    }
}

#[test]
fn security_wsid_travels_as_data() {
    // P6b: the attribute value is compared, never interpreted.
    let h = Harness::new();
    let out = run(&h, true, true, Some(7), false, Some("<script>"), true);
    assert!(!out);
    // the hostile string only reached the compare seam
    assert!(h
        .rec
        .borrow()
        .iter()
        .any(|e| e == "getAttribute:zen-workspace-id"));
}

#[test]
fn family_link_b121_active_leg() {
    // P4a: the `this.active` leg IS the B121 `active` port —
    // the has_attribute seam receives the VERBATIM "active"
    // name (the chain is visible in the record).
    let h = Harness::new();
    run(&h, true, true, Some(7), false, Some("ws-1"), true);
    assert!(h.rec.borrow().contains(&"hasAttribute:active".to_string()));
}

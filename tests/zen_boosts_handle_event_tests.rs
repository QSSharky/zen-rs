// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::handle_event;

/// Independent test reference for the overlay delegation
/// (ZenZapOverlayChild.sys.mjs:252-254): the optional-chaining call
/// `selectorComponent?.handleEvent(event, prevent)` (the field is private
/// in the original) records the forwarded arguments only when the
/// component exists; a null component records nothing.
fn reference_handle_event(
    event: &str,
    prevent: bool,
    component_present: bool,
) -> Vec<(String, bool)> {
    if component_present {
        vec![(event.to_string(), prevent)]
    } else {
        Vec::new()
    }
}

#[test]
fn unit_present_component_receives_event_and_prevent() {
    // ZenZapOverlayChild.sys.mjs:252-254 (Q0661, JSDoc `:246-251`): with
    // the selector component present, the delegation forwards the event
    // and the prevent flag exactly once.
    let mut seen: Vec<(String, bool)> = Vec::new();
    handle_event(
        "click",
        true,
        Some(|event: &str, prevent: bool| {
            seen.push((event.to_string(), prevent));
        }),
    );
    assert_eq!(seen.len(), 1);
    assert_eq!(seen, reference_handle_event("click", true, true));
}

#[test]
fn edge_absent_component_silent_noop() {
    // ZenZapOverlayChild.sys.mjs:253: optional chaining — a null
    // component swallows the event silently: no call, no panic. The port
    // models the null component as `None`.
    let mut seen: Vec<(String, bool)> = Vec::new();
    handle_event("keydown", false, None::<fn(&str, bool)>);
    assert!(seen.is_empty());
    assert_eq!(seen, reference_handle_event("keydown", false, false));
    // Repeated absence stays silent.
    for _ in 0..5 {
        handle_event("mouseover", true, None::<fn(&str, bool)>);
    }
    assert!(seen.is_empty());
}

#[test]
fn unit_prevent_flag_passthrough_both_values() {
    // ZenZapOverlayChild.sys.mjs:250 JSDoc `@param {boolean} prevent`:
    // both flag values reach the component seam unchanged.
    for prevent in [true, false] {
        let mut seen: Vec<(String, bool)> = Vec::new();
        handle_event(
            "click",
            prevent,
            Some(|event: &str, p: bool| {
                seen.push((event.to_string(), p));
            }),
        );
        assert_eq!(seen, reference_handle_event("click", prevent, true));
    }
}

#[test]
fn edge_event_opaque_passthrough_type_agnostic() {
    // ZenZapOverlayChild.sys.mjs:253 forwards the event object opaquely —
    // the port carries it as a generic value and never interprets it; any
    // payload type (string reference, integer reference, local struct)
    // passes through to the seam unchanged.
    #[derive(Debug, PartialEq, Eq)]
    struct Tick(u8);
    let mut seen_str: Vec<String> = Vec::new();
    handle_event(
        "mouseover",
        false,
        Some(|event: &str, _: bool| {
            seen_str.push(event.to_string());
        }),
    );
    assert_eq!(seen_str, vec!["mouseover".to_string()]);

    let mut seen_num: Vec<u8> = Vec::new();
    handle_event(
        &42u8,
        true,
        Some(|event: &u8, _: bool| seen_num.push(*event)),
    );
    assert_eq!(seen_num, vec![42]);

    let mut seen_tick: Vec<Tick> = Vec::new();
    handle_event(
        &Tick(7),
        false,
        Some(|event: &Tick, _: bool| seen_tick.push(Tick(event.0))),
    );
    assert_eq!(seen_tick, vec![Tick(7)]);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // ZenZapOverlayChild.sys.mjs:252-254 corpus parity (events x flags x
    // presence) against the independent reference.
    let events = ["click", "keydown", "mouseover", "", "a b"];
    for event in events {
        for prevent in [true, false] {
            for present in [true, false] {
                let mut seen: Vec<(String, bool)> = Vec::new();
                if present {
                    handle_event(
                        event,
                        prevent,
                        Some(|e: &str, p: bool| {
                            seen.push((e.to_string(), p));
                        }),
                    );
                } else {
                    handle_event(event, prevent, None::<fn(&str, bool)>);
                }
                assert_eq!(
                    seen,
                    reference_handle_event(event, prevent, present),
                    "mismatch for {event:?}"
                );
            }
        }
    }
}

#[test]
fn security_injection_payloads_inert_passthrough() {
    // ZenZapOverlayChild.sys.mjs:252-254: script/URL/command shapes travel
    // as inert data through the generic passthrough; the port interprets
    // nothing, touches no DOM, and cannot panic (no arithmetic, no indexing).
    for payload in [
        "<script>alert(1)</script>",
        "javascript:alert(1)",
        "; rm -rf /",
    ] {
        let mut seen: Vec<String> = Vec::new();
        handle_event(
            payload,
            true,
            Some(|event: &str, _: bool| {
                seen.push(event.to_string());
            }),
        );
        assert_eq!(seen, vec![payload.to_string()]);
    }
}

#[test]
fn family_repeat_invocations_stateless() {
    // ZenZapOverlayChild.sys.mjs:252-254 is called per page event while
    // the overlay is active; the port carries no state between calls —
    // each invocation with a fresh `FnOnce` seam delegates independently.
    let mut seen: Vec<(String, bool)> = Vec::new();
    for (event, prevent) in [("click", true), ("keydown", false), ("mouseover", true)] {
        handle_event(
            event,
            prevent,
            Some(|e: &str, p: bool| {
                seen.push((e.to_string(), p));
            }),
        );
    }
    // One absent-component call in between changes nothing.
    handle_event("ignored", false, None::<fn(&str, bool)>);
    assert_eq!(
        seen,
        vec![
            ("click".to_string(), true),
            ("keydown".to_string(), false),
            ("mouseover".to_string(), true)
        ]
    );
}

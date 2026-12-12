// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::compact_mode::{add_mouse_actions, MouseActionRegistration, MouseActions};

fn reference_add_mouse_actions(
    urlbar_target: &str,
    hoverable_elements: &[String],
    document_element_target: &str,
    document_target: &str,
) -> MouseActions {
    // Independent test reference for original registration list, no DOM/callbacks.
    let urlbar_registrations = vec![
        MouseActionRegistration {
            target: urlbar_target.into(),
            event_type: "mouseenter".into(),
            handler: "urlbar.mouseenter".into(),
            once: false,
        },
        MouseActionRegistration {
            target: urlbar_target.into(),
            event_type: "mouseleave".into(),
            handler: "urlbar.mouseleave".into(),
            once: false,
        },
    ];
    let mut hoverable_registrations = vec![];
    for target in hoverable_elements {
        for event_type in ["mouseover", "dragover", "mouseleave", "dragleave"] {
            let handler = if event_type == "mouseover" || event_type == "dragover" {
                "onEnter"
            } else {
                "onLeave"
            };
            hoverable_registrations.push(MouseActionRegistration {
                target: target.clone(),
                event_type: event_type.into(),
                handler: handler.into(),
                once: false,
            });
        }
    }
    let document_registrations = vec![
        MouseActionRegistration {
            target: document_element_target.into(),
            event_type: "mouseleave".into(),
            handler: "documentElement.mouseleave".into(),
            once: false,
        },
        MouseActionRegistration {
            target: document_target.into(),
            event_type: "mousemove".into(),
            handler: "document.mousemove".into(),
            once: true,
        },
    ];
    MouseActions {
        urlbar_registrations,
        hoverable_registrations,
        document_registrations,
    }
}

#[test]
fn unit_urlbar_mouseenter_and_mouseleave() {
    let actions = add_mouse_actions("urlbar", &[], "documentElement", "document");
    assert_eq!(actions.urlbar_registrations.len(), 2);
    assert_eq!(actions.urlbar_registrations[0].event_type, "mouseenter");
    assert_eq!(actions.urlbar_registrations[1].event_type, "mouseleave");
}

#[test]
fn unit_hoverable_mouse_and_drag_events() {
    let actions = add_mouse_actions("urlbar", &["a".into()], "documentElement", "document");
    let types: Vec<_> = actions
        .hoverable_registrations
        .iter()
        .map(|r| r.event_type.as_str())
        .collect();
    assert_eq!(types, ["mouseover", "dragover", "mouseleave", "dragleave"]);
    assert!(actions.hoverable_registrations.iter().all(|r| !r.once));
}

#[test]
fn edge_document_mouseleave_vs_mousemove_once() {
    let actions = add_mouse_actions("urlbar", &[], "documentElement", "document");
    assert_eq!(actions.document_registrations[0].target, "documentElement");
    assert!(!actions.document_registrations[0].once);
    assert_eq!(actions.document_registrations[1].target, "document");
    assert!(actions.document_registrations[1].once);
}

#[test]
fn edge_empty_hoverable_no_bounds_no_panic() {
    let actions = add_mouse_actions("", &[], "", "");
    assert!(actions.hoverable_registrations.is_empty());
    assert_eq!(actions.urlbar_registrations.len(), 2);
    assert_eq!(actions.document_registrations.len(), 2);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let hoverable = vec!["a".into(), "b".into()];
    assert_eq!(
        add_mouse_actions("urlbar", &hoverable, "documentElement", "document"),
        reference_add_mouse_actions("urlbar", &hoverable, "documentElement", "document")
    );
}

#[test]
fn security_inert_payloads_no_unsafe_no_panic_no_unknown_kind() {
    // Inert `<script>`, `javascript:`, command-like targets are data; no DOM events/FFI/command execution.
    let hoverable = vec!["<script>alert(1)</script>".into()];
    let actions = add_mouse_actions("javascript:alert(1)", &hoverable, "; rm -rf /", "<script>");
    assert_eq!(
        actions.hoverable_registrations[0].target,
        "<script>alert(1)</script>"
    );
    assert_eq!(
        actions.urlbar_registrations[0].target,
        "javascript:alert(1)"
    );
}

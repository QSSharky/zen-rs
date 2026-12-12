// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room Rust rewrite; no original code copied.

/// Pure event registration; no DOM `EventTarget` or callback.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MouseActionRegistration {
    pub target: String,
    pub event_type: String,
    pub handler: String,
    pub once: bool,
}

/// `addMouseActions()` registration plan; no events are dispatched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MouseActions {
    pub urlbar_registrations: Vec<MouseActionRegistration>,
    pub hoverable_registrations: Vec<MouseActionRegistration>,
    pub document_registrations: Vec<MouseActionRegistration>,
}

/// Clean-room `addMouseActions()`.
///
/// Original `ZenCompactMode.mjs` registers `gURLBar.mouseenter`, per hoverable `mouseover/dragover/mouseleave/dragleave`,
/// document `mouseleave`, once `mousemove`, `gURLBar.mouseleave`, and schedules `_setElementExpandAttribute`, `flashElement`.
/// No DOM, no event callbacks, no `addEventListener`, no `setTimeout`, no `requestAnimationFrame`, no `clearTimeout`, no no-op.
#[must_use]
pub fn add_mouse_actions(
    urlbar_target: &str,
    hoverable_elements: &[String],
    document_element_target: &str,
    document_target: &str,
) -> MouseActions {
    let urlbar_registrations = vec![
        registration(urlbar_target, "mouseenter", "urlbar.mouseenter", false),
        registration(urlbar_target, "mouseleave", "urlbar.mouseleave", false),
    ];
    let mut hoverable_registrations = Vec::new();
    for target in hoverable_elements {
        hoverable_registrations.push(registration(target, "mouseover", "onEnter", false));
        hoverable_registrations.push(registration(target, "dragover", "onEnter", false));
        hoverable_registrations.push(registration(target, "mouseleave", "onLeave", false));
        hoverable_registrations.push(registration(target, "dragleave", "onLeave", false));
    }
    let document_registrations = vec![
        registration(
            document_element_target,
            "mouseleave",
            "documentElement.mouseleave",
            false,
        ),
        registration(document_target, "mousemove", "document.mousemove", true),
    ];
    MouseActions {
        urlbar_registrations,
        hoverable_registrations,
        document_registrations,
    }
}

fn registration(
    target: &str,
    event_type: &str,
    handler: &str,
    once: bool,
) -> MouseActionRegistration {
    MouseActionRegistration {
        target: target.to_string(),
        event_type: event_type.to_string(),
        handler: handler.to_string(),
        once,
    }
}

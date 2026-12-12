// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::{add_event_listener, DragDispatchDisposition, DragPointerEvent};

fn reference_add_event_listener(event: DragPointerEvent) -> DragDispatchDisposition {
    // Independent test reference for the pan-block handler guards
    // (ZenBoostShareDialog.mjs:265-267 `if (event.button !== 0) return;` and
    // :273-275 `if (!drag) return;`), re-derived with explicit booleans.
    let proceeds = match event {
        DragPointerEvent::MouseDown { button } => button == 0,
        DragPointerEvent::MouseMove { dragging } => dragging,
    };
    if proceeds {
        DragDispatchDisposition::Proceed
    } else {
        DragDispatchDisposition::Ignored
    }
}

#[test]
fn unit_button_and_drag_guards() {
    // mousedown: primary button (0) proceeds; any other button is ignored.
    assert_eq!(
        add_event_listener(DragPointerEvent::MouseDown { button: 0 }),
        DragDispatchDisposition::Proceed
    );
    assert_eq!(
        add_event_listener(DragPointerEvent::MouseDown { button: 1 }),
        DragDispatchDisposition::Ignored
    );
    assert_eq!(
        add_event_listener(DragPointerEvent::MouseDown { button: 2 }),
        DragDispatchDisposition::Ignored
    );
    // mousemove: drag state present proceeds; absent is ignored.
    assert_eq!(
        add_event_listener(DragPointerEvent::MouseMove { dragging: true }),
        DragDispatchDisposition::Proceed
    );
    assert_eq!(
        add_event_listener(DragPointerEvent::MouseMove { dragging: false }),
        DragDispatchDisposition::Ignored
    );
}

#[test]
fn edge_button_domain_extremes_and_purity() {
    // Full u16 button domain (observed comparison is only `!== 0`): the
    // boundary extremes and every nonzero value behave the same.
    assert_eq!(
        add_event_listener(DragPointerEvent::MouseDown { button: u16::MAX }),
        DragDispatchDisposition::Ignored
    );
    assert_eq!(
        add_event_listener(DragPointerEvent::MouseDown { button: 1 }),
        add_event_listener(DragPointerEvent::MouseDown { button: u16::MAX })
    );
    // Pure function: no registry state, repeated calls stable.
    for _ in 0..5 {
        assert_eq!(
            add_event_listener(DragPointerEvent::MouseMove { dragging: false }),
            DragDispatchDisposition::Ignored
        );
    }
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let events = [
        DragPointerEvent::MouseDown { button: 0 },
        DragPointerEvent::MouseDown { button: 1 },
        DragPointerEvent::MouseDown { button: 5 },
        DragPointerEvent::MouseDown { button: u16::MAX },
        DragPointerEvent::MouseMove { dragging: true },
        DragPointerEvent::MouseMove { dragging: false },
    ];
    for event in events {
        assert_eq!(
            add_event_listener(event),
            reference_add_event_listener(event),
            "mismatch for {event:?}"
        );
    }
}

#[test]
fn security_enum_domain_no_dom_no_registry_no_panic() {
    // Enum-only domain (u16/bool): `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` are not representable as inputs
    // (type-level guarantee). No DOM element, no listener registry, no event
    // loop, no `preventDefault`/attribute side effects modeled; the Proceed
    // disposition is a pure flag — no panic possible.
    for event in [
        DragPointerEvent::MouseDown { button: 0 },
        DragPointerEvent::MouseMove { dragging: true },
    ] {
        assert_eq!(
            add_event_listener(event),
            reference_add_event_listener(event)
        );
    }
}

// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::{
    add_event_listener, DragDispatchDisposition, DragPointerEvent, PanState,
};

/// Independent test reference for the pan-block transitions of
/// `initScreenshotFraming` (ZenBoostShareDialog.mjs:264-280): mousedown
/// `:265-270` (primary-button guard, then the anchor assignment at the
/// pointer position) and mousemove `:273-278` (drag-presence guard, scaled
/// pan of both view axes, re-anchor). Re-derived structurally differently
/// from the port (copy-then-modify instead of in-place mutation).
fn reference_pan(
    state: &PanState,
    event: DragPointerEvent,
    scale: f64,
) -> (PanState, DragDispatchDisposition) {
    let mut next = PanState {
        view_x: state.view_x,
        view_y: state.view_y,
        drag: state.drag,
    };
    let disposition = match event {
        DragPointerEvent::MouseDown {
            button,
            client_x,
            client_y,
        } => {
            if button == 0 {
                next.drag = Some((client_x, client_y));
                DragDispatchDisposition::Proceed
            } else {
                DragDispatchDisposition::Ignored
            }
        }
        DragPointerEvent::MouseMove { client_x, client_y } => match state.drag {
            Some((anchor_x, anchor_y)) => {
                next.view_x = state.view_x + (client_x - anchor_x) * scale;
                next.view_y = state.view_y + (client_y - anchor_y) * scale;
                next.drag = Some((client_x, client_y));
                DragDispatchDisposition::Proceed
            }
            None => DragDispatchDisposition::Ignored,
        },
    };
    (next, disposition)
}

#[test]
fn unit_mousedown_primary_button_sets_anchor() {
    // ZenBoostShareDialog.mjs:264-271 (Q0430): the primary button (0)
    // passes the guard (`:265-267`) and anchors the drag at the pointer
    // position (`:269`); the guard body touches no view coordinate.
    let mut state = PanState::default();
    assert_eq!(
        add_event_listener(
            &mut state,
            DragPointerEvent::MouseDown {
                button: 0,
                client_x: 12.5,
                client_y: -3.0
            },
            2.0
        ),
        DragDispatchDisposition::Proceed
    );
    assert_eq!(state.drag, Some((12.5, -3.0)));
    assert_eq!((state.view_x, state.view_y), (0.0, 0.0));
}

#[test]
fn edge_mousedown_nonzero_button_guard_domain() {
    // ZenBoostShareDialog.mjs:265-267: the observed comparison is only
    // `!== 0`, so every nonzero u16 behaves the same; the guard returns
    // before any mutation, so a pre-existing anchor and view survive.
    let mut state = PanState {
        view_x: 1.0,
        view_y: 2.0,
        drag: Some((7.0, 8.0)),
    };
    for button in [1u16, 2, 5, u16::MAX] {
        assert_eq!(
            add_event_listener(
                &mut state,
                DragPointerEvent::MouseDown {
                    button,
                    client_x: 100.0,
                    client_y: 200.0
                },
                1.0
            ),
            DragDispatchDisposition::Ignored,
            "button {button} must be ignored"
        );
    }
    assert_eq!(
        state,
        PanState {
            view_x: 1.0,
            view_y: 2.0,
            drag: Some((7.0, 8.0))
        }
    );
}

#[test]
fn unit_mousemove_pans_view_and_reanchors() {
    // ZenBoostShareDialog.mjs:272-280 (Q0431): with an anchor present the
    // handler pans both view axes by the pointer delta times scale
    // (`:276-277`) and re-anchors at the new pointer position (`:278`).
    let mut state = PanState {
        view_x: 0.0,
        view_y: 0.0,
        drag: Some((10.0, 20.0)),
    };
    assert_eq!(
        add_event_listener(
            &mut state,
            DragPointerEvent::MouseMove {
                client_x: 30.0,
                client_y: 50.0
            },
            2.0
        ),
        DragDispatchDisposition::Proceed
    );
    // (30-10)*2 = 40 on x, (50-20)*2 = 60 on y.
    assert_eq!((state.view_x, state.view_y), (40.0, 60.0));
    assert_eq!(state.drag, Some((30.0, 50.0)));
}

#[test]
fn edge_mousemove_null_guard_and_purity() {
    // ZenBoostShareDialog.mjs:263 `let drag = null` and `:273-275`
    // `if (!drag) return;`: without an anchor the handler is a pure
    // no-op — view untouched, no panic, stable under repetition.
    let mut state = PanState {
        view_x: 4.0,
        view_y: 5.0,
        drag: None,
    };
    for _ in 0..5 {
        assert_eq!(
            add_event_listener(
                &mut state,
                DragPointerEvent::MouseMove {
                    client_x: 99.0,
                    client_y: 99.0
                },
                3.0
            ),
            DragDispatchDisposition::Ignored
        );
    }
    assert_eq!((state.view_x, state.view_y), (4.0, 5.0));
    assert_eq!(state.drag, None);
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    // ZenBoostShareDialog.mjs:263-281 full Cartesian corpus (states x
    // events x scales) against the independent reference above.
    let states = [
        PanState::default(),
        PanState {
            view_x: 10.0,
            view_y: 20.0,
            drag: Some((5.0, 5.0)),
        },
        PanState {
            view_x: -3.5,
            view_y: 2.25,
            drag: Some((0.0, 0.0)),
        },
    ];
    let events = [
        DragPointerEvent::MouseDown {
            button: 0,
            client_x: 1.0,
            client_y: 2.0,
        },
        DragPointerEvent::MouseDown {
            button: 1,
            client_x: 3.0,
            client_y: 4.0,
        },
        DragPointerEvent::MouseDown {
            button: u16::MAX,
            client_x: 0.0,
            client_y: 0.0,
        },
        DragPointerEvent::MouseMove {
            client_x: 5.0,
            client_y: 5.0,
        },
        DragPointerEvent::MouseMove {
            client_x: 0.0,
            client_y: 0.0,
        },
    ];
    let scales = [1.0f64, 2.0, 0.5, 0.0, -1.0];
    for state in states {
        for event in events {
            for scale in scales {
                let mut got = state;
                let got_disp = add_event_listener(&mut got, event, scale);
                let (want_state, want_disp) = reference_pan(&state, event, scale);
                assert_eq!(
                    got_disp, want_disp,
                    "disposition for {event:?} scale {scale}"
                );
                assert_eq!(got, want_state, "state for {event:?} scale {scale}");
            }
        }
    }
}

#[test]
fn edge_scale_and_coordinate_extremes() {
    // The scale seam (`ZenBoostShareDialog.mjs:224` canvas ratio) and the
    // f64 pointer coordinates: IEEE semantics, no panic. Scale 0 pins the
    // view while the anchor still moves (`:276-278` arithmetic); extreme
    // coordinates overflow to infinity; NaN propagates.
    let mut state = PanState {
        view_x: 0.0,
        view_y: 0.0,
        drag: Some((10.0, 10.0)),
    };
    assert_eq!(
        add_event_listener(
            &mut state,
            DragPointerEvent::MouseMove {
                client_x: 50.0,
                client_y: 50.0
            },
            0.0
        ),
        DragDispatchDisposition::Proceed
    );
    assert_eq!((state.view_x, state.view_y), (0.0, 0.0));
    assert_eq!(state.drag, Some((50.0, 50.0)));

    let mut extreme = PanState {
        view_x: 0.0,
        view_y: 0.0,
        drag: Some((1.0, 1.0)),
    };
    add_event_listener(
        &mut extreme,
        DragPointerEvent::MouseMove {
            client_x: f64::MAX,
            client_y: f64::NEG_INFINITY,
        },
        2.0,
    );
    assert!(extreme.view_x.is_infinite() && extreme.view_x > 0.0);
    assert!(extreme.view_y.is_infinite() && extreme.view_y < 0.0);

    let mut nan_state = PanState {
        view_x: 0.0,
        view_y: 0.0,
        drag: Some((0.0, 0.0)),
    };
    add_event_listener(
        &mut nan_state,
        DragPointerEvent::MouseMove {
            client_x: f64::NAN,
            client_y: 1.0,
        },
        1.0,
    );
    assert!(nan_state.view_x.is_nan());
}

#[test]
fn family_sequence_pin_anchor_lifecycle() {
    // ZenBoostShareDialog.mjs:263-280: the anchor lifecycle across a
    // mousedown-then-movements sequence; mouseup `:281-284` (which resets
    // the anchor to null) is a separate queue position — this port never
    // clears the anchor, and Ignored paths leave the state byte-identical.
    let mut state = PanState::default();
    add_event_listener(
        &mut state,
        DragPointerEvent::MouseDown {
            button: 0,
            client_x: 5.0,
            client_y: 5.0,
        },
        1.0,
    );
    add_event_listener(
        &mut state,
        DragPointerEvent::MouseMove {
            client_x: 15.0,
            client_y: 25.0,
        },
        1.0,
    );
    add_event_listener(
        &mut state,
        DragPointerEvent::MouseMove {
            client_x: 25.0,
            client_y: 35.0,
        },
        1.0,
    );
    assert_eq!((state.view_x, state.view_y), (20.0, 30.0));
    assert_eq!(state.drag, Some((25.0, 35.0)));

    // Ignored-path purity: a non-primary mousedown mid-sequence changes
    // nothing.
    let before = state;
    assert_eq!(
        add_event_listener(
            &mut state,
            DragPointerEvent::MouseDown {
                button: 2,
                client_x: 0.0,
                client_y: 0.0,
            },
            1.0
        ),
        DragDispatchDisposition::Ignored
    );
    assert_eq!(state, before);
}

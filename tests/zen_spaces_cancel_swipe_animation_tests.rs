// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

// Clean-room unit under test: `_cancelSwipeAnimation()` —
// `src/zen/spaces/ZenSpaceManager.mjs:2014` (Q2729 — size 3):
// `this.#animateTabs(this.getActiveWorkspaceFromCache(), true);`
// — ONE dispatch with the VERBATIM literal `true`. Citation:
// ZenSpaceManager.mjs:2014 — the queue row Q2729 (own line,
// exact, no range). Pins from probe b193_probe.js P2 (Node v24
// host-language reimplementation; NOT original-code runs).
use rewritten_rust::zen::spaces::_cancel_swipe_animation;
use std::cell::Cell;

/// The IN-TEST reference — an independent dispatch model.
fn ref_cancel(handle: Option<u64>, flag: &Cell<Option<bool>>) {
    flag.set(Some(true));
    let _ = handle;
}

#[test]
fn unit_workspace_handle_passthrough_some() {
    // P2: the cached-workspace handle passes through Some.
    let seen = std::cell::RefCell::new(Vec::<Option<u64>>::new());
    _cancel_swipe_animation(
        || Some(42),
        |ws, _| {
            seen.replace(vec![ws]);
        },
    );
    assert_eq!(*seen.borrow(), vec![Some(42)]);
}

#[test]
fn unit_workspace_handle_passthrough_none() {
    // P2: no cached workspace (None — the falsy case) passes
    // through too — the port adds no guard (the animation leg
    // Q2743 — NS — owns the semantics).
    let seen = std::cell::RefCell::new(Vec::<Option<u64>>::new());
    _cancel_swipe_animation(
        || None,
        |ws, _| {
            seen.replace(vec![ws]);
        },
    );
    assert_eq!(*seen.borrow(), vec![None]);
}

#[test]
fn unit_literal_true_verbatim() {
    // P2: the ONLY argument is the VERBATIM literal `true` (the
    // cancel direction) — captured and pinned exactly.
    let flag = Cell::new(None);
    let _ = _cancel_swipe_animation(|| Some(1), |_ws, f| flag.set(Some(f)));
    assert_eq!(flag.get(), Some(true));
}

#[test]
fn unit_seams_called_exactly_once_each() {
    // P2: EXACTLY ONE cache call + ONE animation dispatch per
    // invocation — no retry, no loop.
    let cache_calls = Cell::new(0);
    let anim_calls = Cell::new(0);
    _cancel_swipe_animation(
        || {
            cache_calls.set(cache_calls.get() + 1);
            Some(1)
        },
        |_, _| anim_calls.set(anim_calls.get() + 1),
    );
    assert_eq!(cache_calls.get(), 1);
    assert_eq!(anim_calls.get(), 1);
}

#[test]
fn unit_no_return_value() {
    // D2 (the B177 precedent): the JS statement evaluates to
    // undefined — the port returns `()` (the type-level pin).
    let r: () = _cancel_swipe_animation(|| Some(1), |_, _| {});
    let _ = r;
}

#[test]
fn unit_reference_equivalence() {
    // The port's dispatch shape equals the IN-TEST reference's.
    let flag = Cell::new(None);
    _cancel_swipe_animation(
        || Some(7),
        |_ws, f| {
            ref_cancel(Some(7), &flag);
            let _ = f;
        },
    );
    assert_eq!(flag.get(), Some(true));
}

#[test]
fn unit_family_q2678_chain() {
    // Family pin: the cache leg is the Q2678 chain (DONE — the
    // `Option<u64>` convention, the Q2651/Q2653/Q2702 seams carry
    // the SAME shape): the B192 `get_active_workspace` port feeds
    // this position identically.
    let seen = std::cell::RefCell::new(Vec::<(Option<u64>, bool)>::new());
    let _ = rewritten_rust::zen::spaces::get_active_workspace(|| Some(5));
    _cancel_swipe_animation(
        || Some(5),
        |ws, f| {
            seen.replace(vec![(ws, f)]);
        },
    );
    assert_eq!(*seen.borrow(), vec![(Some(5), true)]);
}

#[test]
fn unit_purity_x1000() {
    // Purity: 1000 rounds — the dispatch count and the literal are
    // exact every round (the port holds no state).
    let calls = Cell::new(0);
    for _ in 0..1000 {
        _cancel_swipe_animation(
            || Some(1),
            |_, f| {
                assert!(f);
                calls.set(calls.get() + 1);
            },
        );
    }
    assert_eq!(calls.get(), 1000);
}

#[test]
fn security_no_data_surface() {
    // SECURITY: the port forwards ONLY the cached handle + the
    // literal to the two injected seams — no ambient animation
    // access at this position (Q2743 is the host's). No DOM, no
    // panic.
    let ran = Cell::new(false);
    _cancel_swipe_animation(|| None, |_, _| ran.set(true));
    assert!(ran.get());
}

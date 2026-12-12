// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::boosts::{is_dark_mode, OpenerThemePicker};

fn reference_is_dark_mode(picker: &OpenerThemePicker) -> bool {
    // Independent test reference for the mirror getter
    // `return this.openerWindow.gZenThemePicker.isDarkMode;`
    // (ZenBoostsEditor.mjs:66-68): the leaf read re-derived from the carrier.
    picker.is_dark_mode
}

#[test]
fn unit_mirrors_picker_state() {
    let dark = OpenerThemePicker { is_dark_mode: true };
    let light = OpenerThemePicker {
        is_dark_mode: false,
    };
    assert_eq!(is_dark_mode(&dark), true);
    assert_eq!(is_dark_mode(&light), false);
}

#[test]
fn edge_purity_and_carrier_reuse() {
    // Pure function: no state, repeated calls stable.
    let dark = OpenerThemePicker { is_dark_mode: true };
    for _ in 0..5 {
        assert_eq!(is_dark_mode(&dark), true);
    }
    // The same carrier value through a copy behaves identically.
    let copied = dark;
    assert_eq!(is_dark_mode(&copied), is_dark_mode(&dark));
}

#[test]
fn behavioral_equivalence_matches_independent_reference() {
    let carriers = [
        OpenerThemePicker { is_dark_mode: true },
        OpenerThemePicker {
            is_dark_mode: false,
        },
    ];
    for carrier in carriers {
        assert_eq!(is_dark_mode(&carrier), reference_is_dark_mode(&carrier));
    }
}

#[test]
fn security_bool_leaf_no_opener_window_no_ffm() {
    // Bool-only leaf + carrier: `<script>alert(1)</script>`,
    // `javascript:alert(1)`, `; rm -rf /` are not representable as inputs
    // (type-level guarantee). No opener-window access, no `gZenThemePicker`
    // global, no DOM, no FFI, no theme system state; no panic (infallible
    // field read, chain presence type-guaranteed — recorded: the original
    // would throw a TypeError on an absent chain instead).
    assert_eq!(
        is_dark_mode(&OpenerThemePicker {
            is_dark_mode: false
        }),
        false
    );
    assert_eq!(
        is_dark_mode(&OpenerThemePicker { is_dark_mode: true }),
        true
    );
}

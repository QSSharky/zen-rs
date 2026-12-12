// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
//
// Changed: clean-room tests; no original code copied.
#![forbid(unsafe_code)]

use rewritten_rust::zen::library::{library_progress, open_progress, ZenLibrary};

fn library_with_progress(value: f64) -> ZenLibrary {
    let mut library = ZenLibrary::new();
    library.progress = value;
    library
}

#[test]
fn unit_returns_field_value() {
    assert_eq!(open_progress(&library_with_progress(0.5)), 0.5);
    assert_eq!(open_progress(&library_with_progress(1.0)), 1.0);
}

#[test]
fn unit_zero_init_observed() {
    // `#progress` init `0` (`ZenLibrary.mjs:70`) — the carrier's `new()` pins it.
    assert_eq!(open_progress(&ZenLibrary::new()), 0.0);
}

#[test]
fn edge_f64_bits_exact() {
    // f64 is the exact JS number fold; `to_bits` distinguishes what `==` folds (`-0.0` vs `0.0`).
    for value in [
        f64::NAN,
        -0.0,
        0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN,
        f64::MAX,
        1e-308,
    ] {
        let library = library_with_progress(value);
        assert_eq!(open_progress(&library).to_bits(), value.to_bits());
    }
}

#[test]
fn behavioral_equivalence_seam_composition() {
    let library = library_with_progress(0.7);
    // The B020 static getter composes with this instance getter as its seam target; the `?.`
    // short-circuit over `None` never fires the seam.
    assert_eq!(library_progress(Some(&library), open_progress), Some(0.7));
    assert_eq!(library_progress(None, open_progress), None);
    assert_eq!(open_progress(&library), 0.7);
}

#[test]
fn edge_live_field_no_cache() {
    // The getter reads the live field — no snapshot, no caching.
    let mut library = ZenLibrary::new();
    library.progress = 0.3;
    assert_eq!(open_progress(&library), 0.3);
    library.progress = 0.9;
    assert_eq!(open_progress(&library), 0.9);
}

#[test]
fn security_inert_payloads_no_interpretation() {
    // Sibling-field payloads (`<script>`, `javascript:`, `; rm -rf /`) sit in `id`/`active_tab`;
    // the unit reads only `progress` — an f64 nothing parses or interpolates. No DOM/FFI.
    let mut library = ZenLibrary::new();
    library.id = "<script>alert(1)</script>".to_string();
    library.active_tab = "javascript:void(0); rm -rf /".to_string();
    library.progress = 0.25;
    assert_eq!(open_progress(&library), 0.25);
}
